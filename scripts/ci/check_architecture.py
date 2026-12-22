#!/usr/bin/env python3
"""Reject new violations of RiftTerm's crate and runtime architecture rules."""

from __future__ import annotations

import json
import re
import sys
import tomllib
from collections import Counter
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
ALLOWLIST_PATH = ROOT / "scripts" / "ci" / "architecture_allowlist.json"
RUST_FILES = tuple((ROOT / "crates").glob("*/src/**/*.rs"))


def relative(path: Path) -> str:
    return path.relative_to(ROOT).as_posix()


def matching_counts(pattern: re.Pattern[str], files: tuple[Path, ...]) -> Counter[str]:
    counts: Counter[str] = Counter()
    for path in files:
        text = path.read_text(encoding="utf-8")
        count = len(pattern.findall(text))
        if count:
            counts[relative(path)] = count
    return counts


def load_allowlist() -> dict[str, list[dict[str, object]]]:
    document = json.loads(ALLOWLIST_PATH.read_text(encoding="utf-8"))
    if not isinstance(document, dict):
        raise ValueError("architecture allowlist root must be an object")
    for category, entries in document.items():
        if not isinstance(entries, list):
            raise ValueError(f"allowlist category {category!r} must be a list")
        seen: set[str] = set()
        for entry in entries:
            path = entry.get("path")
            reason = entry.get("reason")
            maximum = entry.get("max_count")
            if not isinstance(path, str) or not path or path in seen:
                raise ValueError(f"{category}: every path must be unique and non-empty")
            if not isinstance(reason, str) or not reason.strip():
                raise ValueError(f"{category}: {path} must explain why it is allowed")
            if not isinstance(maximum, int) or maximum < 1:
                raise ValueError(f"{category}: {path} max_count must be a positive integer")
            seen.add(path)
    return document


def check_budget(
    category: str,
    actual: Counter[str],
    allowlist: dict[str, list[dict[str, object]]],
) -> list[str]:
    errors: list[str] = []
    entries = {entry["path"]: entry for entry in allowlist.get(category, [])}
    for path, count in actual.items():
        entry = entries.get(path)
        if entry is None:
            errors.append(f"{category}: unapproved occurrence in {path} ({count})")
        elif count > entry["max_count"]:
            errors.append(
                f"{category}: {path} has {count}, exceeding baseline {entry['max_count']}"
            )
    for path in entries.keys() - actual.keys():
        errors.append(f"{category}: stale allowlist entry for {path}")
    return errors


PRESENTATION_DEPENDENCIES = {
    "riftterm-remote-monitor-gpui": {"riftterm-remote-ops"},
    "riftterm-file-browser-gpui": {"riftterm-files", "riftterm-preview"},
    "riftterm-ai-gpui": {"riftterm-mcp-protocol"},
    "riftterm-notes-gpui": set(),
    "riftterm-connections-gpui": set(),
}
PRESENTATION_BASE = {"riftterm-core", "riftterm-ui", "riftterm-i18n"}


def dependency_errors() -> list[str]:
    errors: list[str] = []
    dependency = re.compile(r"(?m)^\s*(gpui|gpui_platform|gpui-kit)\s*=")
    low_level = (
        "riftterm-ai-client",
        "riftterm-agent-client",
        "riftterm-mcp-host",
        "riftterm-cloud-storage",
        "riftterm-updater",
        "riftterm-preview",
        "riftterm-translation-client",
        "riftterm-core",
        "riftterm-i18n",
        "riftterm-completion-runtime",
        "riftterm-automation-runtime",
        "riftterm-android",
        "riftterm-x11",
        "riftterm-mosh", "riftterm-et",
        "riftterm-transport",
        "riftterm-files",
        "riftterm-recording",
        "riftterm-remote-ops",
        "riftterm-terminal",
        "riftterm-terminal-runtime",
        "riftterm-store",
        "riftterm-sync",
        "riftterm-remote-desktop",
        "riftterm-plugin-api",
        "riftterm-plugin-host",
    )
    for crate in low_level:
        manifest = ROOT / "crates" / crate / "Cargo.toml"
        if dependency.search(manifest.read_text(encoding="utf-8")):
            errors.append(f"crate_boundary: {crate} must remain independent of GPUI")
    desktop_manifest = (ROOT / "crates" / "riftterm-desktop" / "Cargo.toml").read_text(
        encoding="utf-8"
    )
    if re.search(r"(?m)^\s*(gpui-kit|gpui_component)\s*=", desktop_manifest):
        errors.append("crate_boundary: riftterm-desktop must use riftterm-ui wrappers")
    workspace = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    workspace_dependencies = workspace["workspace"]["dependencies"]
    for crate, forbidden in (
        ("riftterm-mosh", set()),
        ("riftterm-et", set()),
        ("riftterm-executor", set()),
        ("riftterm-i18n", set()),
        ("riftterm-completion-runtime", set()),
        ("riftterm-automation-runtime", set()),
        ("riftterm-android", set()),
        ("riftterm-x11", set()),
        ("riftterm-browser", set()),
        ("riftterm-ai-client", set()),
        ("riftterm-agent-client", set()),
        ("riftterm-mcp-host", set()),
        ("riftterm-cloud-storage", set()),
        ("riftterm-updater", set()),
        ("riftterm-preview", set()),
        ("riftterm-translation-client", set()),
        ("riftterm-terminal-runtime", set()),
        ("riftterm-terminal", {"riftterm-terminal-runtime"}),
        ("riftterm-core", {"riftterm-completion-runtime", "riftterm-automation-runtime", "riftterm-terminal-runtime", "riftterm-sync", "riftterm-store", "riftterm-desktop", "riftterm-files", "riftterm-recording", "riftterm-remote-ops", "riftterm-transport"}),
        ("riftterm-transport", {"riftterm-terminal-runtime", "riftterm-files", "riftterm-recording", "riftterm-remote-ops", "riftterm-desktop", "riftterm-store", "riftterm-ui"}),
        ("riftterm-files", {"riftterm-terminal-runtime", "riftterm-recording", "riftterm-remote-ops", "riftterm-desktop", "riftterm-store", "riftterm-ui"}),
        ("riftterm-remote-ops", {"riftterm-terminal-runtime", "riftterm-files", "riftterm-recording", "riftterm-desktop", "riftterm-store", "riftterm-ui"}),
        ("riftterm-recording", {"riftterm-terminal-runtime", "riftterm-files", "riftterm-remote-ops", "riftterm-transport", "riftterm-desktop", "riftterm-store", "riftterm-ui"}),
        ("riftterm-sync", {
            "riftterm-store", "riftterm-desktop", "riftterm-transport", "riftterm-ui",
            "reqwest", "zed-reqwest", "hyper", "ureq", "isahc", "surf",
            "redb", "rusqlite", "sqlx", "tokio",
        }),
        ("riftterm-plugin-api", {
            "riftterm-core", "riftterm-desktop", "riftterm-store", "riftterm-transport",
            "riftterm-plugin-host", "riftterm-ui", "riftterm-terminal-gpui",
            "riftterm-files", "riftterm-recording", "riftterm-remote-ops",
        }),
        ("riftterm-plugin-host", {"riftterm-desktop", "riftterm-transport", "riftterm-ui", "riftterm-terminal-gpui", "riftterm-files", "riftterm-recording", "riftterm-remote-ops"}),
    ):
        document = tomllib.loads((ROOT / "crates" / crate / "Cargo.toml").read_text(encoding="utf-8"))
        for package in dependency_packages(document, workspace_dependencies):
            wrong_sync_direction = (
                crate == "riftterm-sync"
                and package.startswith("riftterm-")
                and package != "riftterm-core"
            )
            wrong_adapter_direction = (
                crate in {"riftterm-completion-runtime", "riftterm-automation-runtime", "riftterm-android", "riftterm-x11", "riftterm-browser", "riftterm-agent-client", "riftterm-ai-client", "riftterm-cloud-storage", "riftterm-updater", "riftterm-preview", "riftterm-translation-client"}
                # nyaterm-native-protocol keeps its pre-rename name; without
                # listing it explicitly the prefix guard would let non-wire
                # adapters depend on the helper wire contract unnoticed.
                and (package.startswith("riftterm-") or package == "nyaterm-native-protocol")
                and package != "riftterm-core"
                # Shared Android/X11/Browser wire contracts live in the independent
                # helper repository, not in this application's workspace.
                and not (crate in {"riftterm-android", "riftterm-x11", "riftterm-browser"} and package == "nyaterm-native-protocol")
            )
            wrong_mcp_direction = (
                crate == "riftterm-mcp-host"
                and package.startswith("riftterm-")
                and package not in {"riftterm-core", "riftterm-mcp-protocol"}
            )
            wrong_terminal_runtime_direction = (
                crate == "riftterm-terminal-runtime"
                and package.startswith("riftterm-")
                and package not in {"riftterm-core", "riftterm-terminal", "riftterm-transport", "riftterm-recording"}
            )
            wrong_leaf_direction = crate in {"riftterm-i18n", "riftterm-executor", "riftterm-mosh", "riftterm-et"} and package.startswith("riftterm-")
            if wrong_leaf_direction or wrong_terminal_runtime_direction or wrong_mcp_direction or wrong_sync_direction or wrong_adapter_direction or package in forbidden or package == "gpui" or package.startswith("gpui-"):
                errors.append(f"crate_boundary: {crate} must not depend on {package}")
    host_tools = tomllib.loads(
        (ROOT / "crates/riftterm-host-tools-gpui/Cargo.toml").read_text(encoding="utf-8")
    )
    for package in dependency_packages(host_tools, workspace_dependencies):
        if (package.startswith("riftterm-") and package not in {
            "riftterm-core", "riftterm-executor", "riftterm-i18n", "riftterm-remote-ops", "riftterm-ui"
        }) or (package.startswith("gpui-") and package != "gpui-platform"):
            errors.append(f"crate_boundary: riftterm-host-tools-gpui must not depend on {package}")
    terminal_presentation = tomllib.loads(
        (ROOT / "crates/riftterm-terminal-gpui/Cargo.toml").read_text(encoding="utf-8")
    )
    for package in dependency_packages(terminal_presentation, workspace_dependencies):
        if package.startswith("riftterm-") and package not in {
            "riftterm-core", "riftterm-terminal", "riftterm-ui"
        }:
            errors.append(f"crate_boundary: riftterm-terminal-gpui must not depend on {package}")
    for crate, extra in PRESENTATION_DEPENDENCIES.items():
        manifest = ROOT / "crates" / crate / "Cargo.toml"
        if not manifest.exists():
            continue
        document = tomllib.loads(manifest.read_text(encoding="utf-8"))
        for package in dependency_packages(document, workspace_dependencies):
            if (package.startswith("riftterm-") and package not in PRESENTATION_BASE | extra) or (
                package.startswith("gpui-") and package != "gpui-platform"
            ):
                errors.append(f"crate_boundary: {crate} must not depend on {package}")
    for manifest in (ROOT / "crates").glob("*/Cargo.toml"):
        crate = manifest.parent.name
        if crate.endswith("-helper"):
            continue
        document = tomllib.loads(manifest.read_text(encoding="utf-8"))
        for package in dependency_packages(document, workspace_dependencies):
            if package in {"ffmpeg-next", "ffmpeg-sys-next", "openh264", "openh264-sys2"}:
                errors.append(f"decoder_isolation: {crate} must not link {package}")
    return errors


def dependency_packages(document: dict, workspace_dependencies: dict):
    """Resolve aliases in ordinary, build, dev and target-specific dependencies."""
    for name, value in document.items():
        if name in ("dependencies", "dev-dependencies", "build-dependencies"):
            for alias, specification in value.items():
                if isinstance(specification, dict) and specification.get("workspace"):
                    specification = workspace_dependencies.get(alias, specification)
                package = specification.get("package", alias) if isinstance(specification, dict) else alias
                yield package.replace("_", "-")
        elif isinstance(value, dict):
            yield from dependency_packages(value, workspace_dependencies)


def sync_classification_errors() -> list[str]:
    """Require a deliberate sync policy when a persisted model gains a field."""
    core = ROOT / "crates" / "riftterm-core" / "src"
    catalog = json.loads((core / "sync_schema" / "fields.json").read_text(encoding="utf-8"))
    errors: list[str] = []
    for model, entry in catalog.items():
        source = (core / entry["source"]).read_text(encoding="utf-8")
        declaration = re.search(r"(?:pub(?:\([^)]*\))? )?(?:struct|enum) " + re.escape(model) + r"\s*\{", source)
        if declaration is None:
            errors.append(f"sync_schema: classification refers to missing model {model}")
            continue
        start = end = declaration.end()
        depth = 1
        while depth and end < len(source):
            depth += (source[end] == "{") - (source[end] == "}")
            end += 1
        fields = set(re.findall(r"^\s+(?:pub )?(\w+)\s*:", source[start:end - 1], re.MULTILINE))
        policies = entry["fields"]
        for field in fields - policies.keys():
            errors.append(f"sync_schema: {model}.{field} needs explicit field classification")
        for field in policies.keys() - fields:
            errors.append(f"sync_schema: stale classification for {model}.{field}")
        for field, policy in policies.items():
            if policy not in {"identity", "local", "secret", "split", "unsupported"} and not re.fullmatch(r"(?:portable|conditional):[a-z_]+", policy):
                errors.append(f"sync_schema: invalid policy for {model}.{field}")
    return errors


def main() -> int:
    try:
        allowlist = load_allowlist()
    except (OSError, ValueError, json.JSONDecodeError) as error:
        print(f"architecture check configuration error: {error}", file=sys.stderr)
        return 2

    errors: list[str] = []
    path_declarations = matching_counts(re.compile(r"#\s*\[\s*path\s*="), RUST_FILES)
    for path, count in path_declarations.items():
        errors.append(f"module_tree: #[path] is forbidden in {path} ({count})")

    wildcard_imports = matching_counts(re.compile(r"\buse\s+super::\*\s*;"), RUST_FILES)
    errors.extend(check_budget("wildcard_super_import", wildcard_imports, allowlist))

    feature_files = tuple(
        path
        for path in RUST_FILES
        if relative(path).startswith("crates/riftterm-desktop/src/features/")
    )
    thread_spawns = matching_counts(
        re.compile(r"\b(?:std::thread|thread)::spawn\s*\("), feature_files
    )
    errors.extend(check_budget("desktop_feature_thread_spawn", thread_spawns, allowlist))

    desktop_files = tuple(
        path
        for path in RUST_FILES
        if relative(path).startswith("crates/riftterm-desktop/src/")
    )
    thread_builders = matching_counts(
        re.compile(r"\b(?:std::)?thread::Builder::new\s*\(\s*\)"), desktop_files
    )
    errors.extend(check_budget("desktop_thread_builder", thread_builders, allowlist))

    runtime_files = tuple(
        path for path in RUST_FILES
        if relative(path).startswith("crates/riftterm-terminal-runtime/src/")
    )
    runtime_thread_builders = matching_counts(
        re.compile(r"\b(?:std::)?thread::Builder::new\s*\(\s*\)"), runtime_files
    )
    errors.extend(check_budget("terminal_runtime_thread_builder", runtime_thread_builders, allowlist))

    # The hex byte grid owns its cell geometry. Ordinary UI follows the window rem.
    ui_crates = {"riftterm-ui", "riftterm-desktop", "riftterm-host-tools-gpui", *PRESENTATION_DEPENDENCIES}
    ui_files = tuple(
        path for path in RUST_FILES
        if path.relative_to(ROOT / "crates").parts[0] in ui_crates
        and "tests" not in path.parts
        and path.stem != "tests" and not path.stem.endswith("_tests")
        and relative(path) != "crates/riftterm-ui/src/hex_editor/view.rs"
    )
    fixed_sizes = matching_counts(
        re.compile(r"\.text_size\s*\(\s*(?:gpui::)?px\s*\(\s*\d"), ui_files
    )
    for path, count in fixed_sizes.items():
        errors.append(f"typography: use riftterm_ui::typography instead of fixed pixels in {path} ({count})")

    raw_scrolls = matching_counts(
        re.compile(r"\.overflow_(?:x_|y_)?scroll\s*\(\s*\)"), RUST_FILES
    )
    errors.extend(check_budget("raw_scroll_container", raw_scrolls, allowlist))
    errors.extend(dependency_errors())
    errors.extend(sync_classification_errors())

    if errors:
        print("Architecture check failed:", file=sys.stderr)
        for error in sorted(errors):
            print(f"- {error}", file=sys.stderr)
        return 1
    print("Architecture check passed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
