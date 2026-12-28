use std::time::{Duration, Instant};

use gpui::{AppContext as _, TestAppContext};
use riftterm_core::{AppRuntime, RuntimeMode};
use riftterm_store::StoreDomain;

use super::DesktopController;
use crate::app_shell::AppShellStartup;
use crate::test_support::{TestAppCleanup, TestConfigDir};

#[test]
fn workspace_close_releases_settings_and_updates_restore_lists_only_after_successful_persistence() {
    use super::WorkspaceWindow;
    use crate::app_shell::{AppShell, AppShellLifecycle};
    use gpui::{EmptyView, px, size};
    use riftterm_core::{
        DeviceWindowManifest, DeviceWindowState, MainWindowBounds, MainWindowState, WorkspaceId,
        WorkspaceRestoreManifest, WorkspaceRestoreState,
    };
    use riftterm_store::{
        ConnectionStore, LoadDeviceWindowManifest, LoadWorkspaceRestoreManifest, StorageError,
        store_request,
    };

    for fail_save in [false, true] {
        let root = TestConfigDir::new("riftterm-workspace-close-restore");
        let mut cx = TestAppContext::single();
        let _cleanup = TestAppCleanup::new(&cx);
        let ids = [WorkspaceId::new(), WorkspaceId::new()];
        let mut manifest = WorkspaceRestoreManifest::single(WorkspaceRestoreState::empty(ids[0]));
        manifest
            .workspaces
            .push(WorkspaceRestoreState::empty(ids[1]));
        manifest.most_recent_workspace_id = Some(ids[1]);
        manifest
            .extra
            .insert("future_manifest".into(), serde_json::json!(true));
        manifest.workspaces[0]
            .extra
            .insert("future_workspace".into(), serde_json::json!([1, 2]));
        let mut device = DeviceWindowManifest::empty();
        device.window_order = ids.to_vec();
        device.most_recent_workspace_id = Some(ids[1]);
        device
            .extra
            .insert("future_device".into(), serde_json::json!(true));
        device.windows = ids
            .iter()
            .map(|id| DeviceWindowState {
                workspace_id: *id,
                window: MainWindowState::new(
                    None,
                    MainWindowBounds {
                        x: 0,
                        y: 0,
                        width: 900,
                        height: 700,
                    },
                    false,
                ),
                extra: Default::default(),
            })
            .collect();
        {
            let store = ConnectionStore::open(root.join("config")).unwrap();
            store
                .save_restore_manifests_atomically(&manifest, &device)
                .unwrap();
        }
        let runtime = AppRuntime::from_parts_for_test(
            RuntimeMode::Portable,
            root.path().into(),
            root.join("config"),
            root.join("logs"),
            root.join("cache"),
            None,
        );
        let startup = AppShellStartup::prepare(&runtime);
        let store = startup.shared_store_runtime().unwrap();
        let controller = cx.new(|cx| DesktopController::new(runtime.clone(), startup, cx));
        let session_hub = cx.read(|cx| controller.read(cx).session_hub.clone());
        // Keep shells alive without rendering them: this exercises the real
        // persistence lifecycle without making worker completion depend on font layout.
        let mut shells = Vec::new();
        for id in ids {
            let startup = cx.read(|cx| controller.read(cx).startup.for_workspace(id));
            let shell = cx.new(|cx| {
                AppShell::new(
                    runtime.clone(),
                    None,
                    startup,
                    id,
                    controller.clone(),
                    session_hub.clone(),
                    cx,
                )
            });
            let handle = cx.open_window(size(px(900.), px(700.)), |_, _| EmptyView);
            controller.update(&mut cx, |controller, _| {
                controller.windows.insert(
                    id,
                    WorkspaceWindow {
                        handle: handle.into(),
                        shell: shell.downgrade(),
                    },
                );
            });
            shells.push(shell);
        }
        let closing_shell = controller.update(&mut cx, |controller, cx| {
            assert!(!controller.activate_or_claim_settings(ids[1], None, cx));
            let closing_shell = controller.windows[&ids[1]].shell.upgrade().unwrap();
            let task = store
                .ui_client()
                .try_submit(
                    0,
                    store_request(StoreDomain::Sessions, move |_| {
                        if fail_save {
                            Err(StorageError::InvalidData(
                                "simulated workspace save failure".into(),
                            ))
                        } else {
                            Ok(())
                        }
                    }),
                )
                .unwrap();
            controller
                .request_close_workspace(ids[1], task, cx)
                .unwrap();
            assert!(controller.activate_or_claim_settings(ids[0], None, cx));
            assert_eq!(controller.settings_owner, Some(ids[1]));
            closing_shell
        });
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            cx.run_until_parked();
            if cx.read(|cx| controller.read(cx).closing_workspaces.is_empty()) {
                break;
            }
            assert!(Instant::now() < deadline, "workspace close did not finish");
            std::thread::sleep(Duration::from_millis(1));
        }
        let loaded = store
            .blocking_client()
            .request(0, LoadWorkspaceRestoreManifest)
            .unwrap()
            .outcome
            .unwrap();
        let windows = store
            .blocking_client()
            .request(0, LoadDeviceWindowManifest(ids[0]))
            .unwrap()
            .outcome
            .unwrap();
        controller.update(&mut cx, |controller, cx| {
            if fail_save {
                assert_eq!(controller.settings_owner, Some(ids[1]));
                assert!(controller.activate_or_claim_settings(ids[0], None, cx));
                assert_eq!(controller.settings_owner, Some(ids[1]));
            } else {
                assert_eq!(controller.settings_owner, None);
                assert!(!controller.activate_or_claim_settings(ids[0], None, cx));
                assert_eq!(controller.settings_owner, Some(ids[0]));
            }
        });
        if fail_save {
            assert_eq!(loaded, manifest);
            assert_eq!(windows, device);
            assert_eq!(cx.read(|cx| controller.read(cx).workspace_count()), 2);
            assert!(cx.read(|cx| matches!(
                closing_shell.read(cx).lifecycle,
                AppShellLifecycle::FlushFailed(_)
            )));
        } else {
            manifest
                .workspaces
                .retain(|workspace| workspace.id != ids[1]);
            manifest.most_recent_workspace_id = Some(ids[0]);
            device.windows.retain(|entry| entry.workspace_id != ids[1]);
            device.window_order.retain(|id| *id != ids[1]);
            device.most_recent_workspace_id = Some(ids[0]);
            assert_eq!(loaded, manifest);
            assert_eq!(windows, device);
            assert_eq!(cx.read(|cx| controller.read(cx).workspace_count()), 1);
            // The same startup reader used by a cold launch sees only the retained workspace.
            let restored = store
                .blocking_client()
                .request(0, riftterm_store::LoadWorkspaceStartupRestore)
                .unwrap()
                .outcome
                .unwrap();
            assert_eq!(
                restored
                    .manifest
                    .workspaces
                    .iter()
                    .map(|workspace| workspace.id)
                    .collect::<Vec<_>>(),
                vec![ids[0]]
            );
        }
    }
}

#[test]
fn cancelled_exit_reopens_process_admission_without_closing_the_scheduler() {
    let dir = TestConfigDir::new("riftterm-sync-shutdown-resume");
    let mut cx = TestAppContext::single();
    let _cleanup = TestAppCleanup::new(&cx);
    let runtime = AppRuntime::from_parts_for_test(
        RuntimeMode::Portable,
        dir.path().into(),
        dir.join("config"),
        dir.join("logs"),
        dir.join("cache"),
        None,
    );
    let startup = AppShellStartup::prepare(&runtime);
    let controller = cx.new(|cx| DesktopController::new(runtime, startup, cx));
    controller.update(&mut cx, |controller, cx| {
        assert!(controller.begin_process_quit(cx));
        assert!(!controller.begin_process_quit(cx));
        controller.cancel_process_quit(cx);
        assert!(
            controller
                .update_store
                .read(cx)
                .blocking_jobs()
                .submit_detached("retry", |_| {})
                .is_ok()
        );
        assert!(controller.begin_process_quit(cx));
        controller.cancel_process_quit(cx);
    });
}
