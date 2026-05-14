use std::collections::{HashMap, HashSet};

use avian2d::prelude::*;
use bevy::prelude::*;
use bevy::sprite::{Anchor, Text2dShadow};

use crate::actors::bosses::{BossAssets, spawn_dungeon_boss};
use crate::actors::enemies::{
    Enemy, EnemyBrain, EnemyHealth, EnemyKind, EnemyMovement, EnemyProfile,
};
use crate::actors::player::Player;
use crate::items::{CollectibleKind, ItemAssets, spawn_collectible};
use crate::world::generation::{self, CHUNK_TILES, TILE_SIZE, WorldGenerator, WorldSeed};
use crate::world::mode::WorldMode;

const ENTRANCE_LOAD_RADIUS: i32 = 2;
const ENTRANCE_UNLOAD_RADIUS: i32 = ENTRANCE_LOAD_RADIUS + 1;
const ENTRANCE_SECTOR_CHUNKS: i32 = 3;
const ENTRANCE_RADIUS: f32 = 42.0;
const ENTRANCE_ACTIVATE_RADIUS: f32 = 70.0;
const ENTRANCE_RETURN_OFFSET: f32 = ENTRANCE_ACTIVATE_RADIUS + 48.0;
const DUNGEON_CELL_SIZE: f32 = 146.0;
const DUNGEON_EXIT_RADIUS: f32 = 62.0;
const DUNGEON_EXIT_REARM_RADIUS: f32 = DUNGEON_EXIT_RADIUS + 24.0;
const DUNGEON_FLOOR_Z: f32 = 2.0;
const DUNGEON_WALL_Z: f32 = 18.0;
const DUNGEON_PROP_Z: f32 = 28.0;
const DUNGEON_LABEL_Z: f32 = 920.0;
const DUNGEON_ORIGIN_BASE: Vec2 = Vec2::new(80_000.0, -80_000.0);

pub struct DungeonPlugin;

impl Plugin for DungeonPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LoadedDungeonEntrances>()
            .init_resource::<ActiveDungeon>()
            .add_systems(Startup, setup_dungeon_assets)
            .add_systems(
                Update,
                (
                    stream_dungeon_entrances,
                    enter_dungeon_from_overworld.after(stream_dungeon_entrances),
                    exit_dungeon.after(enter_dungeon_from_overworld),
                    update_dungeon_labels,
                    pulse_portals,
                ),
            );
    }
}

#[derive(Resource)]
struct DungeonAssets {
    entrance_mesh: Handle<Mesh>,
    floor_mesh: Handle<Mesh>,
    wall_mesh: Handle<Mesh>,
    portal_mesh: Handle<Mesh>,
    challenge_mesh: Handle<Mesh>,
    entrance_material: Handle<ColorMaterial>,
    floor_material: Handle<ColorMaterial>,
    wall_material: Handle<ColorMaterial>,
    portal_material: Handle<ColorMaterial>,
    end_portal_material: Handle<ColorMaterial>,
    challenge_material: Handle<ColorMaterial>,
    minion_material: Handle<ColorMaterial>,
}

#[derive(Resource, Default)]
struct LoadedDungeonEntrances {
    entrances: HashMap<IVec2, SpawnedDungeonEntrance>,
}

#[derive(Default, Resource)]
pub(crate) struct ActiveDungeon {
    entities: Vec<Entity>,
    layout: Option<DungeonLayout>,
    exit_armed: bool,
}

struct SpawnedDungeonEntrance {
    entity: Entity,
    label: Entity,
}

#[derive(Component)]
struct DungeonEntrance {
    id: IVec2,
}

#[derive(Component)]
struct DungeonMember;

#[derive(Component)]
struct DungeonPortal {
    kind: DungeonPortalKind,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum DungeonPortalKind {
    StartExit,
    EndExit,
}

#[derive(Component)]
struct DungeonLabel;

#[derive(Component)]
struct DungeonChallengeMarker;

#[derive(Clone)]
pub(crate) struct DungeonLayout {
    pub(crate) id: IVec2,
    pub(crate) origin: Vec2,
    pub(crate) start_world: Vec2,
    pub(crate) end_world: Vec2,
    pub(crate) challenge_world_positions: Vec<Vec2>,
    pub(crate) treasure_world_positions: Vec<Vec2>,
    pub(crate) boss_world_position: Vec2,
    floor_cells: Vec<IVec2>,
    wall_cells: Vec<IVec2>,
}

pub(crate) fn dungeon_layout_for_id(id: IVec2, seed: WorldSeed) -> DungeonLayout {
    let origin = dungeon_origin(id);
    let mut floor = Vec::new();
    let mut floor_set = HashSet::new();
    let mut main_path = Vec::new();
    let mut current = IVec2::ZERO;
    let mut direction = IVec2::X;
    let path_len = 28 + (hash_id(id, seed, 140) % 12) as usize;

    push_cell(current, &mut floor, &mut floor_set);
    main_path.push(current);
    for step in 0..path_len {
        direction = next_path_direction(id, seed, step, current, direction);
        let mut candidate = current + direction;
        if floor_set.contains(&candidate) {
            direction = rotate_right(direction);
            candidate = current + direction;
        }

        current = candidate;
        push_cell(current, &mut floor, &mut floor_set);
        main_path.push(current);
    }

    for (index, &root) in main_path.iter().enumerate().skip(4).step_by(5) {
        let roll = hash_id(id, seed, 500 + index as u64);
        let mut branch_direction = if roll % 2 == 0 {
            rotate_left(direction_between(main_path[index - 1], root))
        } else {
            rotate_right(direction_between(main_path[index - 1], root))
        };
        let branch_len = 2 + (roll % 4) as i32;
        let mut branch_cell = root;
        for depth in 0..branch_len {
            if hash_id(id, seed, 620 + index as u64 + depth as u64) % 5 == 0 {
                branch_direction = rotate_left(branch_direction);
            }
            branch_cell += branch_direction;
            push_cell(branch_cell, &mut floor, &mut floor_set);
        }
    }

    let mut wall_set = HashSet::new();
    for cell in &floor {
        for neighbor in cardinal_neighbors(*cell) {
            if !floor_set.contains(&neighbor) {
                wall_set.insert(neighbor);
            }
        }
    }

    let challenge_world_positions = [path_len / 4, path_len / 2, path_len * 3 / 4]
        .into_iter()
        .filter_map(|index| main_path.get(index).copied())
        .map(|cell| cell_to_world(origin, cell))
        .collect::<Vec<_>>();
    let treasure_world_positions = floor
        .iter()
        .enumerate()
        .filter(|(index, cell)| {
            *index > 6
                && !main_path.contains(cell)
                && hash_id(id, seed, 900 + *index as u64) % 3 == 0
        })
        .take(5)
        .map(|(_, cell)| cell_to_world(origin, *cell))
        .collect::<Vec<_>>();
    let end_cell = *main_path.last().unwrap_or(&IVec2::ZERO);
    let boss_world_position = cell_to_world(origin, end_cell);

    DungeonLayout {
        id,
        origin,
        start_world: cell_to_world(origin, IVec2::ZERO),
        end_world: boss_world_position + Vec2::new(DUNGEON_CELL_SIZE * 0.42, 0.0),
        challenge_world_positions,
        treasure_world_positions,
        boss_world_position,
        floor_cells: floor,
        wall_cells: wall_set.into_iter().collect(),
    }
}

pub(crate) fn despawn_active_dungeon(commands: &mut Commands, active: &mut ActiveDungeon) {
    for entity in active.entities.drain(..) {
        if let Ok(mut entity_commands) = commands.get_entity(entity) {
            entity_commands.despawn();
        }
    }
    active.layout = None;
    active.exit_armed = false;
}

fn setup_dungeon_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.insert_resource(DungeonAssets {
        entrance_mesh: meshes.add(RegularPolygon::new(ENTRANCE_RADIUS, 6)),
        floor_mesh: meshes.add(Rectangle::new(DUNGEON_CELL_SIZE, DUNGEON_CELL_SIZE)),
        wall_mesh: meshes.add(Rectangle::new(DUNGEON_CELL_SIZE, DUNGEON_CELL_SIZE)),
        portal_mesh: meshes.add(RegularPolygon::new(34.0, 6)),
        challenge_mesh: meshes.add(RegularPolygon::new(24.0, 3)),
        entrance_material: materials.add(Color::srgba(0.25, 0.14, 0.42, 0.92)),
        floor_material: materials.add(Color::srgb(0.20, 0.18, 0.22)),
        wall_material: materials.add(Color::srgb(0.10, 0.09, 0.12)),
        portal_material: materials.add(Color::srgba(0.42, 0.85, 1.0, 0.82)),
        end_portal_material: materials.add(Color::srgba(1.0, 0.74, 0.22, 0.86)),
        challenge_material: materials.add(Color::srgba(1.0, 0.28, 0.18, 0.86)),
        minion_material: materials.add(Color::srgb(0.44, 0.16, 0.62)),
    });
}

fn stream_dungeon_entrances(
    mode: Res<WorldMode>,
    mut commands: Commands,
    assets: Option<Res<DungeonAssets>>,
    player: Query<&Transform, With<Player>>,
    generator: Option<Res<WorldGenerator>>,
    seed: Res<WorldSeed>,
    mut loaded: ResMut<LoadedDungeonEntrances>,
) {
    if !mode.is_overworld() {
        return;
    }

    let (Some(assets), Ok(player), Some(generator)) = (assets, player.single(), generator) else {
        return;
    };

    let player_tile = generation::world_to_tile(player.translation.truncate());
    let player_chunk = generation::tile_to_chunk(player_tile);
    let center_sector = dungeon_sector_for_chunk(player_chunk);

    for sector in sectors_around(center_sector, ENTRANCE_LOAD_RADIUS) {
        if loaded.entrances.contains_key(&sector) {
            continue;
        }

        let Some(position) = dungeon_entrance_position(sector, &generator, *seed) else {
            continue;
        };

        let spawned = spawn_dungeon_entrance(&mut commands, &assets, sector, position);
        loaded.entrances.insert(sector, spawned);
    }

    let stale = loaded
        .entrances
        .keys()
        .copied()
        .filter(|sector| sector_distance(*sector, center_sector) > ENTRANCE_UNLOAD_RADIUS)
        .collect::<Vec<_>>();
    for sector in stale {
        if let Some(spawned) = loaded.entrances.remove(&sector) {
            despawn_if_alive(&mut commands, spawned.entity);
            despawn_if_alive(&mut commands, spawned.label);
        }
    }
}

fn enter_dungeon_from_overworld(
    mut commands: Commands,
    mut mode: ResMut<WorldMode>,
    assets: Option<Res<DungeonAssets>>,
    boss_assets: Option<Res<BossAssets>>,
    item_assets: Option<Res<ItemAssets>>,
    seed: Res<WorldSeed>,
    mut active: ResMut<ActiveDungeon>,
    mut player: Query<&mut Transform, With<Player>>,
    entrances: Query<(&DungeonEntrance, &Transform), Without<Player>>,
) {
    if !mode.is_overworld() || active.layout.is_some() {
        return;
    }

    let (Some(assets), Some(boss_assets), Some(item_assets), Ok(mut player)) =
        (assets, boss_assets, item_assets, player.single_mut())
    else {
        return;
    };

    let player_position = player.translation.truncate();
    let Some((entrance, entrance_transform)) = entrances.iter().find(|(_, transform)| {
        player_position.distance(transform.translation.truncate()) <= ENTRANCE_ACTIVATE_RADIUS
    }) else {
        return;
    };

    let entrance_position = entrance_transform.translation.truncate();
    let return_direction = normalized_or(player_position - entrance_position, Vec2::Y);
    let return_position = entrance_position + return_direction * ENTRANCE_RETURN_OFFSET;
    let layout = dungeon_layout_for_id(entrance.id, *seed);
    despawn_active_dungeon(&mut commands, &mut active);
    spawn_dungeon(
        &mut commands,
        &assets,
        &boss_assets,
        &item_assets,
        &layout,
        *seed,
        &mut active,
    );
    player.translation.x = layout.start_world.x;
    player.translation.y = layout.start_world.y;
    *mode = WorldMode::Dungeon {
        id: entrance.id,
        return_position,
    };
}

fn exit_dungeon(
    mut commands: Commands,
    mut mode: ResMut<WorldMode>,
    mut active: ResMut<ActiveDungeon>,
    mut player: Query<&mut Transform, With<Player>>,
    portals: Query<(&DungeonPortal, &Transform), Without<Player>>,
    bosses: Query<Entity, With<crate::actors::bosses::Boss>>,
) {
    let WorldMode::Dungeon {
        id: _,
        return_position,
    } = *mode
    else {
        return;
    };

    let Ok(mut player) = player.single_mut() else {
        return;
    };

    let player_position = player.translation.truncate();
    if !active.exit_armed {
        let mut portal_count = 0;
        let near_portal = portals.iter().any(|(_, transform)| {
            portal_count += 1;
            player_position.distance(transform.translation.truncate()) <= DUNGEON_EXIT_REARM_RADIUS
        });
        if portal_count > 0 {
            active.exit_armed = !near_portal;
        }
        return;
    }

    let can_use_end_exit = bosses.is_empty();
    let should_exit = portals.iter().any(|(portal, transform)| {
        let near =
            player_position.distance(transform.translation.truncate()) <= DUNGEON_EXIT_RADIUS;
        near && (portal.kind == DungeonPortalKind::StartExit || can_use_end_exit)
    });

    if !should_exit {
        return;
    }

    despawn_active_dungeon(&mut commands, &mut active);
    player.translation.x = return_position.x;
    player.translation.y = return_position.y;
    *mode = WorldMode::Overworld;
}

fn update_dungeon_labels(
    player: Query<&Transform, With<Player>>,
    mut labels: Query<(&mut Transform, &mut TextColor), (With<DungeonLabel>, Without<Player>)>,
) {
    let Ok(player) = player.single() else {
        return;
    };

    let player_position = player.translation.truncate();
    for (mut transform, mut color) in &mut labels {
        let distance = player_position.distance(transform.translation.truncate());
        let alpha = (1.0 - (distance - 120.0) / 260.0).clamp(0.0, 1.0);
        color.0 = Color::srgba(0.86, 0.96, 1.0, alpha);
        transform.translation.z = DUNGEON_LABEL_Z;
    }
}

fn pulse_portals(time: Res<Time>, mut portals: Query<&mut Transform, With<DungeonPortal>>) {
    for mut transform in &mut portals {
        let pulse = (time.elapsed_secs() * 3.2).sin() * 0.08 + 1.0;
        transform.scale = Vec3::splat(pulse);
    }
}

fn spawn_dungeon_entrance(
    commands: &mut Commands,
    assets: &DungeonAssets,
    id: IVec2,
    position: Vec2,
) -> SpawnedDungeonEntrance {
    let mut entrance = commands.spawn(DungeonEntrance { id });
    let entrance_entity = entrance.id();
    entrance.insert(Mesh2d(assets.entrance_mesh.clone()));
    entrance.insert(MeshMaterial2d(assets.entrance_material.clone()));
    entrance.insert(Transform::from_xyz(position.x, position.y, DUNGEON_PROP_Z));

    let mut label = commands.spawn(DungeonLabel);
    let label_entity = label.id();
    label.insert(Text2d::new("Dungeon Gate"));
    label.insert(TextFont::from_font_size(20.0));
    label.insert(TextColor(Color::srgba(0.86, 0.96, 1.0, 0.0)));
    label.insert(TextLayout::new_with_justify(Justify::Center));
    label.insert(Anchor::CENTER);
    label.insert(Text2dShadow {
        offset: Vec2::new(2.0, -2.0),
        color: Color::srgba(0.0, 0.0, 0.0, 0.55),
    });
    label.insert(Transform::from_xyz(
        position.x,
        position.y + 58.0,
        DUNGEON_LABEL_Z,
    ));

    SpawnedDungeonEntrance {
        entity: entrance_entity,
        label: label_entity,
    }
}

fn spawn_dungeon(
    commands: &mut Commands,
    assets: &DungeonAssets,
    boss_assets: &BossAssets,
    item_assets: &ItemAssets,
    layout: &DungeonLayout,
    seed: WorldSeed,
    active: &mut ActiveDungeon,
) {
    active.layout = Some(layout.clone());

    for cell in &layout.floor_cells {
        active.entities.push(spawn_rect(
            commands,
            DungeonMember,
            assets.floor_mesh.clone(),
            assets.floor_material.clone(),
            cell_to_world(layout.origin, *cell),
            DUNGEON_FLOOR_Z,
            Vec2::splat(1.0),
            None,
        ));
    }

    for cell in &layout.wall_cells {
        active.entities.push(spawn_rect(
            commands,
            DungeonMember,
            assets.wall_mesh.clone(),
            assets.wall_material.clone(),
            cell_to_world(layout.origin, *cell),
            DUNGEON_WALL_Z,
            Vec2::splat(1.0),
            Some(Collider::rectangle(DUNGEON_CELL_SIZE, DUNGEON_CELL_SIZE)),
        ));
    }

    active.entities.push(spawn_portal(
        commands,
        assets,
        layout.start_world,
        DungeonPortalKind::StartExit,
    ));
    active.entities.push(spawn_portal(
        commands,
        assets,
        layout.end_world,
        DungeonPortalKind::EndExit,
    ));

    for (index, position) in layout.challenge_world_positions.iter().copied().enumerate() {
        active
            .entities
            .push(spawn_challenge_marker(commands, assets, position));
        spawn_dungeon_minion_pack(commands, assets, position, index, &mut active.entities);
    }

    for (index, position) in layout.treasure_world_positions.iter().copied().enumerate() {
        let id = hash_id(layout.id, seed, 4_000 + index as u64);
        active.entities.push(spawn_collectible(
            commands,
            item_assets,
            id,
            CollectibleKind::RelicShard,
            position,
        ));
    }

    active.entities.push(spawn_dungeon_boss(
        commands,
        boss_assets,
        layout.boss_world_position,
    ));
}

fn spawn_portal(
    commands: &mut Commands,
    assets: &DungeonAssets,
    position: Vec2,
    kind: DungeonPortalKind,
) -> Entity {
    let mut portal = commands.spawn((DungeonPortal { kind }, DungeonMember));
    let id = portal.id();
    portal.insert(Mesh2d(assets.portal_mesh.clone()));
    portal.insert(MeshMaterial2d(match kind {
        DungeonPortalKind::StartExit => assets.portal_material.clone(),
        DungeonPortalKind::EndExit => assets.end_portal_material.clone(),
    }));
    portal.insert(Transform::from_xyz(position.x, position.y, DUNGEON_PROP_Z));
    id
}

fn spawn_challenge_marker(
    commands: &mut Commands,
    assets: &DungeonAssets,
    position: Vec2,
) -> Entity {
    let mut marker = commands.spawn((DungeonChallengeMarker, DungeonMember));
    let id = marker.id();
    marker.insert(Mesh2d(assets.challenge_mesh.clone()));
    marker.insert(MeshMaterial2d(assets.challenge_material.clone()));
    marker.insert(Transform::from_xyz(position.x, position.y, DUNGEON_PROP_Z));
    id
}

fn spawn_dungeon_minion_pack(
    commands: &mut Commands,
    assets: &DungeonAssets,
    center: Vec2,
    pack_index: usize,
    entities: &mut Vec<Entity>,
) {
    let kinds = [
        EnemyKind::Gloomling,
        EnemyKind::Skitter,
        EnemyKind::MireWisp,
    ];
    for index in 0..3 {
        let angle = index as f32 / 3.0 * std::f32::consts::TAU + pack_index as f32 * 0.6;
        let position = center + Vec2::from_angle(angle) * 54.0;
        let kind = kinds[(pack_index + index) % kinds.len()];
        let mut enemy = commands.spawn((Enemy, DungeonMember));
        let id = enemy.id();
        enemy.insert(Mesh2d(assets.challenge_mesh.clone()));
        enemy.insert(MeshMaterial2d(assets.minion_material.clone()));
        enemy.insert(Transform::from_xyz(position.x, position.y, 19.0));
        enemy.insert(EnemyProfile::new(kind));
        enemy.insert(EnemyHealth::new(kind.max_health() * 0.82));
        enemy.insert(EnemyMovement {
            speed: kind.movement_speed(),
        });
        enemy.insert(EnemyBrain::new(kind, pack_index * 5 + index));
        entities.push(id);
    }
}

fn spawn_rect<M: Component>(
    commands: &mut Commands,
    marker: M,
    mesh: Handle<Mesh>,
    material: Handle<ColorMaterial>,
    position: Vec2,
    z: f32,
    scale: Vec2,
    collider: Option<Collider>,
) -> Entity {
    let mut entity = commands.spawn((marker, RigidBody::Static));
    let id = entity.id();
    entity.insert(Mesh2d(mesh));
    entity.insert(MeshMaterial2d(material));
    entity.insert(Transform {
        translation: Vec3::new(position.x, position.y, z),
        scale: Vec3::new(scale.x, scale.y, 1.0),
        ..default()
    });
    if let Some(collider) = collider {
        entity.insert(collider);
    }
    id
}

fn dungeon_entrance_position(
    sector: IVec2,
    generator: &WorldGenerator,
    seed: WorldSeed,
) -> Option<Vec2> {
    if sector == IVec2::ZERO {
        let position = starter_dungeon_entrance_position();
        let tile = generator.sample_tile(generation::world_to_tile(position));
        return (!tile.is_water).then_some(position);
    }

    if hash_id(sector, seed, 10) % 100 > 38 {
        return None;
    }

    let sector_tile_span = ENTRANCE_SECTOR_CHUNKS * CHUNK_TILES;
    let sector_origin_tile = sector * sector_tile_span;
    let tile_offset = Vec2::new(
        unit_01(hash_id(sector, seed, 11)) * sector_tile_span as f32,
        unit_01(hash_id(sector, seed, 12)) * sector_tile_span as f32,
    );
    let position = (sector_origin_tile.as_vec2() + tile_offset) * TILE_SIZE;
    if position.length() < TILE_SIZE * 7.0 {
        return None;
    }

    let tile = generator.sample_tile(generation::world_to_tile(position));
    (!tile.is_water).then_some(position)
}

fn starter_dungeon_entrance_position() -> Vec2 {
    Vec2::new(TILE_SIZE * 2.5, TILE_SIZE)
}

fn next_path_direction(
    id: IVec2,
    seed: WorldSeed,
    step: usize,
    current: IVec2,
    direction: IVec2,
) -> IVec2 {
    if step % 4 == 0 {
        return direction_toward(current, IVec2::new(24, 8 + id.y.rem_euclid(7)));
    }

    let roll = unit_01(hash_id(id + current, seed, 200 + step as u64));
    let mut next = if roll < 0.18 {
        rotate_left(direction)
    } else if roll < 0.36 {
        rotate_right(direction)
    } else if roll > 0.88 {
        direction_toward(current, IVec2::new(18, 8))
    } else {
        direction
    };

    if next == -direction {
        next = direction;
    }
    next
}

fn direction_between(from: IVec2, to: IVec2) -> IVec2 {
    let delta = to - from;
    if delta.x.abs() >= delta.y.abs() {
        IVec2::new(delta.x.signum(), 0)
    } else {
        IVec2::new(0, delta.y.signum())
    }
}

fn direction_toward(from: IVec2, to: IVec2) -> IVec2 {
    let delta = to - from;
    if delta.x.abs() > delta.y.abs() {
        IVec2::new(delta.x.signum().max(1), 0)
    } else if delta.y != 0 {
        IVec2::new(0, delta.y.signum())
    } else {
        IVec2::X
    }
}

fn rotate_left(direction: IVec2) -> IVec2 {
    IVec2::new(-direction.y, direction.x)
}

fn rotate_right(direction: IVec2) -> IVec2 {
    IVec2::new(direction.y, -direction.x)
}

fn push_cell(cell: IVec2, floor: &mut Vec<IVec2>, floor_set: &mut HashSet<IVec2>) {
    if floor_set.insert(cell) {
        floor.push(cell);
    }
}

fn cardinal_neighbors(cell: IVec2) -> [IVec2; 4] {
    [
        cell + IVec2::X,
        cell - IVec2::X,
        cell + IVec2::Y,
        cell - IVec2::Y,
    ]
}

fn cell_to_world(origin: Vec2, cell: IVec2) -> Vec2 {
    origin + cell.as_vec2() * DUNGEON_CELL_SIZE
}

fn dungeon_origin(id: IVec2) -> Vec2 {
    DUNGEON_ORIGIN_BASE
        + Vec2::new(
            id.x as f32 * DUNGEON_CELL_SIZE * 80.0,
            id.y as f32 * DUNGEON_CELL_SIZE * 80.0,
        )
}

fn dungeon_sector_for_chunk(chunk: IVec2) -> IVec2 {
    IVec2::new(
        floor_div(chunk.x, ENTRANCE_SECTOR_CHUNKS),
        floor_div(chunk.y, ENTRANCE_SECTOR_CHUNKS),
    )
}

fn sectors_around(center: IVec2, radius: i32) -> impl Iterator<Item = IVec2> {
    (-radius..=radius).flat_map(move |y| (-radius..=radius).map(move |x| center + IVec2::new(x, y)))
}

fn sector_distance(a: IVec2, b: IVec2) -> i32 {
    (a.x - b.x).abs().max((a.y - b.y).abs())
}

fn floor_div(value: i32, divisor: i32) -> i32 {
    let quotient = value / divisor;
    let remainder = value % divisor;
    if remainder != 0 && ((remainder < 0) != (divisor < 0)) {
        quotient - 1
    } else {
        quotient
    }
}

fn hash_id(id: IVec2, seed: WorldSeed, salt: u64) -> u64 {
    splitmix64(
        seed.0
            ^ salt.wrapping_mul(0xA076_1D64_78BD_642F)
            ^ ((id.x as u64) << 32)
            ^ (id.y as u32 as u64).wrapping_mul(0x9E37_79B9),
    )
}

fn unit_01(hash: u64) -> f32 {
    (hash as f64 / u64::MAX as f64) as f32
}

fn splitmix64(mut value: u64) -> u64 {
    value = value.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut mixed = value;
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    mixed ^ (mixed >> 31)
}

fn normalized_or(value: Vec2, fallback: Vec2) -> Vec2 {
    if value.length_squared() <= f32::EPSILON {
        fallback
    } else {
        value.normalize()
    }
}

fn despawn_if_alive(commands: &mut Commands, entity: Entity) {
    if let Ok(mut entity_commands) = commands.get_entity(entity) {
        entity_commands.despawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dungeon_layout_has_start_end_and_narrow_path() {
        let layout = dungeon_layout_for_id(IVec2::new(3, -2), WorldSeed::default());

        assert!(layout.floor_cells.len() >= 34);
        assert!(layout.wall_cells.len() > layout.floor_cells.len());
        assert!(layout.start_world.distance(layout.end_world) > DUNGEON_CELL_SIZE * 8.0);
        assert_eq!(layout.challenge_world_positions.len(), 3);
    }

    #[test]
    fn dungeon_layout_is_deterministic() {
        let a = dungeon_layout_for_id(IVec2::new(-4, 7), WorldSeed::default());
        let b = dungeon_layout_for_id(IVec2::new(-4, 7), WorldSeed::default());

        assert_eq!(a.floor_cells, b.floor_cells);
        assert_eq!(a.wall_cells.len(), b.wall_cells.len());
        assert_eq!(a.boss_world_position, b.boss_world_position);
    }

    #[test]
    fn dungeon_entrance_exists_near_player_spawn() {
        let seed = WorldSeed::default();
        let generator = WorldGenerator::new(seed);
        let position = dungeon_entrance_position(IVec2::ZERO, &generator, seed)
            .expect("starter sector should always have a dungeon entrance");

        assert!(position.distance(Vec2::ZERO) > ENTRANCE_ACTIVATE_RADIUS);
        assert!(position.distance(Vec2::ZERO) < TILE_SIZE * 3.0);
    }
}
