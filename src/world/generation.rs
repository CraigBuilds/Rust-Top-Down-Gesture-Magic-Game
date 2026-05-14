use bevy::prelude::*;
use noise::{NoiseFn, OpenSimplex};

pub(crate) const TILE_SIZE: f32 = 128.0;
pub(crate) const CHUNK_TILES: i32 = 8;
pub(crate) const ENEMY_NEST_SECTOR_CHUNKS: i32 = 1;

const FEATURE_CANDIDATES_PER_TILE: u8 = 6;
const AREA_CELL_TILES: i32 = 18;
const SETTLEMENT_CELL_TILES: i32 = 34;
const STARTER_SAFE_RADIUS: f32 = TILE_SIZE * 3.0;
const STARTER_BLEND_RADIUS: f32 = TILE_SIZE * 6.0;
const ENEMY_NEST_SAFE_RADIUS: f32 = STARTER_BLEND_RADIUS + TILE_SIZE * 2.5;

#[derive(Resource, Copy, Clone)]
pub(crate) struct WorldSeed(pub u64);

impl Default for WorldSeed {
    fn default() -> Self {
        Self(7_314_159)
    }
}

#[derive(Resource)]
pub(crate) struct WorldGenerator {
    seed: WorldSeed,
    continent: LayeredNoise,
    elevation_detail: LayeredNoise,
    ridges: LayeredNoise,
    erosion: LayeredNoise,
    moisture: LayeredNoise,
    temperature: LayeredNoise,
    forest: LayeredNoise,
    clearing: LayeredNoise,
    lake: LayeredNoise,
    river: LayeredNoise,
    magic: LayeredNoise,
    settlement: LayeredNoise,
    warp_x: LayeredNoise,
    warp_y: LayeredNoise,
}

impl WorldGenerator {
    pub(crate) fn new(seed: WorldSeed) -> Self {
        Self {
            seed,
            continent: LayeredNoise::new(seed, 11, 0.00040, 4, 2.05, 0.52),
            elevation_detail: LayeredNoise::new(seed, 12, 0.00170, 3, 2.10, 0.46),
            ridges: LayeredNoise::new(seed, 13, 0.00094, 3, 2.04, 0.48),
            erosion: LayeredNoise::new(seed, 14, 0.00058, 3, 2.00, 0.50),
            moisture: LayeredNoise::new(seed, 21, 0.00068, 4, 2.00, 0.56),
            temperature: LayeredNoise::new(seed, 31, 0.00038, 3, 2.00, 0.50),
            forest: LayeredNoise::new(seed, 41, 0.00105, 4, 2.18, 0.52),
            clearing: LayeredNoise::new(seed, 51, 0.00172, 3, 2.20, 0.58),
            lake: LayeredNoise::new(seed, 61, 0.00074, 4, 2.00, 0.50),
            river: LayeredNoise::new(seed, 71, 0.00070, 3, 2.00, 0.48),
            magic: LayeredNoise::new(seed, 72, 0.00062, 4, 2.12, 0.54),
            settlement: LayeredNoise::new(seed, 73, 0.00046, 3, 2.00, 0.50),
            warp_x: LayeredNoise::new(seed, 81, 0.00030, 3, 2.00, 0.50),
            warp_y: LayeredNoise::new(seed, 91, 0.00030, 3, 2.00, 0.50),
        }
    }

    pub(crate) fn sample_tile(&self, coords: IVec2) -> GeneratedTile {
        let context = self.context(coords);
        let shape = self.world_shape_stage(&context);
        let climate = self.climate_stage(&context, &shape);
        let hydrology = self.hydrology_stage(&context, &shape, &climate);
        let biome = self.biome_stage(&context, &shape, &climate, &hydrology);
        let ground = self.ground_stage(&shape, &climate, &hydrology, &biome);

        GeneratedTile {
            coords,
            center: context.position,
            biome: biome.biome,
            area: biome.area,
            surface: ground.surface,
            forest_density: biome.forest_density,
            area_strength: biome.area_strength,
            is_water: ground.is_water,
            variant: (tile_hash(coords, self.seed, 900) % 4) as u8,
        }
    }

    pub(crate) fn features_for_tile(&self, tile: &GeneratedTile) -> Vec<GeneratedFeature> {
        if tile.center.length() < STARTER_SAFE_RADIUS {
            return starter_features(tile, self.seed);
        }

        let mut features = Vec::new();
        if let Some(structure) = self.structure_for_tile(tile) {
            let blocks_natural_features = structure.kind.blocks_natural_features();
            features.push(structure);
            if blocks_natural_features {
                return features;
            }
        }

        for slot in 0..FEATURE_CANDIDATES_PER_TILE {
            if let Some(feature) = self.natural_feature_for_candidate(tile, slot) {
                features.push(feature);
            }
        }

        features
    }

    pub(crate) fn enemy_nest_for_sector(&self, sector: IVec2) -> Option<GeneratedEnemyNest> {
        let roll = unit_01(tile_hash(sector, self.seed, 9_000));
        if roll > 0.42 {
            return None;
        }

        let sector_tile_span = ENEMY_NEST_SECTOR_CHUNKS * CHUNK_TILES;
        let sector_origin_tile = sector * sector_tile_span;
        let tile_offset = Vec2::new(
            unit_01(tile_hash(sector, self.seed, 9_001)) * sector_tile_span as f32,
            unit_01(tile_hash(sector, self.seed, 9_002)) * sector_tile_span as f32,
        );
        let position = (sector_origin_tile.as_vec2() + tile_offset) * TILE_SIZE;
        if position.length() < ENEMY_NEST_SAFE_RADIUS {
            return None;
        }

        let tile = self.sample_tile(world_to_tile(position));
        if tile.is_water {
            return None;
        }

        Some(GeneratedEnemyNest {
            sector,
            kind: EnemyNestKind::for_biome(tile.biome),
            position,
            rotation: unit_range(tile_hash(sector, self.seed, 9_003)) * std::f32::consts::PI,
            scale: 0.88 + unit_01(tile_hash(sector, self.seed, 9_004)) * 0.34,
        })
    }

    fn context(&self, coords: IVec2) -> TileGenerationContext {
        let position = tile_center(coords);
        TileGenerationContext {
            coords,
            position,
            large_warp: self.warp(position, 460.0),
            local_warp: self.warp(position + Vec2::new(1517.0, -932.0), 210.0),
            starter: starter_safety(position),
        }
    }

    fn world_shape_stage(&self, context: &TileGenerationContext) -> WorldShapeStage {
        let base = self.continent.sample(context.large_warp) * 0.76;
        let detail = self.elevation_detail.sample(context.local_warp) * 0.20;
        let ridge_line = self
            .ridges
            .sample(context.large_warp + Vec2::new(-420.0, 760.0));
        let ruggedness = (1.0 - ridge_line.abs())
            .clamp(0.0, 1.0)
            .powf(1.55)
            .clamp(0.0, 1.0);
        let erosion =
            ((self.erosion.sample(context.large_warp * 0.72) + 1.0) * 0.5).clamp(0.0, 1.0);
        let elevation = (base + detail + ruggedness * 0.16 - erosion * 0.08).clamp(-1.0, 1.0);

        WorldShapeStage {
            elevation,
            ruggedness,
            erosion,
            starter: context.starter,
        }
    }

    fn climate_stage(
        &self,
        context: &TileGenerationContext,
        shape: &WorldShapeStage,
    ) -> ClimateStage {
        let mut moisture = self
            .moisture
            .sample(self.warp(context.position + Vec2::splat(1234.0), 170.0));
        moisture = ((moisture + 1.0) * 0.5).clamp(0.0, 1.0);

        let latitude_cooling = (context.position.y * 0.00010).sin() * 0.18;
        let temperature = ((self.temperature.sample(context.position) + 1.0) * 0.5
            - latitude_cooling
            - shape.elevation.max(0.0) * 0.10)
            .clamp(0.0, 1.0);

        let magic = ((self
            .magic
            .sample(context.large_warp + Vec2::new(333.0, 971.0))
            + 1.0)
            * 0.5
            + shape.ruggedness * 0.10)
            .clamp(0.0, 1.0);
        let fertility =
            (moisture * 0.56 + (1.0 - shape.ruggedness) * 0.24 + magic * 0.20).clamp(0.0, 1.0);

        ClimateStage {
            moisture,
            temperature,
            magic,
            fertility,
        }
    }

    fn hydrology_stage(
        &self,
        context: &TileGenerationContext,
        shape: &WorldShapeStage,
        climate: &ClimateStage,
    ) -> HydrologyStage {
        let river_line = self.river.sample(
            self.warp(context.position + Vec2::new(840.0, 210.0), 520.0)
                + Vec2::new(shape.erosion * 200.0, 0.0),
        );
        let river_distance = river_line.abs();
        let river_width =
            0.012 + climate.moisture * 0.012 + (0.18 - shape.elevation).max(0.0) * 0.012;
        let river_strength = 1.0 - smoothstep(river_width, river_width + 0.038, river_distance);

        let lake_noise = ((self
            .lake
            .sample(self.warp(context.position - Vec2::new(620.0, 350.0), 240.0))
            + 1.0)
            * 0.5)
            .clamp(0.0, 1.0);
        let basin = (0.18 - shape.elevation).max(0.0) * 0.55;
        let lake_score =
            lake_noise * 0.48 + climate.moisture * 0.20 + basin - shape.ruggedness * 0.14;
        let lake_strength = smoothstep(0.78, 0.94, lake_score);

        let safe_water_block = shape.starter > 0.34;
        let is_river = river_strength > 0.78 && shape.elevation > -0.54 && !safe_water_block;
        let is_lake = lake_strength > 0.68 && !safe_water_block;
        let is_water = is_river || is_lake;
        let near_water =
            (river_strength > 0.14 || lake_strength > 0.16) && !is_water && !safe_water_block;

        HydrologyStage {
            river_strength,
            lake_strength,
            is_river,
            is_lake,
            is_water,
            near_water,
        }
    }

    fn biome_stage(
        &self,
        context: &TileGenerationContext,
        shape: &WorldShapeStage,
        climate: &ClimateStage,
        hydrology: &HydrologyStage,
    ) -> BiomeStage {
        let clearing_strength = ((self.clearing.sample(self.warp(context.position, 220.0)) + 1.0)
            * 0.5)
            .clamp(0.0, 1.0);
        let forest_noise = ((self
            .forest
            .sample(context.large_warp + Vec2::new(92.0, -37.0))
            + 1.0)
            * 0.5)
            .clamp(0.0, 1.0);

        let mut forest_density = forest_noise * (0.40 + climate.fertility * 0.66);
        forest_density *= 1.0 - smoothstep(0.56, 0.88, clearing_strength) * 0.92;
        forest_density *= 1.0 - shape.starter * 0.86;
        forest_density *= 1.0 - hydrology.river_strength * 0.38;
        forest_density *= 1.0 - shape.ruggedness * 0.20;
        forest_density = forest_density.clamp(0.0, 1.0);

        let mut biome =
            classify_biome(shape, climate, hydrology, forest_density, clearing_strength);

        let area_seed = self.nearest_area_seed(context.coords, AREA_CELL_TILES, 6_000);
        let settlement_seed = self.nearest_area_seed(context.coords, SETTLEMENT_CELL_TILES, 6_500);
        let settlement_pressure = ((self
            .settlement
            .sample(context.large_warp + Vec2::new(-1300.0, 511.0))
            + 1.0)
            * 0.5)
            .clamp(0.0, 1.0);
        let area = classify_area(
            biome,
            shape,
            climate,
            hydrology,
            forest_density,
            area_seed,
            settlement_seed,
            settlement_pressure,
        );
        biome = biome_for_area(biome, area, climate);

        BiomeStage {
            biome,
            area,
            area_strength: area_seed.strength.max(settlement_seed.strength * 0.85),
            forest_density,
            clearing_strength,
        }
    }

    fn ground_stage(
        &self,
        shape: &WorldShapeStage,
        climate: &ClimateStage,
        hydrology: &HydrologyStage,
        biome: &BiomeStage,
    ) -> GroundStage {
        GroundStage {
            surface: classify_surface(shape, climate, hydrology, biome),
            is_water: hydrology.is_water,
        }
    }

    fn nearest_area_seed(&self, coords: IVec2, cell_size: i32, salt: u64) -> AreaSeed {
        let base_cell = IVec2::new(
            floor_div(coords.x, cell_size),
            floor_div(coords.y, cell_size),
        );
        let mut nearest = AreaSeed {
            strength: 0.0,
            roll: 1.0,
        };
        let mut nearest_distance = f32::MAX;

        for y in -1..=1 {
            for x in -1..=1 {
                let cell = base_cell + IVec2::new(x, y);
                let center = Vec2::new(
                    (cell.x * cell_size) as f32
                        + unit_01(tile_hash(cell, self.seed, salt + 1)) * cell_size as f32,
                    (cell.y * cell_size) as f32
                        + unit_01(tile_hash(cell, self.seed, salt + 2)) * cell_size as f32,
                );
                let distance = coords.as_vec2().distance(center);
                if distance >= nearest_distance {
                    continue;
                }

                nearest_distance = distance;
                let radius = cell_size as f32
                    * (0.26 + unit_01(tile_hash(cell, self.seed, salt + 3)) * 0.22);
                nearest = AreaSeed {
                    strength: 1.0 - smoothstep(radius * 0.45, radius, distance),
                    roll: unit_01(tile_hash(cell, self.seed, salt + 4)),
                };
            }
        }

        nearest
    }

    fn natural_feature_for_candidate(
        &self,
        tile: &GeneratedTile,
        slot: u8,
    ) -> Option<GeneratedFeature> {
        if tile.is_water {
            return None;
        }

        let roll = unit_01(tile_hash(tile.coords, self.seed, 1_000 + slot as u64));
        let position = candidate_position(tile.coords, self.seed, slot);
        let rotation = unit_range(tile_hash(tile.coords, self.seed, 1_100 + slot as u64))
            * std::f32::consts::PI;
        let scale = 0.78 + unit_01(tile_hash(tile.coords, self.seed, 1_200 + slot as u64)) * 0.58;

        let kind = area_feature_kind(tile, roll).or_else(|| biome_feature_kind(tile, roll))?;
        let spacing = kind.minimum_spacing();
        if !candidate_has_spacing(tile.coords, self.seed, slot, position, spacing) {
            return None;
        }

        Some(GeneratedFeature {
            kind,
            position,
            rotation,
            scale,
        })
    }

    fn structure_for_tile(&self, tile: &GeneratedTile) -> Option<GeneratedFeature> {
        if tile.is_water || tile.center.length() < STARTER_BLEND_RADIUS {
            return None;
        }

        if matches!(tile.area, AreaKind::RuinedCity | AreaKind::RuinedVillage) {
            let block_size = if tile.area == AreaKind::RuinedCity {
                2
            } else {
                4
            };
            let district = IVec2::new(
                floor_div(tile.coords.x, block_size),
                floor_div(tile.coords.y, block_size),
            );
            let chosen = IVec2::new(
                district.x * block_size
                    + (tile_hash(district, self.seed, 3_010) % block_size as u64) as i32,
                district.y * block_size
                    + (tile_hash(district, self.seed, 3_011) % block_size as u64) as i32,
            );

            if chosen != tile.coords {
                return None;
            }

            let roll = unit_01(tile_hash(tile.coords, self.seed, 3_120));
            let kind = match tile.area {
                AreaKind::RuinedCity => {
                    if roll < 0.18 {
                        FeatureKind::Cabin
                    } else if roll < 0.40 {
                        FeatureKind::StoneRuin
                    } else if roll < 0.62 {
                        FeatureKind::RuinedWall
                    } else if roll < 0.78 {
                        FeatureKind::AncientPillar
                    } else if roll < 0.90 {
                        FeatureKind::MarketStall
                    } else {
                        FeatureKind::Watchtower
                    }
                }
                _ => {
                    if roll < 0.30 {
                        FeatureKind::Cabin
                    } else if roll < 0.56 {
                        FeatureKind::StoneRuin
                    } else if roll < 0.74 {
                        FeatureKind::RuinedWall
                    } else if roll < 0.86 {
                        FeatureKind::MarketStall
                    } else {
                        return None;
                    }
                }
            };

            return Some(GeneratedFeature {
                kind,
                position: tile.center
                    + Vec2::new(
                        unit_range(tile_hash(tile.coords, self.seed, 3_210)) * TILE_SIZE * 0.12,
                        unit_range(tile_hash(tile.coords, self.seed, 3_211)) * TILE_SIZE * 0.12,
                    ),
                rotation: unit_range(tile_hash(tile.coords, self.seed, 3_310))
                    * std::f32::consts::PI,
                scale: 0.88 + unit_01(tile_hash(tile.coords, self.seed, 3_410)) * 0.24,
            });
        }

        if matches!(tile.area, AreaKind::StoneCircle | AreaKind::SkyShrine)
            && tile.area_strength > 0.48
        {
            let district = IVec2::new(floor_div(tile.coords.x, 3), floor_div(tile.coords.y, 3));
            let chosen = IVec2::new(
                district.x * 3 + (tile_hash(district, self.seed, 3_020) % 3) as i32,
                district.y * 3 + (tile_hash(district, self.seed, 3_021) % 3) as i32,
            );
            if chosen == tile.coords {
                let roll = unit_01(tile_hash(tile.coords, self.seed, 3_130));
                return Some(GeneratedFeature {
                    kind: if tile.area == AreaKind::SkyShrine && roll < 0.38 {
                        FeatureKind::Obelisk
                    } else {
                        FeatureKind::StandingStone
                    },
                    position: tile.center
                        + Vec2::new(
                            unit_range(tile_hash(tile.coords, self.seed, 3_220)) * TILE_SIZE * 0.18,
                            unit_range(tile_hash(tile.coords, self.seed, 3_221)) * TILE_SIZE * 0.18,
                        ),
                    rotation: unit_range(tile_hash(tile.coords, self.seed, 3_320))
                        * std::f32::consts::PI,
                    scale: 0.94 + unit_01(tile_hash(tile.coords, self.seed, 3_420)) * 0.34,
                });
            }
        }

        if tile.forest_density > 0.42
            || !matches!(
                tile.biome,
                Biome::Meadow
                    | Biome::Clearing
                    | Biome::Hills
                    | Biome::Riverbank
                    | Biome::SunlitPlain
            )
        {
            return None;
        }

        let district = IVec2::new(floor_div(tile.coords.x, 5), floor_div(tile.coords.y, 5));
        let chosen = IVec2::new(
            district.x * 5 + (tile_hash(district, self.seed, 3_000) % 5) as i32,
            district.y * 5 + (tile_hash(district, self.seed, 3_001) % 5) as i32,
        );

        if chosen != tile.coords {
            return None;
        }

        let roll = unit_01(tile_hash(tile.coords, self.seed, 3_100));
        let kind = if roll < 0.22 {
            FeatureKind::Cabin
        } else if roll < 0.50 {
            FeatureKind::StoneRuin
        } else if roll < 0.58 {
            FeatureKind::StandingStone
        } else {
            return None;
        };

        Some(GeneratedFeature {
            kind,
            position: tile.center
                + Vec2::new(
                    unit_range(tile_hash(tile.coords, self.seed, 3_200)) * TILE_SIZE * 0.16,
                    unit_range(tile_hash(tile.coords, self.seed, 3_201)) * TILE_SIZE * 0.16,
                ),
            rotation: unit_range(tile_hash(tile.coords, self.seed, 3_300)) * std::f32::consts::PI,
            scale: 0.92 + unit_01(tile_hash(tile.coords, self.seed, 3_400)) * 0.26,
        })
    }

    fn warp(&self, position: Vec2, strength: f32) -> Vec2 {
        let offset = Vec2::new(self.warp_x.sample(position), self.warp_y.sample(position));
        position + offset * strength
    }
}

#[derive(Debug, Copy, Clone)]
struct TileGenerationContext {
    coords: IVec2,
    position: Vec2,
    large_warp: Vec2,
    local_warp: Vec2,
    starter: f32,
}

#[derive(Debug, Copy, Clone)]
struct WorldShapeStage {
    elevation: f32,
    ruggedness: f32,
    erosion: f32,
    starter: f32,
}

#[derive(Debug, Copy, Clone)]
struct ClimateStage {
    moisture: f32,
    temperature: f32,
    magic: f32,
    fertility: f32,
}

#[derive(Debug, Copy, Clone)]
struct HydrologyStage {
    river_strength: f32,
    lake_strength: f32,
    is_river: bool,
    is_lake: bool,
    is_water: bool,
    near_water: bool,
}

#[derive(Debug, Copy, Clone)]
struct BiomeStage {
    biome: Biome,
    area: AreaKind,
    area_strength: f32,
    forest_density: f32,
    clearing_strength: f32,
}

#[derive(Debug, Copy, Clone)]
struct GroundStage {
    surface: TerrainSurface,
    is_water: bool,
}

#[derive(Debug, Copy, Clone)]
struct AreaSeed {
    strength: f32,
    roll: f32,
}

#[derive(Debug, Copy, Clone)]
pub(crate) struct GeneratedTile {
    pub coords: IVec2,
    pub center: Vec2,
    pub biome: Biome,
    pub area: AreaKind,
    pub surface: TerrainSurface,
    pub forest_density: f32,
    pub area_strength: f32,
    pub is_water: bool,
    pub variant: u8,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub(crate) enum Biome {
    Meadow,
    Clearing,
    BroadleafForest,
    PineForest,
    Wetland,
    Hills,
    Riverbank,
    Lakeshore,
    CrystalGrove,
    MushroomWood,
    Frostwood,
    AshenWastes,
    SunlitPlain,
    RuinedCity,
    EnchantedMarsh,
    Craglands,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub(crate) enum AreaKind {
    Open,
    WildflowerPlain,
    AncientGrove,
    CrystalField,
    MushroomRing,
    Moonwell,
    StoneCircle,
    RuinedVillage,
    RuinedCity,
    SunkenRuin,
    ObsidianCrags,
    SkyShrine,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub(crate) enum TerrainSurface {
    MeadowGrass,
    ClearingGrass,
    ForestFloor,
    PineNeedles,
    WetMud,
    HillStone,
    ShoreSand,
    RiverWater,
    LakeWater,
    CrystalMoss,
    MushroomLoam,
    FrostGrass,
    AshSoil,
    SunGrass,
    AncientPaving,
}

#[derive(Debug, Copy, Clone)]
pub(crate) struct GeneratedFeature {
    pub kind: FeatureKind,
    pub position: Vec2,
    pub rotation: f32,
    pub scale: f32,
}

#[derive(Debug, Copy, Clone)]
pub(crate) struct GeneratedEnemyNest {
    pub sector: IVec2,
    pub kind: EnemyNestKind,
    pub position: Vec2,
    pub rotation: f32,
    pub scale: f32,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub(crate) enum EnemyNestKind {
    Forest,
    Ruin,
    Wetland,
    Hill,
}

impl EnemyNestKind {
    fn for_biome(biome: Biome) -> Self {
        match biome {
            Biome::BroadleafForest
            | Biome::PineForest
            | Biome::CrystalGrove
            | Biome::MushroomWood
            | Biome::Frostwood => Self::Forest,
            Biome::Wetland | Biome::Riverbank | Biome::Lakeshore | Biome::EnchantedMarsh => {
                Self::Wetland
            }
            Biome::Hills | Biome::Craglands | Biome::AshenWastes => Self::Hill,
            Biome::Meadow | Biome::Clearing | Biome::SunlitPlain | Biome::RuinedCity => Self::Ruin,
        }
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub(crate) enum FeatureKind {
    Tree,
    PineTree,
    Rock,
    Log,
    Cabin,
    StoneRuin,
    Shrub,
    Reeds,
    FlowerPatch,
    CrystalCluster,
    GiantMushroom,
    StandingStone,
    Obelisk,
    AncientPillar,
    RuinedWall,
    Watchtower,
    MarketStall,
}

impl FeatureKind {
    fn minimum_spacing(self) -> f32 {
        match self {
            Self::Tree | Self::PineTree => 70.0,
            Self::Rock | Self::Log => 58.0,
            Self::Cabin | Self::Watchtower => 180.0,
            Self::StoneRuin | Self::MarketStall => 138.0,
            Self::Shrub => 44.0,
            Self::Reeds | Self::FlowerPatch => 32.0,
            Self::CrystalCluster => 46.0,
            Self::GiantMushroom => 60.0,
            Self::StandingStone | Self::AncientPillar | Self::RuinedWall => 82.0,
            Self::Obelisk => 150.0,
        }
    }

    fn blocks_natural_features(self) -> bool {
        matches!(
            self,
            Self::Cabin | Self::StoneRuin | Self::Obelisk | Self::Watchtower | Self::MarketStall
        )
    }
}

#[derive(Clone)]
struct LayeredNoise {
    source: OpenSimplex,
    frequency: f64,
    octaves: usize,
    lacunarity: f64,
    persistence: f64,
}

impl LayeredNoise {
    fn new(
        seed: WorldSeed,
        salt: u64,
        frequency: f64,
        octaves: usize,
        lacunarity: f64,
        persistence: f64,
    ) -> Self {
        Self {
            source: OpenSimplex::new(seed_u32(seed, salt)),
            frequency,
            octaves,
            lacunarity,
            persistence,
        }
    }

    fn sample(&self, position: Vec2) -> f32 {
        let mut value = 0.0;
        let mut amplitude = 1.0;
        let mut amplitude_sum = 0.0;
        let mut frequency = self.frequency;

        for _ in 0..self.octaves {
            value += self
                .source
                .get([position.x as f64 * frequency, position.y as f64 * frequency])
                * amplitude;
            amplitude_sum += amplitude;
            amplitude *= self.persistence;
            frequency *= self.lacunarity;
        }

        (value / amplitude_sum).clamp(-1.0, 1.0) as f32
    }
}

pub(crate) fn world_to_tile(position: Vec2) -> IVec2 {
    IVec2::new(
        (position.x / TILE_SIZE).floor() as i32,
        (position.y / TILE_SIZE).floor() as i32,
    )
}

pub(crate) fn tile_to_chunk(coords: IVec2) -> IVec2 {
    IVec2::new(
        floor_div(coords.x, CHUNK_TILES),
        floor_div(coords.y, CHUNK_TILES),
    )
}

pub(crate) fn chunk_to_enemy_nest_sector(chunk: IVec2) -> IVec2 {
    IVec2::new(
        floor_div(chunk.x, ENEMY_NEST_SECTOR_CHUNKS),
        floor_div(chunk.y, ENEMY_NEST_SECTOR_CHUNKS),
    )
}

pub(crate) fn chunk_tile_origin(chunk: IVec2) -> IVec2 {
    chunk * CHUNK_TILES
}

fn classify_biome(
    shape: &WorldShapeStage,
    climate: &ClimateStage,
    hydrology: &HydrologyStage,
    forest_density: f32,
    clearing_strength: f32,
) -> Biome {
    if hydrology.is_water {
        return if hydrology.is_river {
            Biome::Riverbank
        } else {
            Biome::Lakeshore
        };
    }

    if shape.starter > 0.52 || clearing_strength > 0.76 {
        return Biome::Clearing;
    }

    if hydrology.near_water {
        return if hydrology.lake_strength > hydrology.river_strength {
            Biome::Lakeshore
        } else {
            Biome::Riverbank
        };
    }

    if shape.ruggedness > 0.74 && climate.magic > 0.58 {
        return Biome::Craglands;
    }

    if shape.elevation > 0.56 {
        return if climate.magic > 0.66 {
            Biome::CrystalGrove
        } else {
            Biome::Hills
        };
    }

    if climate.temperature > 0.70 && climate.moisture < 0.30 && shape.elevation > 0.05 {
        return Biome::AshenWastes;
    }

    if climate.moisture > 0.70 && shape.elevation < 0.24 {
        return if climate.magic > 0.52 {
            Biome::EnchantedMarsh
        } else {
            Biome::Wetland
        };
    }

    if forest_density > 0.50 {
        if climate.magic > 0.70 {
            return if climate.moisture > 0.56 {
                Biome::MushroomWood
            } else {
                Biome::CrystalGrove
            };
        }

        return if climate.temperature < 0.34 {
            Biome::Frostwood
        } else if climate.temperature < 0.45 {
            Biome::PineForest
        } else {
            Biome::BroadleafForest
        };
    }

    if climate.temperature > 0.60 && climate.moisture < 0.48 {
        return Biome::SunlitPlain;
    }

    Biome::Meadow
}

fn classify_area(
    biome: Biome,
    shape: &WorldShapeStage,
    climate: &ClimateStage,
    hydrology: &HydrologyStage,
    forest_density: f32,
    area_seed: AreaSeed,
    settlement_seed: AreaSeed,
    settlement_pressure: f32,
) -> AreaKind {
    if hydrology.is_water || shape.starter > 0.45 {
        return AreaKind::Open;
    }

    let can_settle = !hydrology.near_water
        && forest_density < 0.56
        && shape.ruggedness < 0.62
        && !matches!(
            biome,
            Biome::Wetland | Biome::EnchantedMarsh | Biome::Craglands | Biome::Lakeshore
        );
    if can_settle && settlement_seed.strength > 0.48 && settlement_pressure > 0.52 {
        return if settlement_seed.strength > 0.72
            && settlement_seed.roll < 0.34
            && climate.magic > 0.34
        {
            AreaKind::RuinedCity
        } else {
            AreaKind::RuinedVillage
        };
    }

    if area_seed.strength < 0.36 {
        return AreaKind::Open;
    }

    match biome {
        Biome::BroadleafForest | Biome::PineForest | Biome::Frostwood | Biome::CrystalGrove => {
            if area_seed.roll < 0.24 {
                AreaKind::AncientGrove
            } else if area_seed.roll < 0.44 {
                AreaKind::MushroomRing
            } else if area_seed.roll < 0.62 || climate.magic > 0.70 {
                AreaKind::CrystalField
            } else if area_seed.roll < 0.78 {
                AreaKind::StoneCircle
            } else {
                AreaKind::Open
            }
        }
        Biome::MushroomWood => {
            if area_seed.roll < 0.52 {
                AreaKind::MushroomRing
            } else if area_seed.roll < 0.72 {
                AreaKind::AncientGrove
            } else {
                AreaKind::CrystalField
            }
        }
        Biome::Wetland | Biome::EnchantedMarsh | Biome::Riverbank | Biome::Lakeshore => {
            if area_seed.roll < 0.30 {
                AreaKind::Moonwell
            } else if area_seed.roll < 0.54 {
                AreaKind::SunkenRuin
            } else if area_seed.roll < 0.72 {
                AreaKind::MushroomRing
            } else {
                AreaKind::Open
            }
        }
        Biome::Hills | Biome::Craglands => {
            if area_seed.roll < 0.28 {
                AreaKind::ObsidianCrags
            } else if area_seed.roll < 0.52 {
                AreaKind::CrystalField
            } else if area_seed.roll < 0.72 {
                AreaKind::SkyShrine
            } else {
                AreaKind::StoneCircle
            }
        }
        Biome::AshenWastes => {
            if area_seed.roll < 0.46 {
                AreaKind::ObsidianCrags
            } else if area_seed.roll < 0.70 {
                AreaKind::RuinedCity
            } else {
                AreaKind::SkyShrine
            }
        }
        Biome::Meadow | Biome::Clearing | Biome::SunlitPlain | Biome::RuinedCity => {
            if area_seed.roll < 0.26 {
                AreaKind::WildflowerPlain
            } else if area_seed.roll < 0.44 {
                AreaKind::StoneCircle
            } else if area_seed.roll < 0.58 {
                AreaKind::CrystalField
            } else if area_seed.roll < 0.70 {
                AreaKind::RuinedVillage
            } else {
                AreaKind::Open
            }
        }
    }
}

fn biome_for_area(base: Biome, area: AreaKind, climate: &ClimateStage) -> Biome {
    match area {
        AreaKind::RuinedCity => Biome::RuinedCity,
        AreaKind::CrystalField if climate.magic > 0.48 => Biome::CrystalGrove,
        AreaKind::MushroomRing if climate.moisture > 0.50 => Biome::MushroomWood,
        AreaKind::ObsidianCrags => Biome::Craglands,
        _ => base,
    }
}

fn classify_surface(
    shape: &WorldShapeStage,
    climate: &ClimateStage,
    hydrology: &HydrologyStage,
    biome: &BiomeStage,
) -> TerrainSurface {
    if hydrology.is_water {
        return if hydrology.is_lake {
            TerrainSurface::LakeWater
        } else {
            TerrainSurface::RiverWater
        };
    }

    if hydrology.near_water {
        return if climate.moisture > 0.62 {
            TerrainSurface::WetMud
        } else {
            TerrainSurface::ShoreSand
        };
    }

    match biome.area {
        AreaKind::RuinedVillage | AreaKind::RuinedCity | AreaKind::SunkenRuin => {
            return TerrainSurface::AncientPaving;
        }
        AreaKind::CrystalField | AreaKind::SkyShrine => return TerrainSurface::CrystalMoss,
        AreaKind::MushroomRing => return TerrainSurface::MushroomLoam,
        AreaKind::ObsidianCrags => return TerrainSurface::AshSoil,
        AreaKind::WildflowerPlain => return TerrainSurface::SunGrass,
        AreaKind::Moonwell => return TerrainSurface::WetMud,
        AreaKind::AncientGrove | AreaKind::StoneCircle | AreaKind::Open => {}
    }

    match biome.biome {
        Biome::BroadleafForest => TerrainSurface::ForestFloor,
        Biome::PineForest => TerrainSurface::PineNeedles,
        Biome::Frostwood => TerrainSurface::FrostGrass,
        Biome::CrystalGrove => TerrainSurface::CrystalMoss,
        Biome::MushroomWood => TerrainSurface::MushroomLoam,
        Biome::Wetland | Biome::EnchantedMarsh => TerrainSurface::WetMud,
        Biome::Hills | Biome::Craglands => TerrainSurface::HillStone,
        Biome::AshenWastes => TerrainSurface::AshSoil,
        Biome::SunlitPlain => TerrainSurface::SunGrass,
        Biome::RuinedCity => TerrainSurface::AncientPaving,
        Biome::Clearing => TerrainSurface::ClearingGrass,
        Biome::Riverbank | Biome::Lakeshore => TerrainSurface::ShoreSand,
        Biome::Meadow => {
            if shape.elevation > 0.36 {
                TerrainSurface::HillStone
            } else if biome.clearing_strength > 0.66 || climate.moisture < 0.35 {
                TerrainSurface::ClearingGrass
            } else {
                TerrainSurface::MeadowGrass
            }
        }
    }
}

fn area_feature_kind(tile: &GeneratedTile, roll: f32) -> Option<FeatureKind> {
    let intensity = tile.area_strength.clamp(0.0, 1.0);

    match tile.area {
        AreaKind::CrystalField => {
            if roll < 0.40 * intensity {
                Some(FeatureKind::CrystalCluster)
            } else if roll < 0.50 * intensity {
                Some(FeatureKind::StandingStone)
            } else if roll < 0.60 * intensity {
                Some(FeatureKind::FlowerPatch)
            } else {
                None
            }
        }
        AreaKind::MushroomRing => {
            if roll < 0.44 * intensity {
                Some(FeatureKind::GiantMushroom)
            } else if roll < 0.58 * intensity {
                Some(FeatureKind::Shrub)
            } else if roll < 0.66 * intensity {
                Some(FeatureKind::Log)
            } else {
                None
            }
        }
        AreaKind::AncientGrove => {
            if roll < 0.30 * intensity {
                Some(
                    if tile.biome == Biome::PineForest || tile.biome == Biome::Frostwood {
                        FeatureKind::PineTree
                    } else {
                        FeatureKind::Tree
                    },
                )
            } else if roll < 0.43 * intensity {
                Some(FeatureKind::Log)
            } else if roll < 0.54 * intensity {
                Some(FeatureKind::StandingStone)
            } else {
                None
            }
        }
        AreaKind::WildflowerPlain => {
            if roll < 0.42 * intensity {
                Some(FeatureKind::FlowerPatch)
            } else if roll < 0.52 * intensity {
                Some(FeatureKind::Shrub)
            } else {
                None
            }
        }
        AreaKind::Moonwell | AreaKind::SunkenRuin => {
            if roll < 0.30 * intensity {
                Some(FeatureKind::Reeds)
            } else if roll < 0.42 * intensity {
                Some(FeatureKind::StandingStone)
            } else if roll < 0.52 * intensity {
                Some(FeatureKind::CrystalCluster)
            } else {
                None
            }
        }
        AreaKind::StoneCircle => {
            if roll < 0.38 * intensity {
                Some(FeatureKind::StandingStone)
            } else if roll < 0.46 * intensity {
                Some(FeatureKind::FlowerPatch)
            } else {
                None
            }
        }
        AreaKind::ObsidianCrags => {
            if roll < 0.36 * intensity {
                Some(FeatureKind::Rock)
            } else if roll < 0.48 * intensity {
                Some(FeatureKind::CrystalCluster)
            } else if roll < 0.56 * intensity {
                Some(FeatureKind::Obelisk)
            } else {
                None
            }
        }
        AreaKind::SkyShrine => {
            if roll < 0.28 * intensity {
                Some(FeatureKind::StandingStone)
            } else if roll < 0.38 * intensity {
                Some(FeatureKind::Obelisk)
            } else if roll < 0.50 * intensity {
                Some(FeatureKind::CrystalCluster)
            } else {
                None
            }
        }
        AreaKind::RuinedVillage | AreaKind::RuinedCity => {
            if roll < 0.22 * intensity {
                Some(FeatureKind::RuinedWall)
            } else if roll < 0.34 * intensity {
                Some(FeatureKind::AncientPillar)
            } else if roll < 0.44 * intensity {
                Some(FeatureKind::Shrub)
            } else {
                None
            }
        }
        AreaKind::Open => None,
    }
}

fn biome_feature_kind(tile: &GeneratedTile, roll: f32) -> Option<FeatureKind> {
    match tile.biome {
        Biome::BroadleafForest => {
            if roll < 0.52 * tile.forest_density {
                Some(FeatureKind::Tree)
            } else if roll < 0.62 {
                Some(FeatureKind::Shrub)
            } else if roll < 0.69 {
                Some(FeatureKind::Log)
            } else {
                None
            }
        }
        Biome::PineForest | Biome::Frostwood => {
            if roll < 0.56 * tile.forest_density {
                Some(FeatureKind::PineTree)
            } else if roll < 0.64 {
                Some(FeatureKind::Rock)
            } else if roll < 0.71 {
                Some(FeatureKind::Log)
            } else if tile.biome == Biome::Frostwood && roll < 0.76 {
                Some(FeatureKind::CrystalCluster)
            } else {
                None
            }
        }
        Biome::CrystalGrove => {
            if roll < 0.30 {
                Some(FeatureKind::CrystalCluster)
            } else if roll < 0.50 * tile.forest_density {
                Some(FeatureKind::Tree)
            } else if roll < 0.60 {
                Some(FeatureKind::FlowerPatch)
            } else {
                None
            }
        }
        Biome::MushroomWood => {
            if roll < 0.34 {
                Some(FeatureKind::GiantMushroom)
            } else if roll < 0.50 * tile.forest_density {
                Some(FeatureKind::Tree)
            } else if roll < 0.62 {
                Some(FeatureKind::Log)
            } else {
                None
            }
        }
        Biome::Wetland | Biome::EnchantedMarsh => {
            if roll < 0.30 {
                Some(FeatureKind::Reeds)
            } else if roll < 0.43 {
                Some(FeatureKind::Shrub)
            } else if roll < 0.50 {
                Some(FeatureKind::Tree)
            } else if tile.biome == Biome::EnchantedMarsh && roll < 0.58 {
                Some(FeatureKind::CrystalCluster)
            } else {
                None
            }
        }
        Biome::Riverbank | Biome::Lakeshore => {
            if roll < 0.24 {
                Some(FeatureKind::Reeds)
            } else if roll < 0.34 {
                Some(FeatureKind::Rock)
            } else if roll < 0.44 {
                Some(FeatureKind::Shrub)
            } else {
                None
            }
        }
        Biome::Hills | Biome::Craglands => {
            if roll < 0.26 {
                Some(FeatureKind::Rock)
            } else if roll < 0.36 {
                Some(FeatureKind::Shrub)
            } else if roll < 0.42 {
                Some(FeatureKind::PineTree)
            } else if tile.biome == Biome::Craglands && roll < 0.50 {
                Some(FeatureKind::CrystalCluster)
            } else {
                None
            }
        }
        Biome::AshenWastes => {
            if roll < 0.30 {
                Some(FeatureKind::Rock)
            } else if roll < 0.40 {
                Some(FeatureKind::CrystalCluster)
            } else if roll < 0.48 {
                Some(FeatureKind::StandingStone)
            } else {
                None
            }
        }
        Biome::Clearing => {
            if roll < 0.30 {
                Some(FeatureKind::FlowerPatch)
            } else if roll < 0.40 {
                Some(FeatureKind::Shrub)
            } else {
                None
            }
        }
        Biome::SunlitPlain | Biome::Meadow => {
            if roll < 0.20 {
                Some(FeatureKind::FlowerPatch)
            } else if roll < 0.30 {
                Some(FeatureKind::Shrub)
            } else if roll < 0.35 {
                Some(FeatureKind::Tree)
            } else {
                None
            }
        }
        Biome::RuinedCity => {
            if roll < 0.18 {
                Some(FeatureKind::Shrub)
            } else if roll < 0.30 {
                Some(FeatureKind::RuinedWall)
            } else if roll < 0.40 {
                Some(FeatureKind::AncientPillar)
            } else {
                None
            }
        }
    }
}

fn starter_features(tile: &GeneratedTile, seed: WorldSeed) -> Vec<GeneratedFeature> {
    if tile.coords == IVec2::ZERO {
        return Vec::new();
    }

    let roll = unit_01(tile_hash(tile.coords, seed, 8_000));
    if roll > 0.20 {
        return Vec::new();
    }

    vec![GeneratedFeature {
        kind: FeatureKind::FlowerPatch,
        position: tile.center
            + Vec2::new(
                unit_range(tile_hash(tile.coords, seed, 8_001)) * TILE_SIZE * 0.24,
                unit_range(tile_hash(tile.coords, seed, 8_002)) * TILE_SIZE * 0.24,
            ),
        rotation: 0.0,
        scale: 0.85 + unit_01(tile_hash(tile.coords, seed, 8_003)) * 0.35,
    }]
}

fn candidate_has_spacing(
    coords: IVec2,
    seed: WorldSeed,
    slot: u8,
    position: Vec2,
    minimum_distance: f32,
) -> bool {
    let priority = tile_hash(coords, seed, 4_000 + slot as u64);
    let minimum_distance_squared = minimum_distance * minimum_distance;

    for y in -1..=1 {
        for x in -1..=1 {
            let neighbor = coords + IVec2::new(x, y);
            for neighbor_slot in 0..FEATURE_CANDIDATES_PER_TILE {
                if neighbor == coords && neighbor_slot == slot {
                    continue;
                }

                let neighbor_priority = tile_hash(neighbor, seed, 4_000 + neighbor_slot as u64);
                if neighbor_priority >= priority {
                    continue;
                }

                let neighbor_position = candidate_position(neighbor, seed, neighbor_slot);
                if position.distance_squared(neighbor_position) < minimum_distance_squared {
                    return false;
                }
            }
        }
    }

    true
}

fn candidate_position(coords: IVec2, seed: WorldSeed, slot: u8) -> Vec2 {
    tile_center(coords)
        + Vec2::new(
            unit_range(tile_hash(coords, seed, 4_100 + slot as u64)) * TILE_SIZE * 0.43,
            unit_range(tile_hash(coords, seed, 4_200 + slot as u64)) * TILE_SIZE * 0.43,
        )
}

fn tile_center(coords: IVec2) -> Vec2 {
    coords.as_vec2() * TILE_SIZE
}

fn starter_safety(position: Vec2) -> f32 {
    1.0 - smoothstep(STARTER_SAFE_RADIUS, STARTER_BLEND_RADIUS, position.length())
}

fn smoothstep(edge0: f32, edge1: f32, value: f32) -> f32 {
    let x = ((value - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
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

fn seed_u32(seed: WorldSeed, salt: u64) -> u32 {
    (splitmix64(seed.0 ^ salt.wrapping_mul(0xA076_1D64_78BD_642F)) & 0xffff_ffff) as u32
}

fn tile_hash(coords: IVec2, seed: WorldSeed, salt: u64) -> u64 {
    splitmix64(
        seed.0
            ^ salt.wrapping_mul(0xA076_1D64_78BD_642F)
            ^ ((coords.x as u64) << 32)
            ^ (coords.y as u32 as u64).wrapping_mul(0x9E37_79B9),
    )
}

fn unit_01(hash: u64) -> f32 {
    (hash as f64 / u64::MAX as f64) as f32
}

fn unit_range(hash: u64) -> f32 {
    unit_01(hash) * 2.0 - 1.0
}

fn splitmix64(mut value: u64) -> u64 {
    value = value.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut mixed = value;
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    mixed ^ (mixed >> 31)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn starter_area_is_open_land() {
        let generator = WorldGenerator::new(WorldSeed::default());

        for y in -2..=2 {
            for x in -2..=2 {
                let tile = generator.sample_tile(IVec2::new(x, y));
                assert!(!tile.is_water);
                assert!(matches!(tile.biome, Biome::Clearing | Biome::Meadow));
            }
        }
    }

    #[test]
    fn sampling_is_deterministic() {
        let generator = WorldGenerator::new(WorldSeed::default());
        let a = generator.sample_tile(IVec2::new(-34, 97));
        let b = generator.sample_tile(IVec2::new(-34, 97));

        assert_eq!(a.biome, b.biome);
        assert_eq!(a.area, b.area);
        assert_eq!(a.surface, b.surface);
        assert_eq!(a.variant, b.variant);
        assert_eq!(
            generator.features_for_tile(&a).len(),
            generator.features_for_tile(&b).len()
        );
    }

    #[test]
    fn generated_world_has_varied_local_area_types() {
        let generator = WorldGenerator::new(WorldSeed::default());
        let mut areas = HashSet::new();
        let mut biomes = HashSet::new();

        for y in -48..=48 {
            for x in -48..=48 {
                let tile = generator.sample_tile(IVec2::new(x, y));
                areas.insert(tile.area);
                biomes.insert(tile.biome);
            }
        }

        assert!(
            areas.len() >= 6,
            "expected varied area types, got {areas:?}"
        );
        assert!(biomes.len() >= 8, "expected varied biomes, got {biomes:?}");
    }

    #[test]
    fn water_coverage_stays_walkable() {
        let generator = WorldGenerator::new(WorldSeed::default());
        let mut water_tiles = 0;
        let mut total_tiles = 0;

        for y in -40..=40 {
            for x in -40..=40 {
                total_tiles += 1;
                if generator.sample_tile(IVec2::new(x, y)).is_water {
                    water_tiles += 1;
                }
            }
        }

        let water_ratio = water_tiles as f32 / total_tiles as f32;
        assert!(water_ratio < 0.18, "water ratio was {water_ratio}");
    }

    #[test]
    fn enemy_nests_are_deterministic() {
        let generator = WorldGenerator::new(WorldSeed::default());
        let a = generator.enemy_nest_for_sector(IVec2::new(4, -3));
        let b = generator.enemy_nest_for_sector(IVec2::new(4, -3));

        assert_eq!(a.map(|nest| nest.kind), b.map(|nest| nest.kind));
        assert_eq!(a.map(|nest| nest.sector), b.map(|nest| nest.sector));
        assert_eq!(a.map(|nest| nest.position), b.map(|nest| nest.position));
    }

    #[test]
    fn enemy_nests_stay_out_of_starter_area_and_water() {
        let generator = WorldGenerator::new(WorldSeed::default());

        for y in -8..=8 {
            for x in -8..=8 {
                let Some(nest) = generator.enemy_nest_for_sector(IVec2::new(x, y)) else {
                    continue;
                };
                let tile = generator.sample_tile(world_to_tile(nest.position));
                assert!(nest.position.length() >= ENEMY_NEST_SAFE_RADIUS);
                assert!(!tile.is_water);
            }
        }
    }
}
