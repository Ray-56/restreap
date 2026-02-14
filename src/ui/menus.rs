use bevy::prelude::*;
use bevy::input::keyboard::KeyboardInput;

use crate::app_state::AppState;

fn just_pressed_any(keys: &ButtonInput<KeyCode>, candidates: &[KeyCode]) -> bool {
    candidates.iter().any(|k| keys.just_pressed(*k))
}

pub fn debug_keyboard_system(mut evr: MessageReader<KeyboardInput>) {
    for ev in evr.read() {
        // 目的：看看你按 Enter 时实际发出来的 KeyCode 是啥
        info!("KeyboardInput: {:?}", ev);
    }
}

pub fn menu_input_system(
    keys: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<AppState>>,
    state: Res<State<AppState>>,
) {
    if *state.get() != AppState::Menu {
        return;
    }

    // mac 上 Enter 可能是 Enter / NumpadEnter；先加 Space 作为兜底
    if just_pressed_any(&keys, &[KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space]) {
        info!("Menu -> Playing trigger!");
        next_state.set(AppState::Playing);
    }
}

pub fn playing_input_system(
    keys: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<AppState>>,
    state: Res<State<AppState>>,
) {
    if *state.get() != AppState::Playing {
        return;
    }

    if just_pressed_any(&keys, &[KeyCode::Escape]) {
        info!("Playing -> Menu trigger!");
        next_state.set(AppState::Menu);
    }
}
