use crate::sim::projectiles::KillCount;
use bevy::prelude::*;

#[derive(Component)]
pub struct HudRoot;

#[derive(Component)]
pub struct KillText;

pub fn spawn_hud(mut commands: Commands) {
    commands
        .spawn((
            HudRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(12.0),
                right: Val::Px(12.0),
                ..default()
            },
        ))
        .with_children(|parent| {
            parent.spawn((
                KillText,
                Text::new("Kills: 0"),
                TextFont {
                    font_size: 24.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 1.0, 1.0)),
            ));
        });
}

pub fn despawn_hud(mut commands: Commands, q: Query<Entity, With<HudRoot>>) {
    for e in &q {
        commands.entity(e).despawn();
    }
}

pub fn update_kill_text(kills: Res<KillCount>, mut q: Query<&mut Text, With<KillText>>) {
    if !kills.is_changed() {
        return;
    }
    let Ok(mut text) = q.single_mut() else {
        return;
    };
    // text.sections[0].value = format!("Kills: {}", kills.0);
    *text = Text::new(format!("Kills: {}", kills.0));
}
