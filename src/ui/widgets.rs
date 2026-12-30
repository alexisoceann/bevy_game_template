//! Small reusable widgets for bevy_immediate.
//!
//! Each widget is a plain function you call inside a screen's `construct`.
//! They only set up structure and behaviour. How they look is decided in CSS:
//! - `button`   -> `button { ... }`, plus `:hover` and `:active`
//! - `choice`   -> `button.choice { ... }`, plus `:checked` for the selected one
//! - `checkbox` -> `checkbox { ... }`, plus `:checked`, and `.tick` for its box
//! - `label`    -> `text { ... }`

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Button, Checkbox};
use bevy_flair::prelude::ClassList;
use bevy_immediate::Imm;
use bevy_immediate::ui::{
    CapsUi, checked::ImmUiChecked, clicked::ImmUiClicked, text::ImmUiText,
};

/// A clickable button with a text label. Returns `true` on the frame it's clicked.
pub fn button(ui: &mut Imm<CapsUi>, label: &str) -> bool {
    ui.ch_id(label)
        .on_spawn_insert(|| (Node::default(), Button, Hovered::default()))
        .add(|ui| {
            ui.ch().on_spawn_text(label);
        })
        .clicked()
}

/// One option in a group where exactly one is picked (like difficulty).
/// `selected` controls whether it shows as picked. Returns `true` when clicked.
pub fn choice(ui: &mut Imm<CapsUi>, label: &str, selected: bool) -> bool {
    ui.ch_id(label)
        .on_spawn_insert(|| {
            (
                Node::default(),
                Button,
                Hovered::default(),
                ClassList::new("choice"),
            )
        })
        .checked_set(selected)
        .add(|ui| {
            ui.ch().on_spawn_text(label);
        })
        .clicked()
}

/// A checkbox with a label. Clicking it flips `value`.
pub fn checkbox(ui: &mut Imm<CapsUi>, label: &str, value: &mut bool) {
    ui.ch_id(label)
        .on_spawn_insert(|| (Node::default(), Checkbox, Hovered::default()))
        .checked(value)
        .add(|ui| {
            // The little box. CSS fills it in when the checkbox is `:checked`.
            ui.ch()
                .on_spawn_insert(|| (Node::default(), ClassList::new("tick")));
            ui.ch().on_spawn_text(label);
        });
}

/// Plain text that can change from frame to frame.
pub fn label(ui: &mut Imm<CapsUi>, id: &str, text: &str) {
    ui.ch_id(id).text(text);
}

/// A horizontal row. Whatever `contents` builds is laid out side by side.
pub fn row(ui: &mut Imm<CapsUi>, id: &str, contents: impl FnOnce(&mut Imm<CapsUi>)) {
    ui.ch_id(id)
        .on_spawn_insert(|| (Node::default(), ClassList::new("row")))
        .add(contents);
}
