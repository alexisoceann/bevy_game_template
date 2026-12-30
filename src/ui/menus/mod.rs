//! The menu screens.
//!
//! Every screen uses the same frame (`menu_screen` below): a full-screen root,
//! a panel on the left, a title, and a column. Each screen's file has:
//! - a `scene()` that fills in the title and puts the screen's component on the column, and
//! - that component's `construct`, which builds the widgets inside the column.
//!
//! To add a screen: add a `MenuScreen` variant, add a file here like `about.rs`,
//! and add its `scene()` to `spawn_screen`.

mod about;
mod play_setup;
mod settings;
mod start;

use crate::GameState;
use bevy::input::common_conditions::input_just_pressed;
use bevy::prelude::*;
use bevy_flair::prelude::Styled;

/// Which menu screen is showing. Only exists while `GameState::Menu` is active,
/// and starts at `Start` every time the menu opens.
#[derive(SubStates, Default, Clone, Copy, Eq, PartialEq, Debug, Hash)]
#[source(GameState = GameState::Menu)]
pub(crate) enum MenuScreen {
    #[default]
    Start,
    Settings,
    About,
    /// Shown after clicking Play: pick options, then start the round.
    PlaySetup,
}

impl MenuScreen {
    const ALL: [MenuScreen; 4] = [
        MenuScreen::Start,
        MenuScreen::Settings,
        MenuScreen::About,
        MenuScreen::PlaySetup,
    ];
}

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_sub_state::<MenuScreen>()
            .add_plugins((start::plugin, settings::plugin, about::plugin, play_setup::plugin))
            .add_systems(OnEnter(GameState::Menu), spawn_menu_camera)
            .add_systems(
                Update,
                back_to_start
                    .run_if(input_just_pressed(KeyCode::Escape))
                    .run_if(in_state(GameState::Menu))
                    .run_if(not(in_state(MenuScreen::Start))),
            );

        // Every screen is spawned the same way when it's entered.
        for screen in MenuScreen::ALL {
            app.add_systems(OnEnter(screen), spawn_screen);
        }
    }
}

/// One camera for all menu screens, removed when the menu closes.
fn spawn_menu_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        DespawnOnExit(GameState::Menu),
    ));
}

/// Spawns the scene for whichever screen was just entered.
/// It's removed again when the screen is left.
fn spawn_screen(screen: Res<State<MenuScreen>>, mut commands: Commands) {
    let screen = *screen.get();
    let mut root = match screen {
        MenuScreen::Start => commands.spawn_scene(start::scene()),
        MenuScreen::Settings => commands.spawn_scene(settings::scene()),
        MenuScreen::About => commands.spawn_scene(about::scene()),
        MenuScreen::PlaySetup => commands.spawn_scene(play_setup::scene()),
    };
    root.insert(DespawnOnExit(screen));
}

/// The frame shared by every menu screen. `content` is added to `#Column`,
/// usually just the screen's component (see each screen's `scene()`).
/// `#Name`s become `Name`s, so `menu.css` can style them as `#Title`, `#Column`, ...
fn menu_screen(title: &'static str, content: impl Scene) -> impl Scene {
    bsn! {
        #UiRoot
        Styled::StyleSheet("menus/menu.css")
        Node {
            width: percent(100),
            height: percent(100),
        }
        Children [
            #Panel
            Node {
                position_type: PositionType::Absolute,
                left: vmin(8),
                top: px(0),
                bottom: px(0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Start,
            }
            Children [
                #Title
                Text(title)
                --
                #Column
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Start,
                    row_gap: rem(0.4),
                }
                @content
            ]
        ]
    }
}

/// Escape goes back to the start screen from any other screen.
fn back_to_start(mut next_screen: ResMut<NextState<MenuScreen>>) {
    next_screen.set(MenuScreen::Start);
}
