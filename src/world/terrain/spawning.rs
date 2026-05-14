use avian2d::prelude::*;
use bevy::prelude::*;

use crate::world::generation::{
    self, CHUNK_TILES, FeatureKind, GeneratedFeature, GeneratedTile, TerrainSurface, WorldGenerator,
};
use crate::world::terrain::assets::WorldArt;
use crate::world::terrain::components::*;

pub(super) fn spawn_chunk(
    commands: &mut Commands,
    generator: &WorldGenerator,
    art: &WorldArt,
    chunk: IVec2,
) -> Vec<Entity> {
    let mut entities = Vec::with_capacity((CHUNK_TILES * CHUNK_TILES) as usize * 2);
    let origin = generation::chunk_tile_origin(chunk);

    for y in 0..CHUNK_TILES {
        for x in 0..CHUNK_TILES {
            let tile = generator.sample_tile(origin + IVec2::new(x, y));
            entities.push(spawn_tile(commands, art, &tile, chunk));

            for feature in generator.features_for_tile(&tile) {
                spawn_feature(commands, art, feature, chunk, &mut entities);
            }
        }
    }

    entities
}

fn spawn_tile(
    commands: &mut Commands,
    art: &WorldArt,
    tile: &GeneratedTile,
    chunk: IVec2,
) -> Entity {
    let mut entity = commands.spawn(TerrainTile {
        _coords: tile.coords,
        _biome: tile.biome,
    });
    let id = entity.id();
    entity.insert(Mesh2d(art.tile_mesh.clone()));
    entity.insert(MeshMaterial2d(art.tile_material(tile)));
    entity.insert(WorldChunkMember { _chunk: chunk });
    entity.insert(Transform::from_xyz(
        tile.center.x,
        tile.center.y,
        terrain_z(tile),
    ));

    if tile.is_water {
        entity.insert(DeepWater);
    }

    id
}

fn spawn_feature(
    commands: &mut Commands,
    art: &WorldArt,
    feature: GeneratedFeature,
    chunk: IVec2,
    entities: &mut Vec<Entity>,
) {
    match feature.kind {
        FeatureKind::Tree => entities.push(spawn_tree(commands, art, feature, chunk)),
        FeatureKind::PineTree => entities.push(spawn_pine_tree(commands, art, feature, chunk)),
        FeatureKind::Rock => entities.push(spawn_rock(commands, art, feature, chunk)),
        FeatureKind::Log => entities.push(spawn_log(commands, art, feature, chunk)),
        FeatureKind::Cabin => spawn_cabin(commands, art, feature, chunk, entities),
        FeatureKind::StoneRuin => spawn_stone_ruin(commands, art, feature, chunk, entities),
        FeatureKind::Shrub => entities.push(spawn_shrub(commands, art, feature, chunk)),
        FeatureKind::Reeds => entities.push(spawn_reeds(commands, art, feature, chunk)),
        FeatureKind::FlowerPatch => {
            entities.push(spawn_flower_patch(commands, art, feature, chunk))
        }
        FeatureKind::CrystalCluster => {
            entities.push(spawn_crystal_cluster(commands, art, feature, chunk))
        }
        FeatureKind::GiantMushroom => {
            entities.push(spawn_giant_mushroom(commands, art, feature, chunk))
        }
        FeatureKind::StandingStone => {
            entities.push(spawn_standing_stone(commands, art, feature, chunk))
        }
        FeatureKind::Obelisk => entities.push(spawn_obelisk(commands, art, feature, chunk)),
        FeatureKind::AncientPillar => {
            entities.push(spawn_ancient_pillar(commands, art, feature, chunk))
        }
        FeatureKind::RuinedWall => entities.push(spawn_stone_wall(
            commands,
            art,
            feature.position,
            feature.rotation,
            feature.scale,
            chunk,
        )),
        FeatureKind::Watchtower => entities.push(spawn_watchtower(commands, art, feature, chunk)),
        FeatureKind::MarketStall => {
            entities.push(spawn_market_stall(commands, art, feature, chunk))
        }
    }
}

fn spawn_tree(
    commands: &mut Commands,
    art: &WorldArt,
    feature: GeneratedFeature,
    chunk: IVec2,
) -> Entity {
    let entity = spawn_feature_base(
        commands,
        Tree,
        art.tree_mesh.clone(),
        art.tree_material.clone(),
        scaled_transform(feature.position, 11.0, feature.scale),
        chunk,
    );
    commands
        .entity(entity)
        .insert(Collider::circle(TREE_COLLIDER_RADIUS * feature.scale));
    entity
}

fn spawn_pine_tree(
    commands: &mut Commands,
    art: &WorldArt,
    feature: GeneratedFeature,
    chunk: IVec2,
) -> Entity {
    let entity = spawn_feature_base(
        commands,
        PineTree,
        art.pine_mesh.clone(),
        art.pine_material.clone(),
        rotated_scaled_transform(
            feature.position,
            11.0,
            feature.rotation + std::f32::consts::FRAC_PI_2,
            feature.scale,
        ),
        chunk,
    );
    commands
        .entity(entity)
        .insert(Collider::circle(PINE_COLLIDER_RADIUS * feature.scale));
    entity
}

fn spawn_rock(
    commands: &mut Commands,
    art: &WorldArt,
    feature: GeneratedFeature,
    chunk: IVec2,
) -> Entity {
    let entity = spawn_feature_base(
        commands,
        Rock,
        art.rock_mesh.clone(),
        art.rock_material.clone(),
        rotated_scaled_transform(feature.position, 12.0, feature.rotation, feature.scale),
        chunk,
    );
    commands
        .entity(entity)
        .insert(Collider::circle(ROCK_COLLIDER_RADIUS * feature.scale));
    entity
}

fn spawn_log(
    commands: &mut Commands,
    art: &WorldArt,
    feature: GeneratedFeature,
    chunk: IVec2,
) -> Entity {
    let entity = spawn_feature_base(
        commands,
        FallenLog,
        art.log_mesh.clone(),
        art.log_material.clone(),
        rotated_scaled_transform(feature.position, 12.0, feature.rotation, feature.scale),
        chunk,
    );
    commands.entity(entity).insert(Collider::capsule(
        LOG_RADIUS * feature.scale,
        LOG_LENGTH * feature.scale,
    ));
    entity
}

fn spawn_shrub(
    commands: &mut Commands,
    art: &WorldArt,
    feature: GeneratedFeature,
    chunk: IVec2,
) -> Entity {
    let entity = spawn_feature_base(
        commands,
        Shrub,
        art.shrub_mesh.clone(),
        art.shrub_material.clone(),
        scaled_transform(feature.position, 10.0, feature.scale),
        chunk,
    );
    commands
        .entity(entity)
        .insert(Collider::circle(SHRUB_COLLIDER_RADIUS * feature.scale));
    entity
}

fn spawn_reeds(
    commands: &mut Commands,
    art: &WorldArt,
    feature: GeneratedFeature,
    chunk: IVec2,
) -> Entity {
    spawn_feature_base(
        commands,
        Reeds,
        art.reeds_mesh.clone(),
        art.reeds_material.clone(),
        rotated_scaled_transform(feature.position, 10.0, feature.rotation, feature.scale),
        chunk,
    )
}

fn spawn_flower_patch(
    commands: &mut Commands,
    art: &WorldArt,
    feature: GeneratedFeature,
    chunk: IVec2,
) -> Entity {
    spawn_feature_base(
        commands,
        FlowerPatch,
        art.flower_mesh.clone(),
        art.flower_material.clone(),
        scaled_transform(feature.position, 10.0, feature.scale),
        chunk,
    )
}

fn spawn_crystal_cluster(
    commands: &mut Commands,
    art: &WorldArt,
    feature: GeneratedFeature,
    chunk: IVec2,
) -> Entity {
    let entity = spawn_feature_base(
        commands,
        CrystalCluster,
        art.crystal_mesh.clone(),
        art.crystal_material.clone(),
        rotated_scaled_transform(
            feature.position,
            12.0,
            feature.rotation + std::f32::consts::FRAC_PI_4,
            feature.scale,
        ),
        chunk,
    );
    commands
        .entity(entity)
        .insert(Collider::circle(CRYSTAL_COLLIDER_RADIUS * feature.scale));
    entity
}

fn spawn_giant_mushroom(
    commands: &mut Commands,
    art: &WorldArt,
    feature: GeneratedFeature,
    chunk: IVec2,
) -> Entity {
    let entity = spawn_feature_base(
        commands,
        GiantMushroom,
        art.mushroom_mesh.clone(),
        art.mushroom_material.clone(),
        scaled_transform(feature.position, 11.0, feature.scale),
        chunk,
    );
    commands.entity(entity).insert(Collider::circle(
        GIANT_MUSHROOM_COLLIDER_RADIUS * feature.scale,
    ));
    entity
}

fn spawn_standing_stone(
    commands: &mut Commands,
    art: &WorldArt,
    feature: GeneratedFeature,
    chunk: IVec2,
) -> Entity {
    let entity = spawn_feature_base(
        commands,
        StandingStone,
        art.standing_stone_mesh.clone(),
        art.standing_stone_material.clone(),
        rotated_scaled_transform(feature.position, 12.0, feature.rotation, feature.scale),
        chunk,
    );
    commands.entity(entity).insert(Collider::rectangle(
        STANDING_STONE_SIZE.x * feature.scale,
        STANDING_STONE_SIZE.y * feature.scale,
    ));
    entity
}

fn spawn_obelisk(
    commands: &mut Commands,
    art: &WorldArt,
    feature: GeneratedFeature,
    chunk: IVec2,
) -> Entity {
    let entity = spawn_feature_base(
        commands,
        Obelisk,
        art.obelisk_mesh.clone(),
        art.obelisk_material.clone(),
        rotated_scaled_transform(feature.position, 13.0, feature.rotation, feature.scale),
        chunk,
    );
    commands
        .entity(entity)
        .insert(Collider::circle(OBELISK_RADIUS * feature.scale));
    entity
}

fn spawn_ancient_pillar(
    commands: &mut Commands,
    art: &WorldArt,
    feature: GeneratedFeature,
    chunk: IVec2,
) -> Entity {
    let entity = spawn_feature_base(
        commands,
        AncientPillar,
        art.ancient_pillar_mesh.clone(),
        art.ancient_pillar_material.clone(),
        rotated_scaled_transform(feature.position, 12.0, feature.rotation, feature.scale),
        chunk,
    );
    commands.entity(entity).insert(Collider::rectangle(
        ANCIENT_PILLAR_SIZE.x * feature.scale,
        ANCIENT_PILLAR_SIZE.y * feature.scale,
    ));
    entity
}

fn spawn_watchtower(
    commands: &mut Commands,
    art: &WorldArt,
    feature: GeneratedFeature,
    chunk: IVec2,
) -> Entity {
    let entity = spawn_feature_base(
        commands,
        Watchtower,
        art.watchtower_mesh.clone(),
        art.watchtower_material.clone(),
        rotated_scaled_transform(feature.position, 9.0, feature.rotation, feature.scale),
        chunk,
    );
    commands.entity(entity).insert(Collider::rectangle(
        WATCHTOWER_SIZE.x * feature.scale,
        WATCHTOWER_SIZE.y * feature.scale,
    ));
    entity
}

fn spawn_market_stall(
    commands: &mut Commands,
    art: &WorldArt,
    feature: GeneratedFeature,
    chunk: IVec2,
) -> Entity {
    let entity = spawn_feature_base(
        commands,
        MarketStall,
        art.market_stall_mesh.clone(),
        art.market_stall_material.clone(),
        rotated_scaled_transform(feature.position, 10.0, feature.rotation, feature.scale),
        chunk,
    );
    commands.entity(entity).insert(Collider::rectangle(
        MARKET_STALL_SIZE.x * feature.scale,
        MARKET_STALL_SIZE.y * feature.scale,
    ));
    entity
}

fn spawn_cabin(
    commands: &mut Commands,
    art: &WorldArt,
    feature: GeneratedFeature,
    chunk: IVec2,
    entities: &mut Vec<Entity>,
) {
    let cabin = spawn_feature_base(
        commands,
        Cabin,
        art.cabin_mesh.clone(),
        art.cabin_material.clone(),
        rotated_scaled_transform(feature.position, 9.0, feature.rotation, feature.scale),
        chunk,
    );
    commands.entity(cabin).insert(Collider::rectangle(
        CABIN_SIZE.x * feature.scale,
        CABIN_SIZE.y * feature.scale,
    ));
    entities.push(cabin);

    let door_offset = rotate_vec2(
        Vec2::new(0.0, -CABIN_SIZE.y * 0.5 * feature.scale),
        feature.rotation,
    );
    entities.push(spawn_feature_base(
        commands,
        CabinDoor,
        art.cabin_door_mesh.clone(),
        art.cabin_door_material.clone(),
        rotated_scaled_transform(
            feature.position + door_offset,
            10.0,
            feature.rotation,
            feature.scale,
        ),
        chunk,
    ));
}

fn spawn_stone_ruin(
    commands: &mut Commands,
    art: &WorldArt,
    feature: GeneratedFeature,
    chunk: IVec2,
    entities: &mut Vec<Entity>,
) {
    let wall_offsets = [
        Vec2::new(0.0, 38.0),
        Vec2::new(-38.0, -10.0),
        Vec2::new(38.0, -10.0),
    ];
    let wall_rotations = [
        0.0,
        std::f32::consts::FRAC_PI_2,
        std::f32::consts::FRAC_PI_2,
    ];

    for (offset, rotation) in wall_offsets.into_iter().zip(wall_rotations) {
        let position = feature.position + rotate_vec2(offset * feature.scale, feature.rotation);
        entities.push(spawn_stone_wall(
            commands,
            art,
            position,
            feature.rotation + rotation,
            feature.scale,
            chunk,
        ));
    }
}

fn spawn_stone_wall(
    commands: &mut Commands,
    art: &WorldArt,
    position: Vec2,
    rotation: f32,
    scale: f32,
    chunk: IVec2,
) -> Entity {
    let entity = spawn_feature_base(
        commands,
        StoneWall,
        art.stone_wall_mesh.clone(),
        art.stone_wall_material.clone(),
        rotated_scaled_transform(position, 12.0, rotation, scale),
        chunk,
    );
    commands.entity(entity).insert(Collider::rectangle(
        STONE_WALL_SIZE.x * scale,
        STONE_WALL_SIZE.y * scale,
    ));
    entity
}

fn spawn_feature_base<M: Component>(
    commands: &mut Commands,
    marker: M,
    mesh: Handle<Mesh>,
    material: Handle<ColorMaterial>,
    transform: Transform,
    chunk: IVec2,
) -> Entity {
    let mut entity = commands.spawn(marker);
    let id = entity.id();
    entity.insert(Mesh2d(mesh));
    entity.insert(MeshMaterial2d(material));
    entity.insert(WorldChunkMember { _chunk: chunk });
    entity.insert(transform);
    id
}

fn terrain_z(tile: &GeneratedTile) -> f32 {
    match tile.surface {
        TerrainSurface::RiverWater | TerrainSurface::LakeWater => -0.2,
        _ => 0.0,
    }
}

fn scaled_transform(position: Vec2, z: f32, scale: f32) -> Transform {
    let mut transform = Transform::from_xyz(position.x, position.y, z);
    transform.scale = Vec3::splat(scale);
    transform
}

fn rotated_scaled_transform(position: Vec2, z: f32, rotation: f32, scale: f32) -> Transform {
    let mut transform = scaled_transform(position, z, scale);
    transform.rotation = Quat::from_rotation_z(rotation);
    transform
}

fn rotate_vec2(value: Vec2, rotation: f32) -> Vec2 {
    let (sin, cos) = rotation.sin_cos();
    Vec2::new(value.x * cos - value.y * sin, value.x * sin + value.y * cos)
}
