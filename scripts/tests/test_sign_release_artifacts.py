from __future__ import annotations

import base64
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock


RELEASE_SCRIPTS = Path(__file__).resolve().parents[1] / "release"
sys.path.insert(0, str(RELEASE_SCRIPTS))

import sign_release_artifacts


FAKE_SECRET = base64.b64encode(b"secret-key-material").decode()


class SignReleaseArtifactsTests(unittest.TestCase):
    def make_release(self, directory: Path, version: str = "2.0.0") -> None:
        for name in sign_release_artifacts.updater_filenames(version):
            (directory / name).write_bytes(f"payload:{name}".encode())

    def test_missing_or_invalid_secret_key_is_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            self.make_release(directory)
            base_env = {
                key: value
                for key, value in os.environ.items()
                if key != sign_release_artifacts.SECRET_KEY_ENV
            }
            for value, message in (
                (None, "is not set"),
                ("", "is not set"),
                ("not base64!!", "not valid base64"),
            ):
                env = dict(base_env)
                if value is not None:
                    env[sign_release_artifacts.SECRET_KEY_ENV] = value
                with self.subTest(value=value), mock.patch.dict(os.environ, env, clear=True):
                    with self.assertRaisesRegex(RuntimeError, message):
                        sign_release_artifacts.sign(directory, version="2.0.0")

    def test_missing_minisign_binary_is_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            self.make_release(directory)
            env = {sign_release_artifacts.SECRET_KEY_ENV: FAKE_SECRET}
            with mock.patch.dict(os.environ, env, clear=True), \
                 mock.patch.object(shutil, "which", return_value=None):
                with self.assertRaisesRegex(RuntimeError, "minisign is not installed"):
                    sign_release_artifacts.sign(directory, version="2.0.0")

    def test_missing_artifacts_fail_before_the_secret_key_is_written(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            env = {sign_release_artifacts.SECRET_KEY_ENV: FAKE_SECRET}
            with mock.patch.dict(os.environ, env, clear=True), \
                 mock.patch.object(shutil, "which", return_value="/usr/bin/minisign"), \
                 mock.patch.object(sign_release_artifacts.tempfile, "mkstemp") as mkstemp:
                with self.assertRaisesRegex(RuntimeError, "missing release artifacts"):
                    sign_release_artifacts.sign(directory, version="2.0.0")
            mkstemp.assert_not_called()

    def test_passphrase_is_piped_to_minisign_and_signature_is_base64(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            artifact = directory / "package.exe"
            artifact.write_bytes(b"payload")
            key = directory / "test.key"
            key.write_bytes(b"secret-key-material")
            calls: list[dict] = []

            def fake_run(command, **kwargs):
                calls.append(kwargs)
                Path(command[command.index("-x") + 1]).write_bytes(b"minisig-bytes")

            with mock.patch.object(sign_release_artifacts.subprocess, "run", side_effect=fake_run):
                sign_release_artifacts.sign_file(artifact, key, "hunter2")
                sign_release_artifacts.sign_file(artifact, key, "")
            self.assertEqual(calls[0]["input"], b"hunter2\n")
            self.assertIsNone(calls[1]["input"])
            self.assertEqual(
                (directory / "package.exe.sig").read_bytes(),
                base64.b64encode(b"minisig-bytes"),
            )


@unittest.skipUnless(
    shutil.which("minisign"), "minisign is required for signature integration tests"
)
class SignReleaseArtifactsIntegrationTests(unittest.TestCase):
    def test_signatures_verify_against_the_public_key_and_break_on_tampering(self) -> None:
        with tempfile.TemporaryDirectory() as root_text:
            root = Path(root_text)
            private = root / "test.key"
            public = root / "test.pub"
            subprocess.run(
                ["minisign", "-G", "-W", "-p", str(public), "-s", str(private)],
                check=True,
                capture_output=True,
            )
            dist = root / "dist"
            dist.mkdir()
            names = sign_release_artifacts.updater_filenames("2.0.0")
            for name in names:
                (dist / name).write_bytes(f"payload:{name}".encode())
            secret = base64.b64encode(private.read_bytes()).decode()
            env = {sign_release_artifacts.SECRET_KEY_ENV: secret}
            with mock.patch.dict(os.environ, env, clear=True):
                count = sign_release_artifacts.sign(dist, version="2.0.0")
            self.assertEqual(count, len(names))
            self.assertTrue(all((dist / f"{name}.sig").is_file() for name in names))

            with tempfile.TemporaryDirectory() as check_text:
                signature = Path(check_text) / "signature.minisig"

                def verify(artifact: Path) -> None:
                    signature.write_bytes(
                        base64.b64decode((dist / f"{artifact.name}.sig").read_text())
                    )
                    subprocess.run(
                        ["minisign", "-Vm", str(artifact), "-p", str(public), "-x", str(signature)],
                        check=True,
                        capture_output=True,
                    )

                for name in names:
                    with self.subTest(artifact=name):
                        verify(dist / name)
                victim = dist / names[0]
                victim.write_bytes(b"tampered")
                with self.assertRaises(subprocess.CalledProcessError):
                    verify(victim)


if __name__ == "__main__":
    unittest.main()