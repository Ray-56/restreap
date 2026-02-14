use bevy::prelude::*;

use super::{Sprite2dBundle, enemies::Enemy, player::Player};

#[derive(Component)]
pub struct Projectile;

#[derive(Component)]
pub struct ProjectileVelocity(pub Vec2);

#[derive(Component)]
pub struct Lifetime(pub f32);

#[derive(Resource, Default)]
pub struct KillCount(pub u32);

#[derive(Resource)]
pub struct ShootTimer(pub Timer);

pub fn init_shoot_timer(mut commands: Commands) {
    commands.insert_resource(ShootTimer(Timer::from_seconds(0.4, TimerMode::Repeating)));
}

pub fn init_kill_count(mut commands: Commands) {
    commands.insert_resource(KillCount::default());
}

pub fn auto_shoot_system(
    time: Res<Time>,
    mut timer: ResMut<ShootTimer>,
    player_q: Query<&Transform, With<Player>>,
    enemy_q: Query<&Transform, With<Enemy>>,
    mut commands: Commands,
) {
    timer.0.tick(time.delta());
    if !timer.0.just_finished() {
        return;
    }

    let Ok(player_tf) = player_q.single() else {
        return;
    };
    let player_pos = player_tf.translation.truncate();

    // 找最近敌人
    let mut nearest: Option<Vec2> = None;
    let mut min_dist = f32::MAX;

    for enemy_tf in &enemy_q {
        let pos = enemy_tf.translation.truncate();
        let dist = player_pos.distance_squared(pos);
        if dist < min_dist {
            min_dist = dist;
            nearest = Some(pos);
        }
    }

    let Some(target_pos) = nearest else {
        return;
    };

    let dir = (target_pos - player_pos).normalize();

    commands.spawn((
        Projectile,
        ProjectileVelocity(dir * 500.0),
        Lifetime(2.0),
        Sprite2dBundle {
            sprite: Sprite {
                custom_size: Some(Vec2::new(10.0, 10.0)),
                color: Color::srgb(1.0, 1.0, 0.2),
                ..default()
            },
            transform: Transform::from_xyz(player_pos.x, player_pos.y, 0.0),
            ..default()
        },
    ));
}

pub fn projectile_move_system(
    time: Res<Time>,
    mut q: Query<(&ProjectileVelocity, &mut Transform), With<Projectile>>,
) {
    for (vel, mut tf) in &mut q {
        let delta = vel.0 * time.delta_secs();
        tf.translation += delta.extend(0.0);
    }
}

pub fn projectile_hit_system(
    mut commands: Commands,
    projectile_q: Query<(Entity, &Transform), With<Projectile>>,
    enemy_q: Query<(Entity, &Transform), With<Enemy>>,
    mut kills: ResMut<KillCount>,
) {
    for (p_entity, p_tf) in &projectile_q {
        let p_pos = p_tf.translation.truncate();

        for (e_entity, e_tf) in &enemy_q {
            let e_pos = e_tf.translation.truncate();

            if p_pos.distance(e_pos) < 20.0 {
                commands.entity(p_entity).despawn();
                commands.entity(e_entity).despawn();
                kills.0 += 1;
                break;
            }
        }
    }
}

pub fn lifetime_despawn_system(
    time: Res<Time>,
    mut commands: Commands,
    mut q: Query<(Entity, &mut Lifetime)>,
) {
    for (e, mut lt) in &mut q {
        lt.0 -= time.delta_secs();
        if lt.0 <= 0.0 {
            commands.entity(e).despawn();
        }
    }
}

pub fn despawn_projectiles(mut commands: Commands, q: Query<Entity, With<Projectile>>) {
    for e in &q {
        commands.entity(e).despawn();
    }
}
