"""Keep crate boundaries effective for aliases and platform dependencies."""
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from scripts.ci import check_architecture


class PluginDependencyTests(unittest.TestCase):
    def check_dependencies(self, sdk, host, overrides=None):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / "Cargo.toml").write_text(
                '[workspace.dependencies]\nhidden-transport = { package = "riftterm-transport", version = "1" }\n',
                encoding="utf-8",
            )
            crates = (
                "riftterm-executor", "riftterm-host-tools-gpui",
                "riftterm-terminal-gpui", "riftterm-terminal-runtime",
                "riftterm-i18n", "riftterm-completion-runtime", "riftterm-automation-runtime",
                "riftterm-files", "riftterm-recording", "riftterm-remote-ops",
                "riftterm-core", "riftterm-android", "riftterm-x11", "riftterm-browser", "riftterm-mosh", "riftterm-et",
                "riftterm-transport", "riftterm-terminal", "riftterm-store", "riftterm-sync",
                "riftterm-remote-desktop", "riftterm-desktop", "riftterm-plugin-api", "riftterm-plugin-host",
                "riftterm-mcp-host", "riftterm-agent-client",
                "riftterm-ai-client", "riftterm-cloud-storage", "riftterm-updater", "riftterm-preview", "riftterm-translation-client",
            )
            crates = (*crates, *check_architecture.PRESENTATION_DEPENDENCIES)
            for crate in crates:
                directory = root / "crates" / crate
                directory.mkdir(parents=True)
                document = sdk if crate == "riftterm-plugin-api" else host if crate == "riftterm-plugin-host" else ""
                document = (overrides or {}).get(crate, document)
                (directory / "Cargo.toml").write_text(document, encoding="utf-8")
            with patch.object(check_architecture, "ROOT", root):
                return check_architecture.dependency_errors()

    def test_feature_presentations_reject_runtime_and_cross_feature_dependencies(self):
        forbidden = {"riftterm-desktop", "riftterm-store", "riftterm-transport", "gpui-kit", "gpui-base"}
        for source, extra in check_architecture.PRESENTATION_DEPENDENCIES.items():
            allowed = check_architecture.PRESENTATION_BASE | extra | {"gpui", "gpui-platform"}
            targets = allowed | forbidden | set(check_architecture.PRESENTATION_DEPENDENCIES)
            for target in sorted(targets):
                for section in ["dependencies", "dev-dependencies", "build-dependencies", "target.'cfg(windows)'.dev-dependencies"]:
                    with self.subTest(source=source, target=target, section=section):
                        errors = self.check_dependencies("", "", {source:
                            f'[{section}]\nhidden = {{ package = "{target}", version = "1" }}\n'})
                        self.assertEqual(errors, [] if target in allowed else [
                            f"crate_boundary: {source} must not depend on {target}"])

    def test_executor_and_host_tools_boundaries_include_aliases_and_test_dependencies(self):
        allowed_host_tools = {"riftterm-core", "riftterm-executor", "riftterm-i18n", "riftterm-remote-ops", "riftterm-ui", "gpui", "gpui-platform"}
        packages = allowed_host_tools | {"riftterm-desktop", "riftterm-store", "riftterm-transport", "gpui-kit", "gpui-component", "gpui-base"}
        for source in ["riftterm-executor", "riftterm-host-tools-gpui"]:
            for target in sorted(packages):
                for section in ["dependencies", "dev-dependencies", "build-dependencies", "target.'cfg(windows)'.dev-dependencies"]:
                    with self.subTest(source=source, target=target, section=section):
                        errors = self.check_dependencies("", "", {source:
                            f'[{section}]\nhidden = {{ package = "{target}", version = "1" }}\n'})
                        allowed = source == "riftterm-host-tools-gpui" and target in allowed_host_tools
                        self.assertEqual(errors, [] if allowed else [f"crate_boundary: {source} must not depend on {target}"])
            self.assertEqual(self.check_dependencies("", "", {source:
                '[dev-dependencies]\nhidden-transport.workspace = true\n'}),
                [f"crate_boundary: {source} must not depend on riftterm-transport"])

    def test_catalog_and_runtime_dependencies_include_aliased_dev_and_target_entries(self):
        runtimes = {"riftterm-completion-runtime", "riftterm-automation-runtime"}
        for source in ["riftterm-i18n", "riftterm-mosh", "riftterm-et", *sorted(runtimes)]:
            for target in ["riftterm-core", "riftterm-desktop", "riftterm-store", "riftterm-ui", "riftterm-i18n", *sorted(runtimes), "gpui_platform"]:
                for section in ["dependencies", "dev-dependencies", "build-dependencies", "target.'cfg(windows)'.dev-dependencies"]:
                    with self.subTest(source=source, target=target, section=section):
                        errors = self.check_dependencies("", "", {source:
                            f'[{section}]\nhidden = {{ package = "{target}", version = "1" }}\n'})
                        allowed = source in runtimes and target == "riftterm-core"
                        expected = [] if allowed else [f"crate_boundary: {source} must not depend on {target.replace('_', '-')}" ]
                        self.assertEqual(errors, expected)
            self.assertEqual(self.check_dependencies("", "", {source:
                '[dev-dependencies]\nhidden-transport.workspace = true\n'}),
                [f"crate_boundary: {source} must not depend on riftterm-transport"])

        for runtime in sorted(runtimes):
            self.assertEqual(self.check_dependencies("", "", {"riftterm-core":
                f'[dev-dependencies]\nhidden = {{ package = "{runtime}", version = "1" }}\n'}),
                [f"crate_boundary: riftterm-core must not depend on {runtime}"])

    def test_terminal_runtime_accepts_only_its_four_workspace_dependencies(self):
        allowed = {"riftterm-core", "riftterm-terminal", "riftterm-transport", "riftterm-recording"}
        for package in sorted(allowed | {"riftterm-desktop", "riftterm-terminal-gpui", "riftterm-ui", "riftterm-store", "riftterm-files", "gpui-platform"}):
            for section in ["dependencies", "dev-dependencies", "build-dependencies", "target.'cfg(windows)'.dev-dependencies"]:
                with self.subTest(package=package, section=section):
                    errors = self.check_dependencies("", "", {"riftterm-terminal-runtime":
                        f'[{section}]\nhidden = {{ package = "{package}", version = "1" }}\n'})
                    self.assertEqual(errors, [] if package in allowed else [
                        f"crate_boundary: riftterm-terminal-runtime must not depend on {package}"])

    def test_terminal_runtime_never_becomes_a_lower_level_dependency(self):
        for crate in ["riftterm-core", "riftterm-terminal", "riftterm-transport", "riftterm-recording", "riftterm-files", "riftterm-remote-ops"]:
            with self.subTest(crate=crate):
                errors = self.check_dependencies("", "", {crate:
                    '[dev-dependencies]\nhidden = { package = "riftterm-terminal-runtime", version = "1" }\n'})
                self.assertEqual(errors, [f"crate_boundary: {crate} must not depend on riftterm-terminal-runtime"])

    def test_guest_and_host_keep_their_allowed_dependencies(self):
        self.assertEqual(self.check_dependencies(
            '[dependencies]\nwit-bindgen = "0.49"\n',
            '[dependencies]\nriftterm-core = "1"\nriftterm-store = "1"\nwasmtime = "39"\n',
        ), [])

    def test_workspace_alias_cannot_hide_sdk_transport_dependency(self):
        errors = self.check_dependencies('[dependencies]\nhidden-transport.workspace = true\n', "")
        self.assertEqual(errors, ["crate_boundary: riftterm-plugin-api must not depend on riftterm-transport"])

    def test_target_and_build_aliases_cannot_hide_presentation_dependencies(self):
        errors = self.check_dependencies(
            '[target.\'cfg(windows)\'.dev-dependencies]\npresentation = { package = "gpui-base", version = "1" }\n',
            '[build-dependencies]\nshell = { package = "riftterm-desktop", version = "1" }\n',
        )
        self.assertCountEqual(errors, [
            "crate_boundary: riftterm-plugin-api must not depend on gpui-base",
            "crate_boundary: riftterm-plugin-host must not depend on riftterm-desktop",
        ])

    def test_transport_cannot_depend_on_business_crates_even_through_aliases(self):
        for crate in ["riftterm-files", "riftterm-recording", "riftterm-remote-ops"]:
            with self.subTest(crate=crate):
                errors = self.check_dependencies("", "", {"riftterm-transport":
                    f'[target.\'cfg(windows)\'.dev-dependencies]\nhidden = {{ package = "{crate}", version = "1" }}\n'})
                self.assertEqual(errors, [f"crate_boundary: riftterm-transport must not depend on {crate}"])

    def test_business_crates_remain_independent_and_recording_needs_no_transport(self):
        for source, target in [("riftterm-files", "riftterm-remote-ops"),
                               ("riftterm-remote-ops", "riftterm-recording"),
                               ("riftterm-recording", "riftterm-transport")]:
            with self.subTest(source=source, target=target):
                errors = self.check_dependencies("", "", {source:
                    f'[dependencies]\nhidden = {{ package = "{target}", version = "1" }}\n'})
                self.assertEqual(errors, [f"crate_boundary: {source} must not depend on {target}"])

    def test_native_adapters_accept_core_and_network_dependencies(self):
        for crate in ["riftterm-ai-client", "riftterm-cloud-storage", "riftterm-updater", "riftterm-preview", "riftterm-translation-client"]:
            with self.subTest(crate=crate):
                self.assertEqual(self.check_dependencies("", "", {crate:
                    '[dependencies]\nriftterm-core = "1"\nreqwest = "0.13"\ntokio = "1"\n'}), [])

    def test_native_adapters_accept_external_wire_contract_but_reject_application_dependencies(self):
        allowed = {"riftterm-core", "nyaterm-native-protocol"}
        for source in ["riftterm-android", "riftterm-x11", "riftterm-browser"]:
            self.check_native_wire_dependencies(source, allowed)

        self.assertEqual(self.check_dependencies("", "", {"riftterm-ai-client":
            '[dependencies]\nhidden = { package = "nyaterm-native-protocol", version = "1" }\n'}),
            ["crate_boundary: riftterm-ai-client must not depend on nyaterm-native-protocol"])

    def check_native_wire_dependencies(self, source, allowed):
        for target in sorted(allowed | {"riftterm-desktop", "riftterm-transport", "riftterm-files",
                                       "riftterm-store", "riftterm-ui", "gpui-platform"}):
            for section in ["dependencies", "dev-dependencies", "build-dependencies",
                            "target.'cfg(windows)'.dependencies",
                            "target.'cfg(windows)'.dev-dependencies",
                            "target.'cfg(windows)'.build-dependencies"]:
                with self.subTest(source=source, target=target, section=section):
                    errors = self.check_dependencies("", "", {source:
                        f'[{section}]\nhidden = {{ package = "{target}", version = "1" }}\n'})
                    self.assertEqual(errors, [] if target in allowed else [
                        f"crate_boundary: {source} must not depend on {target}"])

    def test_native_adapters_reject_all_other_project_crates_in_every_dependency_category(self):
        for source in ["riftterm-ai-client", "riftterm-cloud-storage", "riftterm-updater", "riftterm-preview", "riftterm-translation-client"]:
            for target in ["riftterm-desktop", "riftterm-store", "riftterm-ui",
                           "riftterm-transport", "riftterm-files", "riftterm-sync",
                           "riftterm-recording", "riftterm-remote-ops",
                           *[crate for crate in ["riftterm-ai-client", "riftterm-cloud-storage", "riftterm-updater", "riftterm-preview", "riftterm-translation-client"]
                             if crate != source]]:
                for section in ["dependencies", "dev-dependencies", "build-dependencies",
                                "target.'cfg(windows)'.dependencies",
                                "target.'cfg(windows)'.dev-dependencies",
                                "target.'cfg(windows)'.build-dependencies"]:
                    with self.subTest(source=source, target=target, section=section):
                        errors = self.check_dependencies("", "", {source:
                            f'[{section}]\nhidden = {{ package = "{target}", version = "1" }}\n'})
                        self.assertEqual(errors, [f"crate_boundary: {source} must not depend on {target}"])

    def test_workspace_alias_cannot_hide_native_adapter_transport_dependency(self):
        for crate in ["riftterm-ai-client", "riftterm-cloud-storage", "riftterm-updater", "riftterm-preview", "riftterm-translation-client"]:
            with self.subTest(crate=crate):
                errors = self.check_dependencies("", "", {crate:
                    '[dev-dependencies]\nhidden-transport.workspace = true\n'})
                self.assertEqual(errors, [f"crate_boundary: {crate} must not depend on riftterm-transport"])

    def test_native_adapters_reject_aliased_gpui_platform_and_components(self):
        for crate in ["riftterm-ai-client", "riftterm-cloud-storage", "riftterm-updater", "riftterm-preview", "riftterm-translation-client"]:
            for package in ["gpui", "gpui_platform", "gpui-kit", "gpui-base"]:
                with self.subTest(crate=crate, package=package):
                    errors = self.check_dependencies("", "", {crate:
                        f'[target.\'cfg(windows)\'.dev-dependencies]\nhidden = {{ package = "{package}", version = "1" }}\n'})
                    normalized = package.replace("_", "-")
                    self.assertEqual(errors, [f"crate_boundary: {crate} must not depend on {normalized}"])

    def test_agent_and_mcp_adapters_enforce_dependencies_in_all_categories(self):
        sections = ["dependencies", "dev-dependencies", "build-dependencies",
                    "target.'cfg(windows)'.dependencies", "target.'cfg(windows)'.dev-dependencies",
                    "target.'cfg(windows)'.build-dependencies"]
        for source in ["riftterm-agent-client", "riftterm-mcp-host"]:
            allowed = {"riftterm-core"}
            if source == "riftterm-mcp-host":
                allowed.add("riftterm-mcp-protocol")
            for target in ["riftterm-core", "riftterm-mcp-protocol", "riftterm-agent-client",
                           "riftterm-mcp-host", "riftterm-ai-client", "riftterm-desktop",
                           "riftterm-store", "riftterm-transport", "riftterm-files",
                           "gpui", "gpui_platform", "gpui-kit"]:
                if source == target:
                    continue
                for section in sections:
                    with self.subTest(source=source, target=target, section=section):
                        errors = self.check_dependencies("", "", {source:
                            f'[{section}]\nhidden = {{ package = "{target}", version = "1" }}\n'})
                        expected = [] if target in allowed else [f"crate_boundary: {source} must not depend on {target.replace('_', '-')}" ]
                        self.assertEqual(errors, expected)
            self.assertEqual(self.check_dependencies("", "", {source:
                '[dev-dependencies]\nhidden-transport.workspace = true\n'}),
                [f"crate_boundary: {source} must not depend on riftterm-transport"])


    def test_terminal_presentation_accepts_ui_but_rejects_reverse_dependencies(self):
        for section in ["dependencies", "dev-dependencies", "build-dependencies",
                        "target.'cfg(windows)'.dependencies", "target.'cfg(windows)'.dev-dependencies",
                        "target.'cfg(windows)'.build-dependencies"]:
            for package in ["riftterm-desktop", "riftterm-store", "riftterm-files",
                            "riftterm-core", "riftterm-terminal", "riftterm-ui", "gpui"]:
                with self.subTest(section=section, package=package):
                    errors = self.check_dependencies("", "", {"riftterm-terminal-gpui":
                        f'[{section}]\nhidden = {{ package = "{package}", version = "1" }}\n'})
                    expected = [f"crate_boundary: riftterm-terminal-gpui must not depend on {package}"] if package in {"riftterm-desktop", "riftterm-store", "riftterm-files"} else []
                    self.assertEqual(errors, expected)
        self.assertEqual(self.check_dependencies("", "", {"riftterm-terminal-gpui":
            '[dev-dependencies]\nhidden-transport.workspace = true\n'}),
            ["crate_boundary: riftterm-terminal-gpui must not depend on riftterm-transport"])


if __name__ == "__main__":
    unittest.main()
