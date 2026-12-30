//! About screen. Placeholder for now; credits will go here later.

use super::MenuScreen;
use crate::ui::widgets;
use bevy::{prelude::*, ecs::system::SystemParam};
use bevy_immediate::{
    Imm,
    attach::{BevyImmediateAttachPlugin, ImmediateAttach},
    ui::CapsUi,
};

pub(super) fn plugin(app: &mut App) {
    app.add_plugins(BevyImmediateAttachPlugin::<CapsUi, AboutMenu>::new());
}

/// The screen's layout: the shared menu frame with this screen's title,
/// and `AboutMenu` on the column, which `construct` below fills with widgets.
pub(super) fn scene() -> impl Scene {
    super::menu_screen("About", bsn! { AboutMenu })
}

#[derive(Component, Default, Clone)]
struct AboutMenu;

#[derive(SystemParam)]
struct Params<'w> {
    next_screen: ResMut<'w, NextState<MenuScreen>>,
}

impl ImmediateAttach<CapsUi> for AboutMenu {
    type Params = Params<'static>;

    fn construct(ui: &mut Imm<CapsUi>, params: &mut Params) {
        widgets::label(ui, "credits", "Credits coming soon.");

        if widgets::button(ui, "Made with Bevy") {
            open_link("https://bevyengine.org");
        }
        if widgets::button(ui, "Source code") {
            open_link("https://github.com/NiklasEi/bevy_game_template");
        }
        if widgets::button(ui, "Back") {
            params.next_screen.set(MenuScreen::Start);
        }
    }
}

fn open_link(url: &str) {
    if let Err(error) = webbrowser::open(url) {
        warn!("Failed to open link {url}: {error:?}");
    }
}
