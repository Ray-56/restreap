use bevy::prelude::*;

pub mod hud;
pub mod menus;

use hud::{despawn_hud, spawn_hud, update_kill_text};
use menus::{menu_input_system, playing_input_system};

use crate::app_state::AppState;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                // debug_keyboard_system,
                menu_input_system,
                playing_input_system,
            ),
        )
        .add_systems(OnEnter(AppState::Playing), spawn_hud)
        .add_systems(Update, update_kill_text.run_if(in_state(AppState::Playing)))
        .add_systems(OnExit(AppState::Playing), despawn_hud);
    }
}
