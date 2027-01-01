# Release tooling

## Release runners

Tag releases build entirely on GitHub-hosted runners. `release-build.yml`
validates the tag and stages the draft on `ubuntu-24.04`, and its package job
calls `native-package.yml` with `self_hosted_linux: false`, so Linux packages
build on the hosted `ubuntu-22.04` / `ubuntu-22.04-arm` runners and keep the
glibc 2.35 baseline. Windows and macOS packages use their existing hosted
runners. Main snapshots, ordinary CI and manual Focal builds also use hosted
runners.

The packaging, Rust-test and Focal workflows keep a default-off
`self_hosted_linux` input that would select the repository's self-hosted
`riftterm-x64` / `riftterm-arm64` Ubuntu runners instead, but no workflow
currently enables it.

## Release size and diagnostics

Ordinary release builds disable cross-crate LTO (`lto = false`) and use
optimization level 3 and symbol stripping for the application and MCP on all
desktop platforms. Codegen units default to
one, with a package override of 16 for `riftterm-app` to allow parallel code
generation. Its dependencies and MCP retain the default of one.
The `riftterm-i18n` optimization-level override remains in place for the known
macOS x64 compiler issue. Linux Focal builds inherit the same release profile.
Development builds and separately released native components are unaffected.
Build time, peak memory and binary size with this profile still require
measurement, including in the Focal builder. With `lto = false`, Cargo can still
perform local Thin LTO within crates that use multiple codegen units.

Panic unwinding remains enabled: executor and plugin workers rely on catching
panics. A stripped release still records the panic message and source location,
but its backtrace can contain addresses without function names. For a local
diagnostic build, override the release profile before building:

```sh
CARGO_PROFILE_RELEASE_STRIP=none CARGO_PROFILE_RELEASE_DEBUG=2 \
  cargo build --release --locked -p riftterm-app --bin riftterm
```

In PowerShell, set `$env:CARGO_PROFILE_RELEASE_STRIP = 'none'` and
`$env:CARGO_PROFILE_RELEASE_DEBUG = '2'` before running the same Cargo command.
Keep matching debug files alongside the diagnostic executable where applicable.
On Windows, prefer the diagnostic builder below, which validates the packaged
PDBs. Diagnostic overrides increase binary or symbol-file sizes and must not be
set in ordinary release jobs. This does not add a release-symbol archive; a
separately rebuilt diagnostic executable cannot symbolize an older release's
addresses reliably.

## Windows crash diagnostic builds (#1065)

Run from an x64 MSVC developer shell on Windows, with Python 3.11+, Git, and
the original compiler installed:

```powershell
rustup toolchain install 1.99.1 --profile minimal --component rustfmt
python scripts/release/package_diagnostic.py --source-ref v2.0.1 --toolchain 1.99.1 --id issue1065-test1
```

The manual `Windows Diagnostic` workflow runs the same command and retains its
outputs as an Actions artifact; it does not publish a release or post messages.
`--prepare-only` prepares the source and patch without compiling; `--resume`
continues the same ID/ref/toolchain after preparation or a failed compilation,
provided the recorded sources, compiler and lockfile still match.

The builder checks out the exact application revision in
`target/diagnostic-build/<id>/source`. It adds a narrowly scoped diagnostic
overlay there, leaving ordinary builds and release packaging untouched. Unknown
source layouts fail before applying any edits. The original dependency revisions,
lockfile and version remain frozen. In particular, v2.0.1's packaging includes
its ActiveX helper, even though current releases use a different architecture.
Rust 1.99.1's `58cf8f9c3` compiler matches the reports in #1065.

Release optimization is retained, with full debuginfo and no symbol stripping for
the application and dependencies. Every Rust executable ships with its matching
PDB. The builder runs an intentional, caught panic in a relocated copy of the
actual GUI executable while hiding the build-directory PDB. Packaging succeeds
only if its panic report resolves the named probe function and a source line.
This self-test exits before opening a database, acquiring the app instance or
starting GPUI. It does not reproduce or claim to fix the reported crash.

Diagnostic breadcrumbs track asset saving, editor closing, session startup,
PTY creation, shell spawning, layout, text shaping and painting. Callbacks only
update bounded process-wide atomic counters, first/last sequence numbers and
numeric font/cell/scale values. They do not capture names, paths, terminal text,
commands, credentials or keys, and do not perform render-path disk I/O. The
existing synchronous panic hook writes these values before resolving symbols.
Concurrent snapshots are best effort; sequence numbers establish instrumentation
order, not wall-clock timestamps or per-session attribution.

Outputs under `dist/diagnostic-<id>/` include the portable ZIP and SHA-256,
`build-info.json`, the exact `diagnostic.patch`, and `symbol-self-test.log`.
The manifest records the compiler, source SHA, patch SHA-256, lockfile SHA-256,
and packaged file hashes. Send the ZIP to the reporter, who should extract it
into a fresh writable directory, retain all PDB/ConPTY/helper files, and return
new `data/crashes/panic-*.log`, corresponding `data/logs/*.jsonl`, the build
manifest and reproduction steps. Panic reports are not part of the ordinary
diagnostic export. If clean settings do not reproduce, compare font/display
settings through the UI. Do not copy an installed database or keys into this
portable build, and do not request the entire `data` directory.

Validation:

```powershell
python -m unittest scripts.tests.test_package_diagnostic -v
```

## Release version

Linux packages stage the original 32/64/128/256/512 pixel icons with 0644
permissions and traversable 0755 directories, independent of checkout modes or
the builder's umask. Debian packages use `dpkg-deb --root-owner-group`; their
`postinst configure` repairs only the installed package's regular icon files.
`StartupWMClass` matches the X11 class (`RiftTerm` or `RiftTerm Preview`), while
Wayland retains the lowercase desktop ID. See the separate
[focal compatibility builder](../compat/linux-focal/README.md) for glibc 2.31 and
private software OpenGL artifacts.

Use Python 3.11 or newer to preview and apply a release version from the repository root:

```sh
python scripts/release/bump_version.py 2.0.0-preview.5 --dry-run
python scripts/release/bump_version.py 2.0.0-preview.5
git diff -- Cargo.toml Cargo.lock

# Update and commit the release version in one step:
python scripts/release/bump_version.py 2.0.0-preview.5 --commit

# Preview both the edits and the commit message:
python scripts/release/bump_version.py 2.0.0-preview.5 --commit --dry-run
```

Stable versions such as `2.0.0` and a leading `v` are also accepted. The script
validates SemVer and both files before writing. It preserves comments and line
endings and works without invoking Cargo, accessing the network, or updating
dependency resolutions. Repeating the same version is a no-op.

`--commit` creates `chore(release): bump version to <version>` containing only
`Cargo.toml` and `Cargo.lock`. Unrelated staged and unstaged changes are preserved.
Both version files must be tracked and clean before running this option, so
existing manifest or dependency edits cannot accidentally enter the release
commit. A branch, valid Git identity, and no conflicts or unfinished Git
operations are required. These checks run before editing files. If a commit
hook or Git commit fails, the version edits remain for review and manual commit.
An unchanged version creates no commit.

The script updates `[workspace.package].version` in the root `Cargo.toml` and the
local packages in `Cargo.lock` whose manifests use `version.workspace = true`.
Those member manifests need no edits. Application version strings use
`CARGO_PKG_VERSION`; native packaging reads the workspace version and generates
platform version metadata and release manifests automatically.

Windows application and installer numeric versions use four 16-bit components:
`major.minor.patch.revision`. The revision is the final prerelease identifier if
it is numeric, otherwise zero: `2.0.0-preview.9` becomes `2.0.0.9`, while `2.0.0`
and `2.0.0-beta` become `2.0.0.0`. Build metadata is ignored for numeric versions.
Components above 65535 fail the Windows build or packaging rather than truncate.
The application's product version retains the full Cargo SemVer string.

Other version values have separate meanings and remain unchanged:

- `riftterm-otp`, `riftterm-plugin-api`, and plugin guest packages have independent
  package versions.
- Plugin `host_version` constraints record the minimum compatible host release;
  example manifests, documentation, and compatibility fixtures retain that floor.
- The docs site's `package.json` and the pinned ConPTY package have independent
  versions.

Commit the version changes before creating the matching `v<version>` release
tag. The release workflow requires the tag/input version to match the Cargo
workspace version. The script can create a local commit with `--commit`; tags,
pushes, and release publishing remain separate steps.

Release notes are curated, not generated. Commit a root-level `release-notes.md`
whose first line names the tagged version (`## RiftTerm v<version>`) before
pushing the tag; the release workflow reads that file as the draft release body
and fails when it is missing or names another version, so a stale notes file can
never be published. Keep `CHANGELOG.md` and
`docs-site/i18n/CHANGELOG.zh-CN.md` in step as described in `CHANGELOG.md`.

## macOS update recovery after native component separation

The v2.0.9 and v2.1.0 macOS updaters still require bundled RDP/VNC helpers,
although these versions package native helpers as independently installed
components. They reject a valid base application with
`update bundle is missing an application helper`, displayed as a download
failure. Retrying cannot repair the installed updater. Affected users must quit
RiftTerm and manually replace the application using the matching architecture's
DMG from Releases, retaining the same stable/preview identity and existing user
data. Include this manual upgrade requirement in the next release notes.

The corrected updater and packager share
`crates/riftterm-core/src/packaging/macos-bundle.json`. Only the main executable
and MCP are required; missing required binaries produce a package error with
the missing path. Release and snapshot jobs validate their actual `.app.tar.gz`
through the Rust bundle validator before upload. To repeat this check locally:

```sh
RIFTTERM_TEST_MACOS_ARCHIVE="$PWD/dist/RiftTerm_2.1.0_macos_arm64.app.tar.gz" \
  cargo test -p riftterm-updater --lib --locked macos_release_archive_validation -- --ignored
```

The test extracts into an isolated temporary directory and does not execute
the packaged binaries. Use a package with the same stable/preview identity as
the source version; verify application replacement and restart on macOS too.
The shared contract prevents same-release packaging drift; changing required
files still needs compatibility checks against already released updaters.

## Windows portable update recovery (#1089)

The v2.0.0 portable updater rejects the ConPTY files in normal release ZIPs.
Updating the published ZIP cannot repair that already installed updater.
For affected users, close RiftTerm and back up the entire `data/` directory, then
download the matching architecture's portable ZIP and replace the complete
program file set, including helpers and `conpty/`. Preserve the existing `data/`
directory; do not replace it with the ZIP's empty data directory.

Portable packaging and update validation share
`crates/riftterm-core/src/packaging/windows-portable.json`. Change this contract
when adding a packaged component. Release and snapshot jobs test their actual
ZIPs through the Rust extraction and replacement code before uploading them.
To repeat this check locally in PowerShell:

```powershell
$env:RIFTTERM_TEST_PORTABLE_ARCHIVE = (Resolve-Path 'dist/RiftTerm_2.0.1_windows_x64_portable.zip').Path
$env:RIFTTERM_TEST_PORTABLE_ARCH = 'x86_64' # 'aarch64' for the ARM64 ZIP
cargo test -p riftterm-updater --lib --locked portable_release_archive_round_trip -- --ignored
```

The test operates on isolated temporary directories and does not run the ZIP's
executables. Before release, also verify helper launch, file-lock recovery and
application restart on Windows 10 and Windows 11. If rollback fails, retain the
reported `portable-backup` directory for recovery; it must not be automatically
cleaned or followed by an automatic application restart.

## CI and publication topology

Rust and Docs select jobs for PRs, branch pushes and Merge Queue revisions.
Manual runs and the Sunday 03:00 Asia/Shanghai schedule (`0 19 * * 6` UTC) run
full regular CI. `Rust gate` and `Docs gate` always report. Rust changes retain
Linux x64, macOS arm64 and Windows x64 tests. Rust 1.100.1 is pinned in the root
`rust-toolchain.toml`; frozen diagnostic builds keep their requested compiler.

Rust CI and Main Snapshot call the same `rust-tests.yml` workflow at a frozen
full source SHA. Its six jobs cover desktop/rest separately on Linux, macOS and
Windows, all on GitHub-hosted runners; Linux tests use Ubuntu 22.04. Formal tag
releases do not call `rust-tests.yml`: `release-build.yml` builds, signs and
stages the draft directly from the tagged revision. Each test job allows 90
minutes, with separate caches and reports per matrix label.

`python scripts/ci/test_rust.py --suite full` is the local and CI test entry point.
`desktop` and `rest` select the same disjoint stages used by the matrix. Install
cargo-nextest 0.9.152 first. The script sets the CI compilation flags (no dev/test
debug info or incremental builds) and a 16 MiB test stack. Desktop tests run in
separate processes with two concurrent tests; other crates allow four. Process
lifecycle fixtures have an additional single-test group. There are no automatic
failure retries. Ordinary tests have a five-minute deadline; encrypted sync and
store tests allow fifteen minutes. Application custom harnesses and all doctests
remain on Cargo, and ACP fixtures retain their explicit test-support feature.
Run as an ordinary user so permission tests exercise the actual OS restrictions.
Do not rebuild into the same target directory while tests are executing.

Test logs, JUnit and stage summaries live under `artifacts/rust-tests/` and
`artifacts/nextest/`; CI uploads them on success or failure for 14 days. Reports
record the source SHA, tool versions, test counts, exit status and durations.
Compilation/discovery failures and unexpectedly empty test suites fail the job.
Existing Windows native shell/resource, SSH lifecycle and tmux jobs remain gates.

`python scripts/ci/test_scripts.py` discovers script tests. Real Cargo/WiX
integration classes are excluded from this common suite and run explicitly on
Windows using `--suite windows-resources`, `--suite windows-msi` and
`--suite diagnostic`. Selected native suites fail on missing tools, and every
suite records its run/skip/failure counts in Job Summary.

Release and Main Snapshot call the same native packaging workflow. The glibc
2.31 compatibility build is not part of tag releases; it runs on demand through
the manually dispatched `linux-focal.yml` workflow or the offline build in
`scripts/compat/linux-focal/`, and compatibility users continue to upgrade
manually.

The tag-driven workflow stages a complete draft release: it builds the
packages, signs every updater artifact with the repository minisign secret key,
generates `SHA256SUMS`, `latest.json` and `downloads.json` whose artifact URLs
point at `https://github.com/kane-qyk/riftterm/releases/download/<tag>/`,
verifies the manifests, and uploads everything except the intermediate `.sig`
files (the manifest embeds the signatures). Publication is a manual
`gh release edit <tag> --draft=false` step a maintainer runs once the draft is
verified; in-app auto-update works as soon as the draft is published. The
workflow needs the `RIFTTERM_MINISIGN_SECRET_KEY` secret (base64 of the minisign
secret key file, plus `RIFTTERM_MINISIGN_PASSPHRASE` only for a protected key);
a missing secret is a hard failure. There is no R2 channel, no channel journal
and no publication receipt.

## Release interruption and recovery

Prefer **Re-run failed jobs** on the original Release run. The tag-driven
`release-build.yml` pipeline is the only release path and only ever stages a
draft, so an interrupted run is recovered by re-running the failed jobs; an
already-staged draft is published with manual `gh release` steps. Re-running
never publishes on its own.

## Fixed Snapshot recovery

Main Snapshot remains manual, globally serialized and not automatically
cancelled. Before overwriting any fixed-name asset, the workflow saves the old
release metadata, tag object and all assets in `snapshot-preimage-<attempt>`.
It uploads and reads back every new asset before changing the tag/notes, then
removes obsolete assets. Fixed attachment replacement is not atomic; partial
uploads retain the old tag and can be restored. A first-ever snapshot is created
as a draft until uploads pass. Recovery artifacts are retained for seven days.

After stopping competing Snapshot runs, download the matching preimage or
recovery artifact into a fresh directory and use an existing repository token
with the same release permissions as the workflow:

```sh
python scripts/release/snapshot_release.py restore --recovery /path/to/snapshot-recovery
```

Restore verifies backup hashes and refuses a tag moved by a later snapshot. It
restores old attachments, metadata and the exact previous tag object, or removes
only the initial snapshot created by the interrupted first run. The progress
journal is retained as `snapshot-recovery-<attempt>` even when publication fails.
