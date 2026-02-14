use bevy::prelude::*;

mod app_state;
mod domain;
mod sim;
mod ui;

use app_state::AppState;
use domain::DomainPlugin;
use sim::SimPlugin;
use ui::UiPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "RustReap".into(),
                resolution: (1280, 720).into(),
                ..default()
            }),
            ..default()
        }))
        .init_state::<AppState>()
        .add_plugins((DomainPlugin, SimPlugin, UiPlugin))
        .add_systems(Startup, setup)
        .add_systems(OnEnter(AppState::Menu), set_menu_bg)
        .add_systems(OnEnter(AppState::Playing), set_playing_bg)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn set_menu_bg(mut clear: ResMut<ClearColor>) {
    // Menu: 深灰
    clear.0 = Color::srgb(0.8, 0.2, 0.2);
    info!("State -> Menu");
}

fn set_playing_bg(mut clear: ResMut<ClearColor>) {
    // Playing: 深蓝
    clear.0 = Color::srgb(0.2, 0.8, 0.2);
    info!("State -> Playing");
}
