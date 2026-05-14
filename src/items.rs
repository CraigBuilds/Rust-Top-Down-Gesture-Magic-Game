use std::collections::{HashMap, HashSet};

use bevy::prelude::*;
use bevy::sprite::{Anchor, Text2dShadow};

use crate::actors::player::Player;
use crate::hud::HudState;
use crate::quests::QuestLog;
use crate::world::generation::{self, CHUNK_TILES, TILE_SIZE, WorldGenerator, WorldSeed};
use crate::world::mode::WorldMode;

const ITEM_LOAD_RADIUS: i32 = 2;
const ITEM_UNLOAD_RADIUS: i32 = ITEM_LOAD_RADIUS + 1;
const ITEM_SECTOR_CHUNKS: i32 = 2;
const COLLECT_RADIUS: f32 = 44.0;
const ITEM_Z: f32 = 32.0;
const ITEM_LABEL_Z: f32 = 910.0;

pub struct ItemPlugin;

impl Plugin for ItemPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LoadedCollectibles>()
            .init_resource::<CollectedItems>()
            .add_systems(Startup, setup_item_assets)
            .add_systems(
                Update,
                (
                    stream_overworld_collectibles,
                    collect_items.after(stream_overworld_collectibles),
                    update_item_labels,
                ),
            );
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) enum CollectibleKind {
    RelicShard,
    VerdantSeed,
}

impl CollectibleKind {
    const fn label(self) -> &'static str {
        match self {
            Self::RelicShard => "Relic Shard",
            Self::VerdantSeed => "Verdant Seed",
        }
    }

    const fn color(self) -> Color {
        match self {
            Self::RelicShard => Color::srgb(0.72, 0.92, 1.0),
            Self::VerdantSeed => Color::srgb(0.52, 1.0, 0.46),
        }
    }
}

#[derive(Resource)]
pub(crate) struct ItemAssets {
    shard_mesh: Handle<Mesh>,
    seed_mesh: Handle<Mesh>,
    shard_material: Handle<ColorMaterial>,
    seed_material: Handle<ColorMaterial>,
}

#[derive(Resource, Default)]
struct LoadedCollectibles {
    sectors: HashMap<IVec2, Vec<Entity>>,
}

#[derive(Resource, Default)]
struct CollectedItems {
    ids: HashSet<u64>,
}

#[derive(Component)]
pub(crate) struct Collectible {
    id: u64,
    kind: CollectibleKind,
}

#[derive(Component)]
struct CollectibleLabel {
    owner: Entity,
}

fn setup_item_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.insert_resource(ItemAssets {
        shard_mesh: meshes.add(RegularPolygon::new(15.0, 4)),
        seed_mesh: meshes.add(Circle::new(12.0)),
        shard_material: materials.add(CollectibleKind::RelicShard.color()),
        seed_material: materials.add(CollectibleKind::VerdantSeed.color()),
    });
}

pub(crate) fn spawn_collectible(
    commands: &mut Commands,
    assets: &ItemAssets,
    id: u64,
    kind: CollectibleKind,
    position: Vec2,
) -> Entity {
    let mut item = commands.spawn(Collectible { id, kind });
    let item_entity = item.id();
    item.insert(Mesh2d(match kind {
        CollectibleKind::RelicShard => assets.shard_mesh.clone(),
        CollectibleKind::VerdantSeed => assets.seed_mesh.clone(),
    }));
    item.insert(MeshMaterial2d(match kind {
        CollectibleKind::RelicShard => assets.shard_material.clone(),
        CollectibleKind::VerdantSeed => assets.seed_material.clone(),
    }));
    item.insert(Transform::from_xyz(position.x, position.y, ITEM_Z));

    let label_entity = {
        let mut label = commands.spawn(CollectibleLabel { owner: item_entity });
        let label_entity = label.id();
        label.insert(Text2d::new(kind.label()));
        label.insert(TextFont::from_font_size(16.0));
        label.insert(TextColor(kind.color().with_alpha(0.0)));
        label.insert(TextLayout::new_with_justify(Justify::Center));
        label.insert(Anchor::CENTER);
        label.insert(Text2dShadow {
            offset: Vec2::new(2.0, -2.0),
            color: Color::srgba(0.0, 0.0, 0.0, 0.55),
        });
        label.insert(Transform::from_xyz(
            position.x,
            position.y + 34.0,
            ITEM_LABEL_Z,
        ));
        label_entity
    };
    commands.entity(item_entity).add_child(label_entity);

    item_entity
}

fn stream_overworld_collectibles(
    mode: Res<WorldMode>,
    mut commands: Commands,
    assets: Option<Res<ItemAssets>>,
    player: Query<&Transform, With<Player>>,
    generator: Option<Res<WorldGenerator>>,
    seed: Res<WorldSeed>,
    collected: Res<CollectedItems>,
    mut loaded: ResMut<LoadedCollectibles>,
) {
    if !mode.is_overworld() {
        return;
    }

    let (Some(assets), Ok(player), Some(generator)) = (assets, player.single(), generator) else {
        return;
    };

    let player_tile = generation::world_to_tile(player.translation.truncate());
    let center_sector = item_sector_for_chunk(generation::tile_to_chunk(player_tile));

    for sector in sectors_around(center_sector, ITEM_LOAD_RADIUS) {
        if loaded.sectors.contains_key(&sector) {
            continue;
        }

        let mut entities = Vec::new();
        for slot in 0..2 {
            let id = item_id(sector, slot, *seed);
            if collected.ids.contains(&id) {
                continue;
            }

            let Some(position) = collectible_position(sector, slot, &generator, *seed) else {
                continue;
            };
            let kind = if hash_id(sector, *seed, 300 + slot as u64) % 4 == 0 {
                CollectibleKind::VerdantSeed
            } else {
                CollectibleKind::RelicShard
            };
            entities.push(spawn_collectible(
                &mut commands,
                &assets,
                id,
                kind,
                position,
            ));
        }
        loaded.sectors.insert(sector, entities);
    }

    let stale = loaded
        .sectors
        .keys()
        .copied()
        .filter(|sector| sector_distance(*sector, center_sector) > ITEM_UNLOAD_RADIUS)
        .collect::<Vec<_>>();
    for sector in stale {
        if let Some(entities) = loaded.sectors.remove(&sector) {
            for entity in entities {
                despawn_if_alive(&mut commands, entity);
            }
        }
    }
}

fn collect_items(
    mut commands: Commands,
    mut hud: ResMut<HudState>,
    mut quests: ResMut<QuestLog>,
    mut collected: ResMut<CollectedItems>,
    player: Query<&Transform, With<Player>>,
    items: Query<(Entity, &Collectible, &Transform)>,
    labels: Query<(Entity, &CollectibleLabel)>,
) {
    let Ok(player) = player.single() else {
        return;
    };

    let player_position = player.translation.truncate();
    for (entity, item, transform) in &items {
        if player_position.distance(transform.translation.truncate()) > COLLECT_RADIUS {
            continue;
        }

        collected.ids.insert(item.id);
        match item.kind {
            CollectibleKind::RelicShard => hud.relic_shards += 1,
            CollectibleKind::VerdantSeed => hud.experience += 1,
        }
        quests.record_collectible(item.kind);
        commands.entity(entity).despawn();
        for (label_entity, label) in &labels {
            if label.owner == entity {
                commands.entity(label_entity).despawn();
            }
        }
    }
}

fn update_item_labels(
    player: Query<&Transform, With<Player>>,
    items: Query<&Transform, With<Collectible>>,
    mut labels: Query<
        (&CollectibleLabel, &mut Transform, &mut TextColor),
        (Without<Player>, Without<Collectible>),
    >,
) {
    let Ok(player) = player.single() else {
        return;
    };

    let player_position = player.translation.truncate();
    for (label, mut transform, mut color) in &mut labels {
        let Ok(item_transform) = items.get(label.owner) else {
            continue;
        };
        let item_position = item_transform.translation.truncate();
        transform.translation.x = item_position.x;
        transform.translation.y = item_position.y + 34.0;
        let alpha =
            (1.0 - (player_position.distance(item_position) - 70.0) / 160.0).clamp(0.0, 1.0);
        color.0 = color.0.with_alpha(alpha);
    }
}

fn collectible_position(
    sector: IVec2,
    slot: u8,
    generator: &WorldGenerator,
    seed: WorldSeed,
) -> Option<Vec2> {
    if hash_id(sector, seed, 90 + slot as u64) % 100 > 52 {
        return None;
    }

    let sector_tile_span = ITEM_SECTOR_CHUNKS * CHUNK_TILES;
    let sector_origin_tile = sector * sector_tile_span;
    let position = (sector_origin_tile.as_vec2()
        + Vec2::new(
            unit_01(hash_id(sector, seed, 100 + slot as u64)) * sector_tile_span as f32,
            unit_01(hash_id(sector, seed, 110 + slot as u64)) * sector_tile_span as f32,
        ))
        * TILE_SIZE;
    if position.length() < TILE_SIZE * 3.5 {
        return None;
    }

    let tile = generator.sample_tile(generation::world_to_tile(position));
    (!tile.is_water).then_some(position)
}

fn item_sector_for_chunk(chunk: IVec2) -> IVec2 {
    IVec2::new(
        floor_div(chunk.x, ITEM_SECTOR_CHUNKS),
        floor_div(chunk.y, ITEM_SECTOR_CHUNKS),
    )
}

fn item_id(sector: IVec2, slot: u8, seed: WorldSeed) -> u64 {
    hash_id(sector, seed, 1_000 + slot as u64)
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

fn despawn_if_alive(commands: &mut Commands, entity: Entity) {
    if let Ok(mut entity_commands) = commands.get_entity(entity) {
        entity_commands.despawn();
    }
}
