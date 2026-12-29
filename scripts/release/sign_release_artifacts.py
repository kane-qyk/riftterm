#!/usr/bin/env python3
"""Sign release artifacts with minisign for the updater manifests.

Writes one base64-encoded minisign signature (``<artifact>.sig``) next to every
updater artifact in the release directory, matching the format consumed by
generate_release_metadata.py and verified by the application updater. The
secret key is read from the environment as base64 of a minisign secret key
file and is never logged; it only lands in a 0600 temporary file that is
removed after signing.
"""

from __future__ import annotations

import argparse
import base64
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

import generate_release_metadata
import package_native


SECRET_KEY_ENV = "RIFTTERM_MINISIGN_SECRET_KEY"
PASSPHRASE_ENV = "RIFTTERM_MINISIGN_PASSPHRASE"


def updater_filenames(version: str, *, include_focal: bool = False) -> list[str]:
    templates = generate_release_metadata.updater_artifacts(
        version, include_focal=include_focal
    )
    return sorted({template.format(version=version) for template in templates.values()})


def load_secret_key() -> bytes:
    encoded = os.environ.get(SECRET_KEY_ENV, "").strip()
    if not encoded:
        raise RuntimeError(
            f"{SECRET_KEY_ENV} is not set; provide the base64-encoded "
            "minisign secret key file"
        )
    try:
        return base64.b64decode(encoded, validate=True)
    except ValueError:
        raise RuntimeError(f"{SECRET_KEY_ENV} is not valid base64") from None


def sign_file(artifact: Path, key_path: Path, passphrase: str) -> None:
    with tempfile.TemporaryDirectory(prefix="riftterm-minisign-") as directory:
        minisig_path = Path(directory) / "signature.minisig"
        subprocess.run(
            [
                "minisign", "-S",
                "-s", str(key_path),
                "-m", str(artifact),
                "-x", str(minisig_path),
            ],
            # minisign reads a protected key's passphrase from stdin when no
            # terminal is available; unencrypted keys never read it.
            input=(passphrase + "\n").encode() if passphrase else None,
            check=True,
        )
        artifact.with_name(artifact.name + ".sig").write_bytes(
            base64.b64encode(minisig_path.read_bytes())
        )


def sign(directory: Path, *, version: str, include_focal: bool = False) -> int:
    version = package_native.validate_version(version)
    secret = load_secret_key()
    if not shutil.which("minisign"):
        raise RuntimeError(
            "minisign is not installed; run scripts/ci/install-minisign.sh first"
        )
    names = updater_filenames(version, include_focal=include_focal)
    missing = [name for name in names if not (directory / name).is_file()]
    if missing:
        raise RuntimeError(f"missing release artifacts: {', '.join(missing)}")

    passphrase = os.environ.get(PASSPHRASE_ENV, "")
    # mkstemp creates the key file with 0600 permissions on POSIX systems.
    handle, key_path = tempfile.mkstemp(prefix="riftterm-signing-key-")
    try:
        with os.fdopen(handle, "wb") as stream:
            stream.write(secret)
        for name in names:
            sign_file(directory / name, Path(key_path), passphrase)
    finally:
        os.unlink(key_path)
    return len(names)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--dist", type=Path, default=Path("dist-release"))
    parser.add_argument("--version", required=True)
    parser.add_argument("--include-focal", action="store_true")
    args = parser.parse_args(argv)

    directory = args.dist.resolve()
    if not directory.is_dir():
        print(f"release directory not found: {directory}", file=sys.stderr)
        return 1
    count = sign(directory, version=args.version, include_focal=args.include_focal)
    print(f"Signed {count} updater artifacts in {directory}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())