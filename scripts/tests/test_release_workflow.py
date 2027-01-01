"""Pin the release pipeline contract without dispatching any publishing operation.

The steady-state release path is tag-driven (release-build.yml): a v* tag push
validates the version against the Cargo workspace, packages artifacts through
native-package.yml, signs every updater artifact with the repository minisign
secret, generates the SHA256SUMS and updater/download manifests with GitHub
release asset URLs, and stages a DRAFT GitHub release for manual publication.
main-snapshot.yml reuses the same test matrix and packaging workflow for
snapshot builds.
"""

from __future__ import annotations

import re
import unittest
from pathlib import Path


WORKFLOWS = Path(__file__).resolve().parents[2] / ".github/workflows"


def workflow(name: str) -> str:
    return (WORKFLOWS / name).read_text(encoding="utf-8")


def jobs(name: str) -> dict[str, str]:
    parts = re.split(r"^  ([a-z_][a-z_0-9-]*):\s*$", workflow(name), flags=re.M)
    return dict(zip(parts[1::2], parts[2::2]))


class ReleaseWorkflowTests(unittest.TestCase):
    def test_packaged_macos_archive_runs_the_updater_validation(self) -> None:
        package = workflow("native-package.yml")
        validation = re.search(
            r"      - name: Test macOS updater against packaged archive\n(.*?)(?=      - name:)",
            package, re.S,
        ).group(1)
        self.assertIn("if: runner.os == 'macOS'", validation)
        self.assertIn('export RIFTTERM_TEST_MACOS_ARCHIVE=', validation)
        self.assertIn('RiftTerm_${ARTIFACT_VERSION}_macos_${arch}.app.tar.gz', validation)
        self.assertIn(
            "cargo test -p riftterm-updater --lib --locked macos_release_archive_validation -- --ignored",
            validation,
        )

    def test_packaged_portable_zip_runs_the_updater_round_trip_test(self) -> None:
        package = workflow("native-package.yml")
        validation = re.search(
            r"      - name: Test portable updater against packaged ZIP\n(.*?)(?=      - name:)",
            package, re.S,
        ).group(1)
        self.assertIn("if: runner.os == 'Windows'", validation)
        self.assertIn("RIFTTERM_TEST_PORTABLE_ARCHIVE = (Resolve-Path", validation)
        self.assertIn("RIFTTERM_TEST_PORTABLE_ARCH =", validation)
        self.assertIn(
            "cargo test -p riftterm-updater --lib --locked portable_release_archive_round_trip -- --ignored",
            validation,
        )

    def test_windows_packaging_preserves_msvc_path_in_release_and_snapshot(self) -> None:
        content = workflow("native-package.yml")
        linux_macos = re.search(
            r"      - name: Package native application\n(.*?)(?=      - name:)",
            content, re.S,
        ).group(1)
        windows = re.search(
            r"      - name: Package native application \(Windows MSVC\)\n(.*?)(?=      - name:)",
            content, re.S,
        ).group(1)
        self.assertIn("if: runner.os != 'Windows'", linux_macos)
        self.assertIn("shell: bash", linux_macos)
        self.assertIn("if: runner.os == 'Windows'", windows)
        self.assertIn("shell: pwsh", windows)
        self.assertIn("Get-Command link.exe -CommandType Application", windows)
        self.assertIn("Select-Object -First 1).Source", windows)
        self.assertNotIn("Application -ErrorAction Stop).Source", windows)
        self.assertIn(r"\\VC\\Tools\\MSVC", windows)
        linker_pattern = re.search(
            r"if \(\$linker -notmatch '([^']+)'\)", windows
        ).group(1)
        for arch in ("x64", "arm64"):
            with self.subTest(arch=arch):
                msvc = rf"C:\Program Files\Microsoft Visual Studio\18\Enterprise\VC\Tools\MSVC\14.51.36231\bin\HostX64\{arch}\link.exe"
                self.assertRegex(msvc, re.compile(linker_pattern, re.I))
        self.assertIsNone(re.search(linker_pattern, r"C:\Program Files\Git\usr\bin\link.exe", re.I))
        self.assertIn('python scripts/release/package_native.py "$env:TARGET"', windows)
        self.assertIn("if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }", windows)

    def test_stable_windows_packages_install_pinned_wix_and_sign_msi(self) -> None:
        package = workflow("native-package.yml")
        install = re.search(r"      - name: Install WiX\n(.*?)(?=      - name:)", package, re.S).group(1)
        self.assertIn("runner.os == 'Windows' && inputs.release_type == 'release' && !contains(inputs.version, '-')", install)
        self.assertIn("./scripts/ci/install-wix.ps1", install)
        root = WORKFLOWS.parents[1]
        installer = root / "scripts/ci/install-wix.ps1"
        self.assertIn("$version = '6.0.2'", installer.read_text(encoding="utf-8"))
        self.assertNotIn("install-wix", workflow("main-snapshot.yml"))

    def test_release_pipeline_only_triggers_on_version_tags(self) -> None:
        content = workflow("release-build.yml")
        self.assertRegex(content, r"(?m)^  push:\n    tags: \['v\*'\]")
        self.assertNotRegex(content, r"(?m)^  (workflow_dispatch|schedule|merge_group|pull_request):")

    def test_tag_preflight_pins_release_version_to_workspace(self) -> None:
        preflight = jobs("release-build.yml")["preflight"]
        self.assertIn('[[ "${GITHUB_REF_TYPE}" == \'tag\' ]]', preflight)
        self.assertIn("does not match Cargo workspace version", preflight)
        self.assertIn("fetch-depth: 0", preflight)

    def test_package_and_draft_stages_follow_preflight(self) -> None:
        blocks = jobs("release-build.yml")
        self.assertIn("needs: [preflight]", blocks["package"])
        self.assertIn("uses: ./.github/workflows/native-package.yml", blocks["package"])
        self.assertIn("release_type: release", blocks["package"])
        self.assertIn("needs: [preflight, package]", blocks["draft-release"])

    def test_draft_release_stage_cannot_publish(self) -> None:
        content = workflow("release-build.yml")
        draft = jobs("release-build.yml")["draft-release"]
        self.assertIn("--draft", draft)
        self.assertNotIn("--draft=false", draft)
        # Least privilege: only the staging job may write contents.
        self.assertEqual(content.count("contents: write"), 1)
        self.assertIn("contents: write", draft)
        self.assertIn("cancel-in-progress: false", content)
        for forbidden in ("aws s3", "gh workflow run", "release_channel.py publish",
                          "TAURI_SIGNING_PRIVATE_KEY"):
            self.assertNotIn(forbidden, content)

    def test_draft_release_signs_payloads_and_generates_github_manifests(self) -> None:
        draft = jobs("release-build.yml")["draft-release"]
        self.assertIn("scripts/ci/install-minisign.sh", draft)
        self.assertIn("scripts/release/sign_release_artifacts.py", draft)
        self.assertIn("secrets.RIFTTERM_MINISIGN_SECRET_KEY", draft)
        self.assertIn("scripts/release/generate_release_metadata.py", draft)
        self.assertIn("--base-url https://github.com/kane-qyk/riftterm", draft)
        self.assertIn("scripts/release/verify_release_metadata.py", draft)
        # Intermediate signature files stay out of the release; the manifest embeds them.
        self.assertIn('[[ "${path}" == *.sig ]]', draft)

    def test_draft_release_uses_curated_notes_and_rejects_stale_ones(self) -> None:
        draft = jobs("release-build.yml")["draft-release"]
        self.assertIn("- name: Validate release notes", draft)
        self.assertIn("if [[ ! -f release-notes.md ]]; then", draft)
        self.assertIn("does not name v${VERSION}", draft)
        # Notes are curated in the repository, never derived from commit subjects.
        self.assertNotIn("git log --no-merges", draft)

    def test_focal_installs_buildkit_capable_client_for_sudo_docker(self) -> None:
        focal = workflow("linux-focal.yml")
        self.assertLess(focal.index("bash scripts/ci/install-docker-buildx.sh"),
                        focal.index("sudo -n docker buildx build"))
        self.assertIn("--builder default --load", focal)
        self.assertNotIn("sudo -n docker build --", focal)
        installer = (WORKFLOWS.parents[1] / "scripts/ci/install-docker-buildx.sh").read_text()
        self.assertIn("sha256sum --check --strict", installer)
        self.assertIn("/usr/local/lib/docker/cli-plugins/docker-buildx", installer)

    def test_focal_builds_and_signs_both_native_architectures(self) -> None:
        focal = workflow("linux-focal.yml")
        self.assertIn("target: x86_64-unknown-linux-gnu", focal)
        self.assertIn("target: aarch64-unknown-linux-gnu", focal)
        self.assertIn("ubuntu-24.04-arm", focal)
        self.assertIn('"ARM64", "riftterm-arm64"', focal)
        self.assertIn("--target ${{ matrix.target }} --variant glibc231", focal)
        for prefix in ("RiftTerm-linux-", "provenance-linux-"):
            self.assertIn(prefix + "${{ matrix.arch }}-glibc231", focal)

    def test_snapshot_pipeline_reuses_test_matrix_and_never_wixes(self) -> None:
        snapshot = workflow("main-snapshot.yml")
        self.assertIn("uses: ./.github/workflows/rust-tests.yml", snapshot)
        self.assertIn("needs: [prepare, test]", snapshot)
        self.assertIn("uses: ./.github/workflows/native-package.yml", snapshot)
        self.assertIn("cancel-in-progress: false", snapshot)
        self.assertNotIn("install-wix", snapshot)

    def test_reusable_test_matrix_gates_self_hosted_runners(self) -> None:
        shared = workflow("rust-tests.yml")
        self.assertIn("github.event_name == 'workflow_dispatch'", shared)
        self.assertIn("ubuntu-22.04", shared)
        self.assertIn("if: always()", shared)
        self.assertIn("artifacts/rust-tests/", shared)

    def test_auto_discovered_historical_compatibility_fixtures_have_git_history(self) -> None:
        for filename, job_name in (("rust.yml", "python"), ("main-snapshot.yml", "prepare")):
            content = workflow(filename)
            checkout = content.split(f"\n  {job_name}:\n", 1)[1].split("      - name: Install Python", 1)[0]
            with self.subTest(workflow=filename):
                self.assertIn("fetch-depth: 0", checkout)


if __name__ == "__main__":
    unittest.main()