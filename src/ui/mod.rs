//! All of the game's UI.
//!
//! How the pieces fit together:
//! - **`bsn!` scenes** (in `menus/`) hold each screen's layout and static content.
//! - **bevy_immediate** builds the interactive parts (buttons, checkboxes, ...) from Rust.
//! - **bevy_flair** styles everything from CSS (`assets/menus/menu.css`).

mod menus;
mod widgets;

use bevy::prelude::*;
use bevy_flair::prelude::*;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            FlairPlugin,
            menus::MenuPlugin,
        ));
    }
}
