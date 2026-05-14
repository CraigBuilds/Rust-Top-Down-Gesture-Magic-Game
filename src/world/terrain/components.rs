use avian2d::prelude::*;
use bevy::prelude::*;

use crate::world::generation::{Biome, TILE_SIZE};

pub(super) const WATER_COLLIDER_SIZE: f32 = TILE_SIZE * 0.96;
pub(super) const TREE_RADIUS: f32 = 34.0;
pub(super) const TREE_COLLIDER_RADIUS: f32 = 27.0;
pub(super) const PINE_RADIUS: f32 = 38.0;
pub(super) const PINE_COLLIDER_RADIUS: f32 = 25.0;
pub(super) const ROCK_RADIUS: f32 = 24.0;
pub(super) const ROCK_COLLIDER_RADIUS: f32 = 22.0;
pub(super) const LOG_RADIUS: f32 = 13.0;
pub(super) const LOG_LENGTH: f32 = 58.0;
pub(super) const SHRUB_RADIUS: f32 = 22.0;
pub(super) const SHRUB_COLLIDER_RADIUS: f32 = 18.0;
pub(super) const REEDS_SIZE: Vec2 = Vec2::new(14.0, 42.0);
pub(super) const FLOWER_RADIUS: f32 = 13.0;
pub(super) const CABIN_SIZE: Vec2 = Vec2::new(88.0, 68.0);
pub(super) const CABIN_DOOR_SIZE: Vec2 = Vec2::new(22.0, 12.0);
pub(super) const STONE_WALL_SIZE: Vec2 = Vec2::new(78.0, 18.0);
pub(super) const CRYSTAL_RADIUS: f32 = 22.0;
pub(super) const CRYSTAL_COLLIDER_RADIUS: f32 = 17.0;
pub(super) const GIANT_MUSHROOM_RADIUS: f32 = 28.0;
pub(super) const GIANT_MUSHROOM_COLLIDER_RADIUS: f32 = 21.0;
pub(super) const STANDING_STONE_SIZE: Vec2 = Vec2::new(24.0, 70.0);
pub(super) const OBELISK_RADIUS: f32 = 34.0;
pub(super) const ANCIENT_PILLAR_SIZE: Vec2 = Vec2::new(34.0, 72.0);
pub(super) const WATCHTOWER_SIZE: Vec2 = Vec2::new(76.0, 76.0);
pub(super) const MARKET_STALL_SIZE: Vec2 = Vec2::new(82.0, 48.0);

#[derive(Component, Default)]
#[require(Transform, Visibility, Mesh2d, MeshMaterial2d<ColorMaterial>)]
pub(super) struct RenderedWorldObject;

#[derive(Component)]
pub(super) struct WorldChunkMember {
    pub(super) _chunk: IVec2,
}

#[derive(Component)]
#[require(RenderedWorldObject)]
pub(super) struct TerrainTile {
    pub(super) _coords: IVec2,
    pub(super) _biome: Biome,
}

#[derive(Component)]
#[require(
    RigidBody::Static,
    Collider = Collider::rectangle(WATER_COLLIDER_SIZE, WATER_COLLIDER_SIZE)
)]
pub(super) struct DeepWater;

#[derive(Component)]
#[require(
    RenderedWorldObject,
    RigidBody::Static,
    Collider = Collider::circle(TREE_COLLIDER_RADIUS)
)]
pub(super) struct Tree;

#[derive(Component)]
#[require(
    RenderedWorldObject,
    RigidBody::Static,
    Collider = Collider::circle(PINE_COLLIDER_RADIUS)
)]
pub(super) struct PineTree;

#[derive(Component)]
#[require(
    RenderedWorldObject,
    RigidBody::Static,
    Collider = Collider::circle(ROCK_COLLIDER_RADIUS)
)]
pub(super) struct Rock;

#[derive(Component)]
#[require(
    RenderedWorldObject,
    RigidBody::Static,
    Collider = Collider::capsule(LOG_RADIUS, LOG_LENGTH)
)]
pub(super) struct FallenLog;

#[derive(Component)]
#[require(
    RenderedWorldObject,
    RigidBody::Static,
    Collider = Collider::circle(SHRUB_COLLIDER_RADIUS)
)]
pub(super) struct Shrub;

#[derive(Component)]
#[require(RenderedWorldObject)]
pub(super) struct Reeds;

#[derive(Component)]
#[require(RenderedWorldObject)]
pub(super) struct FlowerPatch;

#[derive(Component)]
#[require(
    RenderedWorldObject,
    RigidBody::Static,
    Collider = Collider::rectangle(CABIN_SIZE.x, CABIN_SIZE.y)
)]
pub(super) struct Cabin;

#[derive(Component)]
#[require(RenderedWorldObject)]
pub(super) struct CabinDoor;

#[derive(Component)]
#[require(
    RenderedWorldObject,
    RigidBody::Static,
    Collider = Collider::rectangle(STONE_WALL_SIZE.x, STONE_WALL_SIZE.y)
)]
pub(super) struct StoneWall;

#[derive(Component)]
#[require(
    RenderedWorldObject,
    RigidBody::Static,
    Collider = Collider::circle(CRYSTAL_COLLIDER_RADIUS)
)]
pub(super) struct CrystalCluster;

#[derive(Component)]
#[require(
    RenderedWorldObject,
    RigidBody::Static,
    Collider = Collider::circle(GIANT_MUSHROOM_COLLIDER_RADIUS)
)]
pub(super) struct GiantMushroom;

#[derive(Component)]
#[require(
    RenderedWorldObject,
    RigidBody::Static,
    Collider = Collider::rectangle(STANDING_STONE_SIZE.x, STANDING_STONE_SIZE.y)
)]
pub(super) struct StandingStone;

#[derive(Component)]
#[require(
    RenderedWorldObject,
    RigidBody::Static,
    Collider = Collider::circle(OBELISK_RADIUS)
)]
pub(super) struct Obelisk;

#[derive(Component)]
#[require(
    RenderedWorldObject,
    RigidBody::Static,
    Collider = Collider::rectangle(ANCIENT_PILLAR_SIZE.x, ANCIENT_PILLAR_SIZE.y)
)]
pub(super) struct AncientPillar;

#[derive(Component)]
#[require(
    RenderedWorldObject,
    RigidBody::Static,
    Collider = Collider::rectangle(WATCHTOWER_SIZE.x, WATCHTOWER_SIZE.y)
)]
pub(super) struct Watchtower;

#[derive(Component)]
#[require(
    RenderedWorldObject,
    RigidBody::Static,
    Collider = Collider::rectangle(MARKET_STALL_SIZE.x, MARKET_STALL_SIZE.y)
)]
pub(super) struct MarketStall;
