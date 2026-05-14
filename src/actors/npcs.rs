use std::collections::HashMap;

use bevy::prelude::*;
use bevy::sprite::{Anchor, Text2dShadow};

use crate::actors::player::Player;
use crate::quests::{DialogueState, QuestLog, QuestStartResult};
use crate::world::generation::{self, CHUNK_TILES, TILE_SIZE, WorldGenerator, WorldSeed};
use crate::world::mode::WorldMode;

const NPC_LOAD_RADIUS: i32 = 2;
const NPC_UNLOAD_RADIUS: i32 = NPC_LOAD_RADIUS + 1;
const NPC_SECTOR_CHUNKS: i32 = 4;
const NPC_INTERACT_RADIUS: f32 = 92.0;
const NPC_Z: f32 = 24.0;
const NPC_LABEL_Z: f32 = 930.0;

pub struct NpcPlugin;

impl Plugin for NpcPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LoadedNpcs>()
            .add_systems(Startup, setup_npc_assets)
            .add_systems(
                Update,
                (
                    stream_npcs,
                    talk_to_nearby_npcs.after(stream_npcs),
                    update_npc_labels,
                ),
            );
    }
}

#[derive(Resource)]
struct NpcAssets {
    body_mesh: Handle<Mesh>,
    elder_material: Handle<ColorMaterial>,
    scout_material: Handle<ColorMaterial>,
    scholar_material: Handle<ColorMaterial>,
}

#[derive(Resource, Default)]
struct LoadedNpcs {
    npcs: HashMap<IVec2, SpawnedNpc>,
}

struct SpawnedNpc {
    entity: Entity,
    label: Entity,
}

#[derive(Component)]
struct Npc {
    role: NpcRole,
    sector: IVec2,
}

#[derive(Debug, Copy, Clone)]
enum NpcRole {
    Elder,
    Scout,
    Scholar,
}

impl NpcRole {
    const fn name(self) -> &'static str {
        match self {
            Self::Elder => "Elder Mara",
            Self::Scout => "Path Scout",
            Self::Scholar => "Relic Scholar",
        }
    }

    const fn line(self) -> &'static str {
        match self {
            Self::Elder => "The old roads wake below. Bring me three relic shards.",
            Self::Scout => {
                "Dungeon gates hum when you draw close. Follow the trail, not the walls."
            }
            Self::Scholar => "Bosses rehearse their violence. Watch the taunt, then move.",
        }
    }
}

#[derive(Component)]
struct NpcLabel {
    owner: Entity,
}

fn setup_npc_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.insert_resource(NpcAssets {
        body_mesh: meshes.add(Circle::new(19.0)),
        elder_material: materials.add(Color::srgb(0.86, 0.66, 0.32)),
        scout_material: materials.add(Color::srgb(0.32, 0.72, 0.46)),
        scholar_material: materials.add(Color::srgb(0.42, 0.58, 0.96)),
    });
}

fn stream_npcs(
    mode: Res<WorldMode>,
    mut commands: Commands,
    assets: Option<Res<NpcAssets>>,
    player: Query<&Transform, With<Player>>,
    generator: Option<Res<WorldGenerator>>,
    seed: Res<WorldSeed>,
    mut loaded: ResMut<LoadedNpcs>,
) {
    if !mode.is_overworld() {
        return;
    }

    let (Some(assets), Ok(player), Some(generator)) = (assets, player.single(), generator) else {
        return;
    };

    let player_tile = generation::world_to_tile(player.translation.truncate());
    let center_sector = npc_sector_for_chunk(generation::tile_to_chunk(player_tile));

    for sector in sectors_around(center_sector, NPC_LOAD_RADIUS) {
        if loaded.npcs.contains_key(&sector) {
            continue;
        }

        let Some(position) = npc_position(sector, &generator, *seed) else {
            continue;
        };
        let role = match hash_id(sector, *seed, 80) % 3 {
            0 => NpcRole::Elder,
            1 => NpcRole::Scout,
            _ => NpcRole::Scholar,
        };
        let spawned = spawn_npc(&mut commands, &assets, sector, role, position);
        loaded.npcs.insert(sector, spawned);
    }

    let stale = loaded
        .npcs
        .keys()
        .copied()
        .filter(|sector| sector_distance(*sector, center_sector) > NPC_UNLOAD_RADIUS)
        .collect::<Vec<_>>();
    for sector in stale {
        if let Some(spawned) = loaded.npcs.remove(&sector) {
            despawn_if_alive(&mut commands, spawned.entity);
            despawn_if_alive(&mut commands, spawned.label);
        }
    }
}

fn talk_to_nearby_npcs(
    player: Query<&Transform, With<Player>>,
    npcs: Query<(&Npc, &Transform)>,
    mut quests: ResMut<QuestLog>,
    mut dialogue: ResMut<DialogueState>,
) {
    let Ok(player) = player.single() else {
        return;
    };

    let player_position = player.translation.truncate();
    let Some((npc, _)) = npcs.iter().find(|(_, transform)| {
        player_position.distance(transform.translation.truncate()) <= NPC_INTERACT_RADIUS
    }) else {
        return;
    };

    let quest_result = if matches!(npc.role, NpcRole::Elder | NpcRole::Scholar) {
        Some(quests.start_gather_relics())
    } else {
        None
    };

    let suffix = match quest_result {
        Some(QuestStartResult::Started) => " Quest added.",
        Some(QuestStartResult::AlreadyActive) => " Keep gathering.",
        Some(QuestStartResult::AlreadyCompleted) => " You already proved it.",
        None => "",
    };
    dialogue.say(format!(
        "{}: {}{}",
        npc.role.name(),
        npc.role.line(),
        suffix
    ));
}

fn update_npc_labels(
    player: Query<&Transform, With<Player>>,
    npcs: Query<(&Npc, &Transform)>,
    mut labels: Query<(&NpcLabel, &mut Transform, &mut TextColor), (Without<Player>, Without<Npc>)>,
) {
    let Ok(player) = player.single() else {
        return;
    };

    let player_position = player.translation.truncate();
    for (label, mut transform, mut color) in &mut labels {
        let Ok((npc, npc_transform)) = npcs.get(label.owner) else {
            continue;
        };
        let npc_position = npc_transform.translation.truncate();
        transform.translation.x = npc_position.x;
        transform.translation.y = npc_position.y + 42.0;
        let alpha =
            (1.0 - (player_position.distance(npc_position) - 110.0) / 220.0).clamp(0.0, 1.0);
        color.0 = Color::srgba(0.96, 0.94, 0.78, alpha);
        let _ = npc.sector;
    }
}

fn spawn_npc(
    commands: &mut Commands,
    assets: &NpcAssets,
    sector: IVec2,
    role: NpcRole,
    position: Vec2,
) -> SpawnedNpc {
    let mut npc = commands.spawn(Npc { role, sector });
    let npc_entity = npc.id();
    npc.insert(Mesh2d(assets.body_mesh.clone()));
    npc.insert(MeshMaterial2d(match role {
        NpcRole::Elder => assets.elder_material.clone(),
        NpcRole::Scout => assets.scout_material.clone(),
        NpcRole::Scholar => assets.scholar_material.clone(),
    }));
    npc.insert(Transform::from_xyz(position.x, position.y, NPC_Z));

    let mut label = commands.spawn(NpcLabel { owner: npc_entity });
    let label_entity = label.id();
    label.insert(Text2d::new(role.name()));
    label.insert(TextFont::from_font_size(18.0));
    label.insert(TextColor(Color::srgba(0.96, 0.94, 0.78, 0.0)));
    label.insert(TextLayout::new_with_justify(Justify::Center));
    label.insert(Anchor::CENTER);
    label.insert(Text2dShadow {
        offset: Vec2::new(2.0, -2.0),
        color: Color::srgba(0.0, 0.0, 0.0, 0.55),
    });
    label.insert(Transform::from_xyz(
        position.x,
        position.y + 42.0,
        NPC_LABEL_Z,
    ));
    commands.entity(npc_entity).add_child(label_entity);

    SpawnedNpc {
        entity: npc_entity,
        label: label_entity,
    }
}

fn npc_position(sector: IVec2, generator: &WorldGenerator, seed: WorldSeed) -> Option<Vec2> {
    if hash_id(sector, seed, 10) % 100 > 46 {
        return None;
    }

    let sector_tile_span = NPC_SECTOR_CHUNKS * CHUNK_TILES;
    let sector_origin_tile = sector * sector_tile_span;
    let position = (sector_origin_tile.as_vec2()
        + Vec2::new(
            unit_01(hash_id(sector, seed, 20)) * sector_tile_span as f32,
            unit_01(hash_id(sector, seed, 21)) * sector_tile_span as f32,
        ))
        * TILE_SIZE;
    if position.length() < TILE_SIZE * 4.0 {
        return None;
    }

    let tile = generator.sample_tile(generation::world_to_tile(position));
    (!tile.is_water).then_some(position)
}

fn npc_sector_for_chunk(chunk: IVec2) -> IVec2 {
    IVec2::new(
        floor_div(chunk.x, NPC_SECTOR_CHUNKS),
        floor_div(chunk.y, NPC_SECTOR_CHUNKS),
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

fn despawn_if_alive(commands: &mut Commands, entity: Entity) {
    if let Ok(mut entity_commands) = commands.get_entity(entity) {
        entity_commands.despawn();
    }
}
