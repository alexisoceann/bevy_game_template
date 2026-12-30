//! Shown after clicking Play: pick gameplay options, then start the round.

use super::MenuScreen;
use crate::ui::widgets;
use crate::{Difficulty, GameOptions, GameState};
use bevy::{prelude::*, ecs::system::SystemParam};
use bevy_immediate::{
    Imm,
    attach::{BevyImmediateAttachPlugin, ImmediateAttach},
    ui::CapsUi,
};

pub(super) fn plugin(app: &mut App) {
    app.add_plugins(BevyImmediateAttachPlugin::<CapsUi, PlaySetupMenu>::new());
}

/// The screen's layout: the shared menu frame with this screen's title,
/// and `PlaySetupMenu` on the column, which `construct` below fills with widgets.
pub(super) fn scene() -> impl Scene {
    super::menu_screen("New Game", bsn! { PlaySetupMenu })
}

#[derive(Component, Default, Clone)]
struct PlaySetupMenu;

#[derive(SystemParam)]
struct Params<'w> {
    options: ResMut<'w, GameOptions>,
    next_screen: ResMut<'w, NextState<MenuScreen>>,
    next_game_state: ResMut<'w, NextState<GameState>>,
}

impl ImmediateAttach<CapsUi> for PlaySetupMenu {
    type Params = Params<'static>;

    fn construct(ui: &mut Imm<CapsUi>, params: &mut Params) {
        widgets::label(ui, "difficulty-label", "Difficulty");
        widgets::row(ui, "difficulty", |ui| {
            for difficulty in Difficulty::ALL {
                let selected = params.options.difficulty == difficulty;
                if widgets::choice(ui, difficulty.label(), selected) {
                    params.options.difficulty = difficulty;
                }
            }
        });

        if widgets::button(ui, "Start") {
            params.next_game_state.set(GameState::Playing);
        }
        if widgets::button(ui, "Back") {
            params.next_screen.set(MenuScreen::Start);
        }
    }
}
