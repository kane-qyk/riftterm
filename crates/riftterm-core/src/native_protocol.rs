//! Frozen persisted identity for native-component preferences.
//!
//! The helper runtime and its pinned native-protocol contract are removed.
//! Only the serde identity of stored component IDs remains so existing
//! `native_component_preferences` data keeps deserializing. Do not reshape
//! the variants or their serialized names.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NativeComponentId {
    Spice,
    Rdp,
    Vnc,
    Android,
    X11,
    Mtp,
    Browser,
}

#[cfg(test)]
mod tests {
    use super::NativeComponentId;

    /// Data written by earlier RiftTerm versions keys component preferences
    /// by these snake_case names; it must keep loading unchanged.
    #[test]
    fn frozen_native_component_ids_keep_their_serialized_names() {
        for (id, name) in [
            (NativeComponentId::Spice, "\"spice\""),
            (NativeComponentId::Rdp, "\"rdp\""),
            (NativeComponentId::Vnc, "\"vnc\""),
            (NativeComponentId::Android, "\"android\""),
            (NativeComponentId::X11, "\"x11\""),
            (NativeComponentId::Mtp, "\"mtp\""),
            (NativeComponentId::Browser, "\"browser\""),
        ] {
            assert_eq!(serde_json::to_string(&id).unwrap(), name);
            assert_eq!(serde_json::from_str::<NativeComponentId>(name).unwrap(), id);
        }
    }
}
