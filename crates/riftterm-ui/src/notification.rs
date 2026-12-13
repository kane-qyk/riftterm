use gpui::{App, SharedString, Window};
use gpui_kit::component::{
    WindowExt as _,
    notification::{Notification, NotificationType},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RiftNotificationKind {
    Success,
    Warning,
    Error,
}

/// In-app operation feedback. Stable operation keys replace duplicate toasts.
pub trait RiftNotificationWindowExt {
    fn notify_operation(
        &mut self,
        key: impl Into<SharedString>,
        kind: RiftNotificationKind,
        message: impl Into<SharedString>,
        cx: &mut App,
    );
}

impl RiftNotificationWindowExt for Window {
    fn notify_operation(
        &mut self,
        key: impl Into<SharedString>,
        kind: RiftNotificationKind,
        message: impl Into<SharedString>,
        cx: &mut App,
    ) {
        let notification = Notification::new()
            .id1::<RiftNotificationKind>(key.into())
            .message(message)
            .with_type(match kind {
                RiftNotificationKind::Success => NotificationType::Success,
                RiftNotificationKind::Warning => NotificationType::Warning,
                RiftNotificationKind::Error => NotificationType::Error,
            })
            .autohide(kind == RiftNotificationKind::Success);
        self.push_notification(notification, cx);
    }
}
