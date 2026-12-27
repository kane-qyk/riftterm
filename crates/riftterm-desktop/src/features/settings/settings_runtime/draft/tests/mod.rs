use crate::entities::OverlayStore;
use crate::entities::StartupRestoreStore;
use crate::entities::UiStoreHandles;
use crate::features::RiftTermApp;
use gpui::AppContext as _;
use gpui::TestAppContext;
use riftterm_core::AppRuntime;
use riftterm_core::RuntimeMode;
use riftterm_core::uuid;

mod appearance;
mod concurrency;
mod keyword_import;
mod lifecycle;
mod terminal;
mod workspace_layout;

/// A real store runtime, because these tests are about what reaches disk.
pub(super) fn app(cx: &mut TestAppContext) -> gpui::Entity<RiftTermApp> {
    // A uuid rather than a clock reading: these tests run in parallel and
    // Windows' ~15ms clock granularity lets a nanosecond timestamp repeat,
    // which would share one config dir and so one settings database.
    let root = std::env::temp_dir().join(format!(
        "riftterm-settings-draft-{}-{}",
        std::process::id(),
        uuid()
    ));
    let runtime = AppRuntime::from_parts_for_test(
        RuntimeMode::Portable,
        root.clone(),
        root.join("config"),
        root.join("logs"),
        root.join("cache"),
        None,
    );
    let stores = UiStoreHandles {
        startup_restore: cx.new(|_| StartupRestoreStore::default()),
        overlays: cx.new(|_| OverlayStore::default()),
    };
    cx.new(|cx| RiftTermApp::new(runtime, stores, cx))
}

pub(super) fn stored_header_status(
    app: &gpui::Entity<RiftTermApp>,
    cx: &mut TestAppContext,
) -> (String, bool) {
    let summary = cx
        .update_entity(app, |app, _| {
            app.store_blocking_client()
                .request_fn(riftterm_store::StoreDomain::Settings, |store| {
                    store.load_app_settings_summary()
                })
        })
        .expect("load stored settings");
    (
        summary.ui_header_status_mode,
        summary.ui_header_status_visible,
    )
}

pub(super) fn finish_theme_jobs(app: &gpui::Entity<RiftTermApp>, cx: &mut TestAppContext) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        cx.run_until_parked();
        if !cx.update_entity(app, |app, _| app.settings.theme_designer().submitting) {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "theme commit did not complete"
        );
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    cx.run_until_parked();
}

/// Makes the ordinary settings draft invalid: the master-password switch is
/// enabled with no stored password and no staged draft, so apply must block.
pub(super) fn stage_invalid_draft(app: &mut RiftTermApp) {
    app.settings
        .toggle_master_password()
        .expect("stage master password");
    assert!(app.settings_draft_dirty());
    assert!(app.pending_settings_validation_error().is_some());
}

pub(super) fn stored_settings(
    app: &gpui::Entity<RiftTermApp>,
    cx: &mut TestAppContext,
) -> riftterm_core::AppSettingsSummary {
    app.update(cx, |app, _| {
        app.store_blocking_client()
            .request_fn(riftterm_store::StoreDomain::Settings, |store| {
                Ok(store.load_app_settings_summary()?)
            })
            .expect("load saved settings")
    })
}

pub(super) fn finish_settings_apply(app: &gpui::Entity<RiftTermApp>, cx: &mut TestAppContext) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        cx.run_until_parked();
        if app.read_with(cx, |app, _| {
            app.settings.store_status().message == rust_i18n::t!("settings.applied")
        }) {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "settings apply did not complete"
        );
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

/// Write settings straight into the store, bypassing the draft/apply path.
pub(super) fn pull_terminal_scrollback_into_store(
    app: &gpui::Entity<RiftTermApp>,
    cx: &mut TestAppContext,
) {
    cx.update_entity(app, |app, _| {
        app.store_blocking_client()
            .request_fn(riftterm_store::StoreDomain::Settings, |store| {
                let mut settings = store.load_app_settings_summary()?;
                settings.terminal_scrollback_lines = 4242;
                store.save_terminal_settings(&settings)
            })
            .unwrap();
    });
}

/// Store replies are delivered from another thread, so `run_until_parked`
/// alone does not wait for them (`applying_a_draft_persists_the_header_status_mode`).
pub(super) fn wait_for_the_pulled_settings(
    app: &gpui::Entity<RiftTermApp>,
    cx: &mut TestAppContext,
) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        cx.run_until_parked();
        if cx.update_entity(app, |app, _| {
            app.settings.summary().terminal_scrollback_lines == 4242
        }) {
            return;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "the store refresh never reached the in-memory settings"
        );
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}
