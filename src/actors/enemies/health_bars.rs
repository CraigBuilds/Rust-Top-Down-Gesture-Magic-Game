use bevy::prelude::*;

use crate::actors::enemies::assets::EnemyAssets;
use crate::actors::enemies::components::{
    Enemy, EnemyHealth, EnemyHealthBarFill, EnemyHealthBarTrack, HEALTH_BAR_OFFSET_Y,
    HEALTH_BAR_WIDTH, HEALTH_BAR_Z,
};

pub(super) fn spawn_enemy_health_bar(
    commands: &mut Commands,
    enemy_assets: &EnemyAssets,
    owner: Entity,
    position: Vec2,
    health_ratio: f32,
) {
    let mut track = commands.spawn(EnemyHealthBarTrack { owner });
    track.insert(Mesh2d(enemy_assets.health_bar_track_mesh.clone()));
    track.insert(MeshMaterial2d(
        enemy_assets.health_bar_track_material.clone(),
    ));
    track.insert(health_bar_transform(position, 1.0, 0.0));

    let mut fill = commands.spawn(EnemyHealthBarFill { owner });
    fill.insert(Mesh2d(enemy_assets.health_bar_fill_mesh.clone()));
    fill.insert(MeshMaterial2d(
        enemy_assets.health_bar_fill_material.clone(),
    ));
    fill.insert(health_bar_transform(position, health_ratio, 0.1));
}

pub(super) fn sync_enemy_health_bars(
    mut commands: Commands,
    enemies: Query<(&Transform, &EnemyHealth), With<Enemy>>,
    mut tracks: Query<
        (Entity, &EnemyHealthBarTrack, &mut Transform),
        (Without<Enemy>, Without<EnemyHealthBarFill>),
    >,
    mut fills: Query<
        (Entity, &EnemyHealthBarFill, &mut Transform),
        (Without<Enemy>, Without<EnemyHealthBarTrack>),
    >,
) {
    for (entity, track, mut transform) in &mut tracks {
        let Ok((enemy_transform, _)) = enemies.get(track.owner) else {
            commands.entity(entity).despawn();
            continue;
        };

        *transform = health_bar_transform(enemy_transform.translation.truncate(), 1.0, 0.0);
    }

    for (entity, fill, mut transform) in &mut fills {
        let Ok((enemy_transform, enemy_health)) = enemies.get(fill.owner) else {
            commands.entity(entity).despawn();
            continue;
        };

        *transform = health_bar_transform(
            enemy_transform.translation.truncate(),
            enemy_health.ratio(),
            0.1,
        );
    }
}

fn health_bar_transform(position: Vec2, health_ratio: f32, z_offset: f32) -> Transform {
    let ratio = health_ratio.clamp(0.0, 1.0);
    let visual_width = HEALTH_BAR_WIDTH - 4.0;
    let fill_offset = -(visual_width * (1.0 - ratio)) * 0.5;

    Transform {
        translation: Vec3::new(
            position.x + fill_offset,
            position.y + HEALTH_BAR_OFFSET_Y,
            HEALTH_BAR_Z + z_offset,
        ),
        scale: Vec3::new(ratio.max(0.02), 1.0, 1.0),
        ..default()
    }
}
