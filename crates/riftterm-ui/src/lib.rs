//! Shared GPUI theme tokens and reusable presentation widgets for RiftTerm.

pub mod action_layout;

mod app_menu_bar;
mod button;
pub mod chat;
pub mod child_window;
mod command;
mod compact_menu;
pub mod dialog;
pub mod document_editor;
pub mod document_snapshot;
pub mod document_syntax;
pub mod file_navigation;
pub mod hex_editor;
mod hover_card;
pub mod icons;
mod input;
pub mod input_chrome;
mod input_focus;
pub mod markdown;
mod menu;
mod native_overlay;
pub mod notification;
mod number_input;
pub mod overlay;
pub mod plot;
mod popover;
pub mod presentation;
pub mod questionnaire;
pub mod resize_handle;
mod root;
mod selectable_text;
mod selection;
mod settings;
pub mod sizing;
pub mod tab_close;
mod tabs;
pub mod text;
mod theme;
mod theme_bridge;
mod tooltip;
pub mod typography;
mod widgets;
pub mod window_chrome;

pub use app_menu_bar::{RiftAppMenu, RiftAppMenuBar};
pub use button::{RiftButton, RiftButtonVariant, RiftIconButton};
pub use child_window::{ChildWindowSlot, activate_child_window};
pub use command::{
    RiftCommand, RiftCommandIndex, RiftCommandItem, RiftCommandState, command_row_highlight_index,
    command_row_selection_wash,
};
pub use compact_menu::RiftCompactMenuRow;
pub use dialog::{
    RiftConfirmDialog, RiftDialog, RiftDialogFooter, RiftDialogHandle, RiftDialogWindowExt,
};
pub use document_editor::{RiftDocumentEditor, RiftDocumentEditorEvent, RiftDocumentEditorState};
pub use gpui_kit::component::FocusTrapElement as RiftFocusTrap;
pub use gpui_kit::component::Icon as RiftIcon;
pub use gpui_kit::component::collapsible::Collapsible as RiftCollapsible;
pub use gpui_kit::component::color_picker::{
    ColorPicker as RiftColorPicker, ColorPickerEvent as RiftColorPickerEvent,
    ColorPickerState as RiftColorPickerState, ColorSelect,
};
pub use gpui_kit::component::input::{
    Copy as RiftCopy, Cut as RiftCut, Paste as RiftPaste, Redo as RiftRedo,
    SelectAll as RiftSelectAll, Undo as RiftUndo,
};
pub use gpui_kit::component::kbd::Kbd as RiftKbd;
pub use gpui_kit::component::list::{
    List as RiftList, ListDelegate as RiftListDelegate, ListState as RiftListState,
};
pub use gpui_kit::component::scroll::ScrollableElement as RiftScrollable;
pub use gpui_kit::component::scroll::ScrollbarAxis as RiftScrollbarAxis;
pub use gpui_kit::component::slider::{
    Slider as RiftSlider, SliderEvent as RiftSliderEvent, SliderState as RiftSliderState,
    SliderValue as RiftSliderValue,
};
pub use gpui_kit::component::tag::Tag as RiftTag;
pub use gpui_kit::component::{IndexPath as RiftIndexPath, Selectable as RiftSelectable};
pub use gpui_kit_assets::IconName;
pub use hover_card::RiftHoverCard;
pub use input::{
    RiftInput, RiftInputEvent, RiftInputKind, RiftInputLabels, RiftInputPositionChanged,
    RiftInputShell, RiftInputState, RiftSearchInput, RiftTextArea, set_rift_input_label_provider,
};
pub use markdown::RiftMarkdown;
pub use menu::{
    RiftContextMenu, RiftDropdownMenu, RiftMenuAnchor, RiftMenuItem, rift_popup_is_active,
    rift_popup_menu_is_active,
};
pub use native_overlay::{
    enable_native_child_overlays, rift_modal_overlay, rift_passive_overlay, rift_region_overlay,
};
pub use number_input::{
    RiftNumberInput, RiftNumberInputEvent, RiftNumberInputOptions, RiftNumberInputState,
    RiftNumberStep,
};
pub use popover::{RiftPopover, RiftPopoverAlign, RiftPopoverGroup, RiftPopoverPlacement};
pub use root::{RiftRoot, RiftWindowHandle, init_components, rift_root, set_rift_root_transparent};
pub use selectable_text::RiftSelectableText;
pub use selection::{
    RiftCheckbox, RiftRadioGroup, RiftSelect, RiftSelectEvent, RiftSelectOption, RiftSelectState,
    RiftSwitch,
};
pub use settings::{RiftSettingsLayout, RiftSettingsNavGroup, RiftSettingsNavItem};
pub use sizing::RIFT_FORM_CONTROL_HEIGHT_PX;
pub use tabs::{RiftTabItem, RiftTabs, RiftTabsVariant};
pub use theme::{
    APPEARANCE_THEME_IDS, ThemePalette, appearance_theme_label, available_themes,
    palette_from_theme, resolve_theme_palette, theme_palette,
};
pub use theme_bridge::apply_component_theme;
pub use tooltip::RiftTooltip;
pub use widgets::{
    RiftHorizontalScrollbar, RiftScrollArea, RiftUniformListScrollbar, capability_line,
    empty_panel, empty_panel_with_icon, mode_button, section_header, small_button, status_pill,
    svg_icon_button,
};

#[cfg(test)]
mod tests {
    /// RiftTerm localises `gpui-kit`'s own widget strings by setting one
    /// process-wide locale, which only works because both crates read the same
    /// `rust_i18n` global and `gpui-kit` ships the locales RiftTerm offers.
    /// This pins the whole chain without mutating the global, which parallel tests
    /// would race.
    #[test]
    fn gpui_component_shares_the_rust_i18n_locale_and_ships_simplified_chinese() {
        assert_eq!(&*gpui_kit::component::locale(), &*rust_i18n::locale());

        let english = gpui_kit::component::_rust_i18n_try_translate("en", "Calendar.month.January");
        let chinese =
            gpui_kit::component::_rust_i18n_try_translate("zh-CN", "Calendar.month.January");
        assert_eq!(english.as_deref(), Some("January"));
        assert_eq!(chinese.as_deref(), Some("一月"));
    }
}
