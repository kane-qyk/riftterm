"""Exercise snapshot publication failure and recovery with in-memory mocks, never live releases."""

from __future__ import annotations

from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "release"))
import snapshot_release


class SnapshotTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.dist = self.root / "dist"
        self.dist.mkdir()
        self.recovery = self.root / "recovery"
        (self.dist / "first.zip").write_bytes(b"new-first")
        (self.dist / "second.zip").write_bytes(b"new-second")
        self.assets = {"first.zip": b"old-first", "second.zip": b"old-second", "obsolete.zip": b"old-extra"}
        self.old_assets = dict(self.assets)
        self.ref = {"object": {"sha": "a" * 40}}
        self.info = {"name": "Old snapshot", "body": "old notes", "isDraft": False, "isPrerelease": True}
        self.events = []
        self.fail_asset = None
        for name, value in (("api", self.api), ("gh", self.gh), ("release", self.view)):
            mock = patch.object(snapshot_release, name, side_effect=value)
            mock.start()
            self.addCleanup(mock.stop)

    def api(self, path, *args, **kwargs):
        if path == "releases/tags/main-snapshot":
            return self.info
        if path == "git/ref/tags/main-snapshot":
            return self.ref
        method = args[args.index("--method") + 1]
        if method in ("PATCH", "POST"):
            sha = next(arg[4:] for arg in args if arg.startswith("sha="))
            self.ref = {"object": {"sha": sha}}
            self.events.append("tag")
            return self.ref
        if method == "DELETE":
            self.ref = None
            return None
        raise AssertionError((path, args))

    def view(self, tag):
        return {**self.info, "assets": [{"name": name} for name in self.assets]}

    def gh(self, *args):
        operation = args[1]
        if operation == "download":
            out = Path(args[args.index("--dir") + 1])
            names = [args[args.index("--pattern") + 1]] if "--pattern" in args else list(self.assets)
            for name in names:
                (out / name).write_bytes(self.assets[name])
        elif operation == "upload":
            path = Path(args[3])
            if path.name == self.fail_asset:
                raise RuntimeError("injected snapshot upload failure")
            self.assets[path.name] = path.read_bytes()
            self.events.append("upload:" + path.name)
        elif operation == "delete-asset":
            self.assets.pop(args[3])
            self.events.append("delete:" + args[3])
        elif operation == "edit":
            self.info["body"] = Path(args[args.index("--notes-file") + 1]).read_text()
            if "--draft=false" in args:
                self.info["isDraft"] = False
            self.events.append("notes")
        elif operation == "create":
            self.info = {"name": "RiftTerm Main Snapshot", "body": "Uploading", "isDraft": True, "isPrerelease": True}
        elif operation == "delete":
            self.info = None
            self.assets = {}
        else:
            raise AssertionError(args)

    def test_partial_snapshot_upload_preserves_old_tag_and_can_restore_all_assets(self):
        snapshot_release.backup(self.dist, self.recovery, "b" * 40)
        self.fail_asset = "second.zip"
        with self.assertRaises(RuntimeError):
            snapshot_release.publish(self.dist, self.recovery)
        self.assertEqual(self.ref["object"]["sha"], "a" * 40)
        self.assertIn("obsolete.zip", self.assets)
        self.assertNotIn("tag", self.events)
        self.fail_asset = None
        snapshot_release.restore(self.recovery)
        self.assertEqual(self.assets, self.old_assets)
        self.assertEqual(self.info["body"], "old notes")

    def test_snapshot_moves_tag_after_all_uploads_and_cleans_obsolete_assets_last(self):
        snapshot_release.backup(self.dist, self.recovery, "b" * 40)
        snapshot_release.publish(self.dist, self.recovery)
        self.assertEqual(self.assets, {"first.zip": b"new-first", "second.zip": b"new-second"})
        self.assertLess(self.events.index("upload:second.zip"), self.events.index("tag"))
        self.assertLess(self.events.index("notes"), self.events.index("delete:obsolete.zip"))

    def test_restore_refuses_newer_snapshot_and_corrupt_backup_before_any_write(self):
        snapshot_release.backup(self.dist, self.recovery, "b" * 40)
        (self.recovery / "assets/second.zip").write_bytes(b"corrupt")
        with self.assertRaises(ValueError):
            snapshot_release.restore(self.recovery)
        self.assertEqual(self.events, [])

        self.ref = {"object": {"sha": "c" * 40}}
        with self.assertRaises(ValueError):
            snapshot_release.restore(self.recovery)
        self.assertEqual(self.events, [])

    def test_first_snapshot_is_recoverable_to_original_absence(self):
        self.info, self.ref, self.assets = None, None, {}
        snapshot_release.backup(self.dist, self.recovery, "b" * 40)
        snapshot_release.publish(self.dist, self.recovery)
        self.assertFalse(self.info["isDraft"])
        snapshot_release.restore(self.recovery)
        self.assertIsNone(self.info)
        self.assertIsNone(self.ref)
        self.assertEqual(self.assets, {})

    def test_snapshot_with_no_previous_assets_restores_without_download_error(self):
        self.assets = {}
        snapshot_release.backup(self.dist, self.recovery, "b" * 40)
        snapshot_release.publish(self.dist, self.recovery)
        snapshot_release.restore(self.recovery)
        self.assertEqual(self.assets, {})


if __name__ == "__main__":
    unittest.main()
