use bevy::prelude::*;

use super::Sprite2dBundle;

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct MoveSpeed(pub f32);

pub fn spawn_player(mut commands: Commands) {
    commands.spawn((
        Player,
        MoveSpeed(380.0),
        Sprite2dBundle {
            sprite: Sprite {
                custom_size: Some(Vec2::new(40.0, 40.0)),
                color: Color::srgb(0.95, 0.95, 0.95),
                ..default()
            },
            transform: Transform::from_xyz(0.0, 0.0, 0.0),
            ..default()
        },
    ));
}

pub fn despawn_player(mut commands: Commands, q: Query<Entity, With<Player>>) {
    for e in &q {
        commands.entity(e).despawn();
    }
}

pub fn player_move_system(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut q: Query<(&MoveSpeed, &mut Transform), With<Player>>,
) {
    let Ok((speed, mut t)) = q.single_mut() else {
        return;
    };

    let mut dir = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) {
        dir.y += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) {
        dir.y -= 1.0;
    }
    if keys.pressed(KeyCode::KeyA) {
        dir.x -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) {
        dir.x += 1.0;
    }

    if dir != Vec2::ZERO {
        let d = dir.normalize() * speed.0 * time.delta_secs();
        t.translation.x += d.x;
        t.translation.y += d.y;
    }
}
