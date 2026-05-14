use bevy::prelude::*;

use crate::actors::enemies::assets::EnemyAssets;
use crate::actors::enemies::components::{
    ENEMY_PROJECTILE_Z, Enemy, EnemyProjectile, EnemyRangedAttack,
};
use crate::actors::player::Player;
use crate::combat::status_effects::PlayerStatusEffects;
use crate::effects::particles::ParticleBurst;
use crate::hud::HudState;

const PLAYER_HIT_RADIUS: f32 = 24.0;
const ENEMY_PROJECTILE_HIT_RADIUS: f32 = 9.0;
const ENEMY_PROJECTILE_LIFETIME_SECS: f32 = 2.0;

pub(super) fn fire_enemy_projectiles(
    time: Res<Time>,
    player: Query<&Transform, (With<Player>, Without<Enemy>)>,
    mut enemies: Query<(&Transform, &mut EnemyRangedAttack), With<Enemy>>,
    enemy_assets: Option<Res<EnemyAssets>>,
    mut commands: Commands,
) {
    let (Ok(player), Some(enemy_assets)) = (player.single(), enemy_assets) else {
        return;
    };

    let player_position = player.translation.truncate();
    for (enemy_transform, mut ranged) in &mut enemies {
        ranged.cooldown_remaining = (ranged.cooldown_remaining - time.delta_secs()).max(0.0);
        if ranged.cooldown_remaining > 0.0 {
            continue;
        }

        let enemy_position = enemy_transform.translation.truncate();
        let to_player = player_position - enemy_position;
        if to_player.length_squared() <= f32::EPSILON || to_player.length() > ranged.range {
            continue;
        }

        spawn_enemy_projectile(
            &mut commands,
            &enemy_assets,
            enemy_position,
            to_player,
            ranged.projectile_speed,
            ranged.damage,
        );
        ranged.cooldown_remaining = ranged.cooldown_secs;
    }
}

pub(super) fn move_enemy_projectiles(
    time: Res<Time>,
    mut commands: Commands,
    mut projectiles: Query<(Entity, &mut EnemyProjectile, &mut Transform)>,
) {
    for (entity, mut projectile, mut transform) in &mut projectiles {
        projectile.age_secs += time.delta_secs();
        if projectile.age_secs >= projectile.lifetime_secs {
            commands.entity(entity).despawn();
            continue;
        }

        transform.translation.x += projectile.velocity.x * time.delta_secs();
        transform.translation.y += projectile.velocity.y * time.delta_secs();
    }
}

pub(super) fn damage_player_with_enemy_projectiles(
    mut commands: Commands,
    mut hud: ResMut<HudState>,
    status: Res<PlayerStatusEffects>,
    mut particle_bursts: MessageWriter<ParticleBurst>,
    player: Query<&Transform, With<Player>>,
    projectiles: Query<(Entity, &EnemyProjectile, &Transform)>,
) {
    let Ok(player) = player.single() else {
        return;
    };

    let player_position = player.translation.truncate();
    for (entity, projectile, transform) in &projectiles {
        let projectile_position = transform.translation.truncate();
        if projectile_position.distance(player_position) > PLAYER_HIT_RADIUS + projectile.hit_radius
        {
            continue;
        }

        let damage = (projectile.damage * status.incoming_damage_multiplier()).ceil() as u32;
        hud.health.current = hud.health.current.saturating_sub(damage);
        particle_bursts.write(ParticleBurst::small(
            projectile_position,
            crate::art::palette::ENEMY_PROJECTILE,
        ));
        commands.entity(entity).despawn();
    }
}

fn spawn_enemy_projectile(
    commands: &mut Commands,
    enemy_assets: &EnemyAssets,
    origin: Vec2,
    direction: Vec2,
    speed: f32,
    damage: f32,
) {
    let mut projectile = commands.spawn(EnemyProjectile {
        velocity: direction.normalize() * speed,
        damage,
        hit_radius: ENEMY_PROJECTILE_HIT_RADIUS,
        lifetime_secs: ENEMY_PROJECTILE_LIFETIME_SECS,
        age_secs: 0.0,
    });
    projectile.insert(Mesh2d(enemy_assets.projectile_mesh.clone()));
    projectile.insert(MeshMaterial2d(enemy_assets.projectile_material.clone()));
    projectile.insert(Transform::from_xyz(origin.x, origin.y, ENEMY_PROJECTILE_Z));
}
