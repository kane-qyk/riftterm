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
                "riftterm-terminal-gpui",
                "riftterm-files", "riftterm-recording", "riftterm-remote-ops",
                "riftterm-core", "riftterm-android", "riftterm-transport", "riftterm-terminal", "riftterm-store", "riftterm-sync",
                "riftterm-remote-desktop", "riftterm-desktop", "riftterm-plugin-api", "riftterm-plugin-host",
                "riftterm-mcp-host", "riftterm-agent-client",
                "riftterm-ai-client", "riftterm-cloud-storage", "riftterm-updater", "riftterm-preview", "riftterm-translation-client",
            )
            for crate in crates:
                directory = root / "crates" / crate
                directory.mkdir(parents=True)
                document = sdk if crate == "riftterm-plugin-api" else host if crate == "riftterm-plugin-host" else ""
                document = (overrides or {}).get(crate, document)
                (directory / "Cargo.toml").write_text(document, encoding="utf-8")
            with patch.object(check_architecture, "ROOT", root):
                return check_architecture.dependency_errors()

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
