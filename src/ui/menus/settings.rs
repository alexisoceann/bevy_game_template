//! Settings screen.

use super::MenuScreen;
use crate::ui::widgets;
use bevy::{
    prelude::*,
    ecs::system::SystemParam,
    window::{MonitorSelection, PrimaryWindow, WindowMode},
};
use bevy_immediate::{
    Imm,
    attach::{BevyImmediateAttachPlugin, ImmediateAttach},
    ui::CapsUi,
};

pub(super) fn plugin(app: &mut App) {
    app.add_plugins(BevyImmediateAttachPlugin::<CapsUi, SettingsMenu>::new())
        .init_resource::<Settings>()
        .add_systems(Update, apply_settings.run_if(resource_changed::<Settings>));
}

/// The player's settings. They outlive the menu, so they live in a resource.
#[derive(Resource, Default)]
pub(crate) struct Settings {
    pub(crate) fullscreen: bool,
}

/// The screen's layout: the shared menu frame with this screen's title,
/// and `SettingsMenu` on the column, which `construct` below fills with widgets.
pub(super) fn scene() -> impl Scene {
    super::menu_screen("Settings", bsn! { SettingsMenu })
}

#[derive(Component, Default, Clone)]
struct SettingsMenu;

#[derive(SystemParam)]
struct Params<'w> {
    settings: ResMut<'w, Settings>,
    next_screen: ResMut<'w, NextState<MenuScreen>>,
}

impl ImmediateAttach<CapsUi> for SettingsMenu {
    type Params = Params<'static>;

    fn construct(ui: &mut Imm<CapsUi>, params: &mut Params) {
        // Work on a copy, and only write back when it actually changed.
        // Writing every frame would make `resource_changed` fire every frame.
        let mut fullscreen = params.settings.fullscreen;
        widgets::checkbox(ui, "Fullscreen", &mut fullscreen);
        if fullscreen != params.settings.fullscreen {
            params.settings.fullscreen = fullscreen;
        }

        if widgets::button(ui, "Back") {
            params.next_screen.set(MenuScreen::Start);
        }
    }
}

/// Applies the settings to the game. Runs only when they change.
fn apply_settings(settings: Res<Settings>, mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    for mut window in &mut windows {
        window.mode = if settings.fullscreen {
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        } else {
            WindowMode::Windowed
        };
    }
}
