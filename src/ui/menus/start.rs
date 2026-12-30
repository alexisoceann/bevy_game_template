//! The first screen: Play, Settings, About, Quit.

use super::MenuScreen;
use crate::GameResult;
use crate::ui::widgets;
use bevy::{prelude::*, ecs::system::SystemParam};
use bevy_immediate::{
    Imm,
    attach::{BevyImmediateAttachPlugin, ImmediateAttach},
    ui::CapsUi,
};

pub(super) fn plugin(app: &mut App) {
    app.add_plugins(BevyImmediateAttachPlugin::<CapsUi, StartMenu>::new());
}

/// The screen's layout: the shared menu frame with this screen's title,
/// and `StartMenu` on the column, which `construct` below fills with widgets.
pub(super) fn scene() -> impl Scene {
    super::menu_screen("Bevy Game", bsn! { StartMenu })
}

#[derive(Component, Default, Clone)]
struct StartMenu;

/// What this screen reads or changes.
#[derive(SystemParam)]
struct Params<'w> {
    next_screen: ResMut<'w, NextState<MenuScreen>>,
    exit: MessageWriter<'w, AppExit>,
    last_result: Option<Res<'w, GameResult>>,
}

impl ImmediateAttach<CapsUi> for StartMenu {
    type Params = Params<'static>;

    fn construct(ui: &mut Imm<CapsUi>, params: &mut Params) {
        // Only shown after a round has been played.
        if let Some(result) = &params.last_result {
            let text = match **result {
                GameResult::Won => "You won!",
                GameResult::Lost => "You lost!",
            };
            widgets::label(ui, "result", text);
        }

        if widgets::button(ui, "Play") {
            params.next_screen.set(MenuScreen::PlaySetup);
        }
        if widgets::button(ui, "Settings") {
            params.next_screen.set(MenuScreen::Settings);
        }
        if widgets::button(ui, "About") {
            params.next_screen.set(MenuScreen::About);
        }
        if widgets::button(ui, "Quit") {
            params.exit.write(AppExit::Success);
        }
    }
}
