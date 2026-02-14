use crate::{app_state::AppState, sim::enemies::init_enemy_resources};
use bevy::prelude::*;

pub mod enemies;
pub mod player;
pub mod projectiles;

use enemies::{despawn_enemies, enemy_seek_system, spawn_enemy_system};
use player::{despawn_player, player_move_system, spawn_player};
use projectiles::{
    auto_shoot_system, despawn_projectiles, init_kill_count, init_shoot_timer,
    lifetime_despawn_system, projectile_hit_system, projectile_move_system,
};

pub struct SimPlugin;

#[derive(Bundle)]
pub struct Sprite2dBundle {
    pub sprite: Sprite,
    pub transform: Transform,
    pub global_transform: GlobalTransform,
    pub visibility: Visibility,
    pub inherited_visibility: InheritedVisibility,
    pub view_visibility: ViewVisibility,
}

impl Default for Sprite2dBundle {
    fn default() -> Self {
        Self {
            sprite: Sprite::default(),
            transform: Transform::default(),
            global_transform: GlobalTransform::default(),
            visibility: Visibility::default(),
            inherited_visibility: InheritedVisibility::default(),
            view_visibility: ViewVisibility::default(),
        }
    }
}

impl Plugin for SimPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(AppState::Playing),
            (
                init_enemy_resources,
                init_shoot_timer,
                init_kill_count,
                spawn_player,
            ),
        )
        .add_systems(
            Update,
            (
                player_move_system,
                spawn_enemy_system,
                enemy_seek_system,
                auto_shoot_system,
                projectile_move_system,
                projectile_hit_system,
                lifetime_despawn_system,
            )
                .run_if(in_state(AppState::Playing)),
        )
        .add_systems(
            OnExit(AppState::Playing),
            (despawn_enemies, despawn_player, despawn_projectiles),
        );
    }
}
