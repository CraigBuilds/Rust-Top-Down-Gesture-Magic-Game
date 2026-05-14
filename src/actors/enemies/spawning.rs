use std::collections::HashMap;

use bevy::prelude::*;

use crate::actors::enemies::assets::EnemyAssets;
use crate::actors::enemies::components::{
    ENEMY_Z, Enemy, EnemyBrain, EnemyHealth, EnemyKind, EnemyLeash, EnemyMovement, EnemyNestMarker,
    EnemyProfile, EnemyRangedAttack, enemy_group_for_nest,
};
use crate::actors::enemies::health_bars::spawn_enemy_health_bar;
use crate::actors::player::Player;
use crate::world::generation::{self, GeneratedEnemyNest, WorldGenerator};
use crate::world::mode::WorldMode;

const NEST_LOAD_RADIUS: i32 = 2;
const NEST_UNLOAD_RADIUS: i32 = NEST_LOAD_RADIUS + 1;
const NEST_ENEMY_SPAWN_RADIUS: f32 = 94.0;
const NEST_ENEMY_SPAWN_STAGGER: f32 = 18.0;
const NEST_ENEMY_RESPAWN_STAGGER: f32 = 10.0;
const NEST_ENEMY_LEASH_RADIUS: f32 = 320.0;
const NEST_MARKER_Z: f32 = 13.0;
const NEST_RESPAWN_DELAY_SECS: f32 = 12.0;

#[derive(Resource, Default)]
pub(super) struct LoadedEnemyNests {
    nests: HashMap<IVec2, SpawnedEnemyNest>,
}

struct SpawnedEnemyNest {
    marker: Entity,
    nest: GeneratedEnemyNest,
    enemies: Vec<Entity>,
    respawn_cooldown_secs: f32,
    respawn_wave: usize,
}

pub(super) fn stream_enemy_nests(
    mode: Res<WorldMode>,
    mut commands: Commands,
    player: Query<&Transform, With<Player>>,
    generator: Option<Res<WorldGenerator>>,
    enemy_assets: Option<Res<EnemyAssets>>,
    mut loaded: ResMut<LoadedEnemyNests>,
    live_enemies: Query<(), With<Enemy>>,
    time: Res<Time>,
) {
    if !mode.is_overworld() {
        return;
    }

    let (Ok(player), Some(generator), Some(enemy_assets)) =
        (player.single(), generator, enemy_assets)
    else {
        return;
    };

    let player_tile = generation::world_to_tile(player.translation.truncate());
    let player_chunk = generation::tile_to_chunk(player_tile);
    let center_sector = generation::chunk_to_enemy_nest_sector(player_chunk);

    for sector in sectors_around(center_sector, NEST_LOAD_RADIUS) {
        if loaded.nests.contains_key(&sector) {
            continue;
        }

        if let Some(nest) = generator.enemy_nest_for_sector(sector) {
            let spawned = spawn_enemy_nest(&mut commands, &enemy_assets, nest);
            loaded.nests.insert(sector, spawned);
        }
    }

    refresh_loaded_nest_spawns(
        &mut commands,
        &enemy_assets,
        time.delta_secs(),
        &live_enemies,
        &mut loaded,
    );

    let stale_sectors = loaded
        .nests
        .keys()
        .copied()
        .filter(|sector| sector_distance(*sector, center_sector) > NEST_UNLOAD_RADIUS)
        .collect::<Vec<_>>();

    for sector in stale_sectors {
        if let Some(spawned) = loaded.nests.remove(&sector) {
            despawn_if_alive(&mut commands, spawned.marker);
            for enemy in spawned.enemies {
                despawn_if_alive(&mut commands, enemy);
            }
        }
    }
}

fn spawn_enemy_nest(
    commands: &mut Commands,
    enemy_assets: &EnemyAssets,
    nest: GeneratedEnemyNest,
) -> SpawnedEnemyNest {
    let mut marker = commands.spawn(EnemyNestMarker {
        _sector: nest.sector,
        _kind: nest.kind,
    });
    let marker_entity = marker.id();
    marker.insert(Mesh2d(enemy_assets.nest_mesh.clone()));
    marker.insert(MeshMaterial2d(enemy_assets.nest_material(nest.kind)));
    marker.insert(Transform {
        translation: Vec3::new(nest.position.x, nest.position.y, NEST_MARKER_Z),
        rotation: Quat::from_rotation_z(nest.rotation),
        scale: Vec3::splat(nest.scale),
    });

    let enemies = spawn_enemies_for_nest(commands, enemy_assets, nest, 0);

    SpawnedEnemyNest {
        marker: marker_entity,
        nest,
        enemies,
        respawn_cooldown_secs: NEST_RESPAWN_DELAY_SECS,
        respawn_wave: 1,
    }
}

fn refresh_loaded_nest_spawns(
    commands: &mut Commands,
    enemy_assets: &EnemyAssets,
    delta_secs: f32,
    live_enemies: &Query<(), With<Enemy>>,
    loaded: &mut LoadedEnemyNests,
) {
    for spawned in loaded.nests.values_mut() {
        spawned
            .enemies
            .retain(|enemy| live_enemies.get(*enemy).is_ok());

        if !spawned.enemies.is_empty() {
            spawned.respawn_cooldown_secs = NEST_RESPAWN_DELAY_SECS;
            continue;
        }

        spawned.respawn_cooldown_secs -= delta_secs;
        if spawned.respawn_cooldown_secs > 0.0 {
            continue;
        }

        spawned.enemies =
            spawn_enemies_for_nest(commands, enemy_assets, spawned.nest, spawned.respawn_wave);
        spawned.respawn_wave += 1;
        spawned.respawn_cooldown_secs = NEST_RESPAWN_DELAY_SECS;
    }
}

fn spawn_enemies_for_nest(
    commands: &mut Commands,
    enemy_assets: &EnemyAssets,
    nest: GeneratedEnemyNest,
    wave: usize,
) -> Vec<Entity> {
    let group = enemy_group_for_nest(nest.kind);
    group
        .iter()
        .enumerate()
        .map(|(index, kind)| {
            let position = nest_enemy_position(nest, group.len(), index, wave);
            spawn_enemy(
                commands,
                enemy_assets,
                *kind,
                index + wave * group.len(),
                position,
                Some(EnemyLeash::new(nest.position, NEST_ENEMY_LEASH_RADIUS)),
            )
        })
        .collect()
}

fn nest_enemy_position(
    nest: GeneratedEnemyNest,
    group_len: usize,
    index: usize,
    wave: usize,
) -> Vec2 {
    let wave_offset = wave as f32 * 0.43;
    let angle =
        index as f32 / group_len as f32 * std::f32::consts::TAU + nest.rotation + wave_offset;
    let radius = NEST_ENEMY_SPAWN_RADIUS
        + index as f32 * NEST_ENEMY_SPAWN_STAGGER
        + (wave % 3) as f32 * NEST_ENEMY_RESPAWN_STAGGER;
    nest.position + Vec2::from_angle(angle) * radius
}

fn spawn_enemy(
    commands: &mut Commands,
    enemy_assets: &EnemyAssets,
    kind: EnemyKind,
    index: usize,
    position: Vec2,
    leash: Option<EnemyLeash>,
) -> Entity {
    let mut enemy = commands.spawn(Enemy);
    let enemy_entity = enemy.id();
    enemy.insert(Mesh2d(enemy_assets.body_mesh(kind)));
    enemy.insert(MeshMaterial2d(enemy_assets.body_material(kind)));
    enemy.insert(Transform::from_xyz(position.x, position.y, ENEMY_Z));
    enemy.insert(EnemyProfile::new(kind));
    enemy.insert(EnemyHealth::new(kind.max_health()));
    enemy.insert(EnemyMovement {
        speed: kind.movement_speed(),
    });
    enemy.insert(EnemyBrain::new(kind, index));
    if let Some(leash) = leash {
        enemy.insert(leash);
    }
    if kind.has_ranged_attack() {
        enemy.insert(EnemyRangedAttack::mire_wisp(index));
    }
    enemy.with_children(|enemy| {
        let mut eye = enemy.spawn(crate::actors::enemies::components::EnemyEye);
        eye.insert(Mesh2d(enemy_assets.eye_mesh.clone()));
        eye.insert(MeshMaterial2d(enemy_assets.eye_material.clone()));
        eye.insert(Transform::from_xyz(5.0, 6.0, 0.2));
    });

    spawn_enemy_health_bar(commands, enemy_assets, enemy_entity, position, 1.0);
    enemy_entity
}

fn sectors_around(center: IVec2, radius: i32) -> impl Iterator<Item = IVec2> {
    (-radius..=radius).flat_map(move |y| (-radius..=radius).map(move |x| center + IVec2::new(x, y)))
}

fn sector_distance(a: IVec2, b: IVec2) -> i32 {
    (a.x - b.x).abs().max((a.y - b.y).abs())
}

fn despawn_if_alive(commands: &mut Commands, entity: Entity) {
    if let Ok(mut entity_commands) = commands.get_entity(entity) {
        entity_commands.despawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::generation::EnemyNestKind;

    #[test]
    fn nest_enemy_positions_stay_near_camp_center() {
        let nest = GeneratedEnemyNest {
            sector: IVec2::new(4, -2),
            kind: EnemyNestKind::Forest,
            position: Vec2::new(1280.0, -640.0),
            rotation: 0.37,
            scale: 1.0,
        };
        let group_len = enemy_group_for_nest(nest.kind).len();

        for wave in 0..12 {
            for index in 0..group_len {
                let position = nest_enemy_position(nest, group_len, index, wave);
                assert!(position.distance(nest.position) < NEST_ENEMY_LEASH_RADIUS * 0.55);
            }
        }
    }
}
