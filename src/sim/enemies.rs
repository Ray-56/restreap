use bevy::prelude::*;
use rand::Rng;

use super::Sprite2dBundle;
use super::player::Player;

#[derive(Component)]
pub struct Enemy;

#[derive(Component)]
pub struct EnemySpeed(pub f32);

#[derive(Resource)]
pub struct EnemySpawnTimer(pub Timer);

#[derive(Resource)]
pub struct SeekDebugTimer(pub Timer);

pub fn init_enemy_resources(mut commands: Commands) {
    // 每 0.8s 刷 1 个敌人（后面再做“波次/曲线”）
    commands.insert_resource(EnemySpawnTimer(Timer::from_seconds(
        0.8,
        TimerMode::Repeating,
    )));
    commands.insert_resource(SeekDebugTimer(Timer::from_seconds(
        1.0,
        TimerMode::Repeating,
    )));
}

pub fn spawn_enemy_system(
    time: Res<Time>,
    mut timer: ResMut<EnemySpawnTimer>,
    player_q: Query<&Transform, With<Player>>,
    mut commands: Commands,
) {
    let Ok(player_tf) = player_q.single() else {
        return;
    };

    timer.0.tick(time.delta());
    if !timer.0.just_finished() {
        return;
    }

    // 在玩家周围一定距离刷怪（避免直接贴脸）
    let mut rng = rand::rng();
    let angle = rng.random_range(0.0..std::f32::consts::TAU);
    let radius = rng.random_range(380.0..520.0);

    let spawn_pos = player_tf.translation.truncate() + Vec2::new(angle.cos(), angle.sin()) * radius;

    commands.spawn((
        Enemy,
        EnemySpeed(220.0),
        Sprite2dBundle {
            sprite: Sprite {
                custom_size: Some(Vec2::new(30.0, 30.0)),
                color: Color::srgb(0.95, 0.25, 0.25),
                ..default()
            },
            transform: Transform::from_xyz(spawn_pos.x, spawn_pos.y, 0.0),
            ..default()
        },
    ));
}

pub fn enemy_seek_system(
    time: Res<Time>,
    mut debug_timer: ResMut<SeekDebugTimer>,
    mut set: ParamSet<(
        Query<&Transform, With<Player>>,
        Query<(&EnemySpeed, &mut Transform), With<Enemy>>,
    )>,
) {
    debug_timer.0.tick(time.delta());
    let should_log = debug_timer.0.just_finished();

    let player_q = set.p0();
    let Ok(player_tf) = player_q.single() else {
        if should_log {
            info!("[seek] player NOT found");
        }
        return;
    };
    let player_pos = player_tf.translation.truncate();

    let mut n = 0usize;
    for (speed, mut tf) in &mut set.p1() {
        n += 1;
        let pos = tf.translation.truncate();
        let to_player = player_pos - pos;

        if to_player.length_squared() > 0.01 {
            let dir = to_player.normalize();
            let step = dir * speed.0 * time.delta_secs();
            tf.translation += step.extend(0.0);
        }
    }

    if should_log {
        info!(
            "[seek] enemies={n}, player=({:.1},{:.1})",
            player_pos.x, player_pos.y
        );
        info!("[seek] enemies: {}", n);
    }
}

pub fn despawn_enemies(mut commands: Commands, q: Query<Entity, With<Enemy>>) {
    for e in &q {
        commands.entity(e).despawn();
    }
}
