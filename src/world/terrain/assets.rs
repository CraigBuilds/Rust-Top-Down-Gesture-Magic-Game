use std::collections::HashMap;

use bevy::prelude::*;

use crate::art::palette;
use crate::world::generation::{GeneratedTile, TILE_SIZE, TerrainSurface};
use crate::world::terrain::components::{
    ANCIENT_PILLAR_SIZE, CABIN_DOOR_SIZE, CABIN_SIZE, CRYSTAL_RADIUS, FLOWER_RADIUS,
    GIANT_MUSHROOM_RADIUS, LOG_LENGTH, LOG_RADIUS, MARKET_STALL_SIZE, OBELISK_RADIUS, PINE_RADIUS,
    REEDS_SIZE, ROCK_RADIUS, SHRUB_RADIUS, STANDING_STONE_SIZE, STONE_WALL_SIZE, TREE_RADIUS,
    WATCHTOWER_SIZE,
};

#[derive(Resource)]
pub(crate) struct WorldArt {
    pub(super) tile_mesh: Handle<Mesh>,
    pub(super) tree_mesh: Handle<Mesh>,
    pub(super) pine_mesh: Handle<Mesh>,
    pub(super) rock_mesh: Handle<Mesh>,
    pub(super) log_mesh: Handle<Mesh>,
    pub(super) shrub_mesh: Handle<Mesh>,
    pub(super) reeds_mesh: Handle<Mesh>,
    pub(super) flower_mesh: Handle<Mesh>,
    pub(super) cabin_mesh: Handle<Mesh>,
    pub(super) cabin_door_mesh: Handle<Mesh>,
    pub(super) stone_wall_mesh: Handle<Mesh>,
    pub(super) crystal_mesh: Handle<Mesh>,
    pub(super) mushroom_mesh: Handle<Mesh>,
    pub(super) standing_stone_mesh: Handle<Mesh>,
    pub(super) obelisk_mesh: Handle<Mesh>,
    pub(super) ancient_pillar_mesh: Handle<Mesh>,
    pub(super) watchtower_mesh: Handle<Mesh>,
    pub(super) market_stall_mesh: Handle<Mesh>,
    tile_materials: HashMap<TerrainSurface, [Handle<ColorMaterial>; 4]>,
    pub(super) tree_material: Handle<ColorMaterial>,
    pub(super) pine_material: Handle<ColorMaterial>,
    pub(super) rock_material: Handle<ColorMaterial>,
    pub(super) log_material: Handle<ColorMaterial>,
    pub(super) shrub_material: Handle<ColorMaterial>,
    pub(super) reeds_material: Handle<ColorMaterial>,
    pub(super) flower_material: Handle<ColorMaterial>,
    pub(super) cabin_material: Handle<ColorMaterial>,
    pub(super) cabin_door_material: Handle<ColorMaterial>,
    pub(super) stone_wall_material: Handle<ColorMaterial>,
    pub(super) crystal_material: Handle<ColorMaterial>,
    pub(super) mushroom_material: Handle<ColorMaterial>,
    pub(super) standing_stone_material: Handle<ColorMaterial>,
    pub(super) obelisk_material: Handle<ColorMaterial>,
    pub(super) ancient_pillar_material: Handle<ColorMaterial>,
    pub(super) watchtower_material: Handle<ColorMaterial>,
    pub(super) market_stall_material: Handle<ColorMaterial>,
}

impl WorldArt {
    pub(super) fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<ColorMaterial>) -> Self {
        let mut tile_materials = HashMap::new();
        register_surface_materials(&mut tile_materials, materials);

        Self {
            tile_mesh: meshes.add(Rectangle::new(TILE_SIZE, TILE_SIZE)),
            tree_mesh: meshes.add(Circle::new(TREE_RADIUS)),
            pine_mesh: meshes.add(RegularPolygon::new(PINE_RADIUS, 3)),
            rock_mesh: meshes.add(RegularPolygon::new(ROCK_RADIUS, 7)),
            log_mesh: meshes.add(Capsule2d::new(LOG_RADIUS, LOG_LENGTH)),
            shrub_mesh: meshes.add(Circle::new(SHRUB_RADIUS)),
            reeds_mesh: meshes.add(Rectangle::new(REEDS_SIZE.x, REEDS_SIZE.y)),
            flower_mesh: meshes.add(Circle::new(FLOWER_RADIUS)),
            cabin_mesh: meshes.add(Rectangle::new(CABIN_SIZE.x, CABIN_SIZE.y)),
            cabin_door_mesh: meshes.add(Rectangle::new(CABIN_DOOR_SIZE.x, CABIN_DOOR_SIZE.y)),
            stone_wall_mesh: meshes.add(Rectangle::new(STONE_WALL_SIZE.x, STONE_WALL_SIZE.y)),
            crystal_mesh: meshes.add(RegularPolygon::new(CRYSTAL_RADIUS, 4)),
            mushroom_mesh: meshes.add(Circle::new(GIANT_MUSHROOM_RADIUS)),
            standing_stone_mesh: meshes
                .add(Rectangle::new(STANDING_STONE_SIZE.x, STANDING_STONE_SIZE.y)),
            obelisk_mesh: meshes.add(RegularPolygon::new(OBELISK_RADIUS, 5)),
            ancient_pillar_mesh: meshes
                .add(Rectangle::new(ANCIENT_PILLAR_SIZE.x, ANCIENT_PILLAR_SIZE.y)),
            watchtower_mesh: meshes.add(Rectangle::new(WATCHTOWER_SIZE.x, WATCHTOWER_SIZE.y)),
            market_stall_mesh: meshes.add(Rectangle::new(MARKET_STALL_SIZE.x, MARKET_STALL_SIZE.y)),
            tile_materials,
            tree_material: materials.add(palette::TREE_CANOPY),
            pine_material: materials.add(palette::PINE_CANOPY),
            rock_material: materials.add(palette::ROCK),
            log_material: materials.add(palette::LOG),
            shrub_material: materials.add(palette::SHRUB),
            reeds_material: materials.add(palette::REEDS),
            flower_material: materials.add(palette::FLOWERS),
            cabin_material: materials.add(palette::CABIN),
            cabin_door_material: materials.add(palette::CABIN_DOOR),
            stone_wall_material: materials.add(palette::STONE_WALL),
            crystal_material: materials.add(palette::CRYSTAL),
            mushroom_material: materials.add(palette::GIANT_MUSHROOM),
            standing_stone_material: materials.add(palette::STANDING_STONE),
            obelisk_material: materials.add(palette::OBELISK),
            ancient_pillar_material: materials.add(palette::ANCIENT_PILLAR),
            watchtower_material: materials.add(palette::WATCHTOWER),
            market_stall_material: materials.add(palette::MARKET_STALL),
        }
    }

    pub(super) fn tile_material(&self, tile: &GeneratedTile) -> Handle<ColorMaterial> {
        self.tile_materials[&tile.surface][tile.variant as usize].clone()
    }
}

fn register_surface_materials(
    tile_materials: &mut HashMap<TerrainSurface, [Handle<ColorMaterial>; 4]>,
    materials: &mut Assets<ColorMaterial>,
) {
    for (surface, colors) in [
        (
            TerrainSurface::MeadowGrass,
            palette::meadow_grass_variants(),
        ),
        (
            TerrainSurface::ClearingGrass,
            palette::clearing_grass_variants(),
        ),
        (
            TerrainSurface::ForestFloor,
            palette::forest_floor_variants(),
        ),
        (TerrainSurface::PineNeedles, palette::pine_needle_variants()),
        (TerrainSurface::WetMud, palette::wet_mud_variants()),
        (TerrainSurface::HillStone, palette::hill_stone_variants()),
        (TerrainSurface::ShoreSand, palette::shore_sand_variants()),
        (TerrainSurface::RiverWater, palette::river_water_variants()),
        (TerrainSurface::LakeWater, palette::lake_water_variants()),
        (
            TerrainSurface::CrystalMoss,
            palette::crystal_moss_variants(),
        ),
        (
            TerrainSurface::MushroomLoam,
            palette::mushroom_loam_variants(),
        ),
        (TerrainSurface::FrostGrass, palette::frost_grass_variants()),
        (TerrainSurface::AshSoil, palette::ash_soil_variants()),
        (TerrainSurface::SunGrass, palette::sun_grass_variants()),
        (
            TerrainSurface::AncientPaving,
            palette::ancient_paving_variants(),
        ),
    ] {
        tile_materials.insert(surface, colors.map(|color| materials.add(color)));
    }
}
