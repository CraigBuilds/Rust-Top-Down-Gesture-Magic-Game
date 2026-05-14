use bevy::prelude::*;

pub const SKY: Color = Color::srgb(0.72, 0.86, 0.98);
pub const PLAYER: Color = Color::srgb(0.95, 0.28, 0.18);
pub const JOYSTICK_BASE: Color = Color::srgba(0.05, 0.08, 0.12, 0.22);
pub const JOYSTICK_KNOB: Color = Color::srgba(0.95, 0.98, 1.0, 0.72);
pub const TREE_CANOPY: Color = Color::srgb(0.18, 0.55, 0.24);
pub const ROCK: Color = Color::srgb(0.50, 0.56, 0.58);
pub const LOG: Color = Color::srgb(0.48, 0.28, 0.13);
pub const CABIN: Color = Color::srgb(0.58, 0.34, 0.18);
pub const CABIN_DOOR: Color = Color::srgb(0.24, 0.13, 0.08);
pub const STONE_WALL: Color = Color::srgb(0.45, 0.48, 0.50);
pub const SHRUB: Color = Color::srgb(0.30, 0.62, 0.28);
pub const ENEMY: Color = Color::srgb(0.30, 0.18, 0.56);
pub const ENEMY_EYE: Color = Color::srgb(0.98, 0.95, 0.72);
pub const ENEMY_SKITTER: Color = Color::srgb(0.20, 0.58, 0.34);
pub const ENEMY_BRUTE: Color = Color::srgb(0.78, 0.30, 0.16);
pub const ENEMY_WISP: Color = Color::srgb(0.22, 0.58, 0.86);
pub const ENEMY_PROJECTILE: Color = Color::srgba(0.54, 0.78, 1.0, 0.92);
pub const ENEMY_NEST: Color = Color::srgb(0.32, 0.20, 0.30);
pub const AIM_MODE: Color = Color::srgba(0.25, 0.88, 1.0, 0.42);
pub const AUTO_MAGIC: Color = Color::srgba(0.30, 0.92, 1.0, 0.92);
pub const POWER_MAGIC: Color = Color::srgba(1.0, 0.52, 0.18, 0.96);
pub const SPELL_MAGIC: Color = Color::srgba(0.70, 0.34, 1.0, 0.88);
pub const EXPERIENCE: Color = Color::srgba(0.78, 1.0, 0.32, 0.94);
pub const PINE_CANOPY: Color = Color::srgb(0.10, 0.38, 0.27);
pub const REEDS: Color = Color::srgb(0.45, 0.58, 0.24);
pub const FLOWERS: Color = Color::srgb(0.98, 0.74, 0.30);
pub const CRYSTAL: Color = Color::srgb(0.36, 0.82, 0.94);
pub const GIANT_MUSHROOM: Color = Color::srgb(0.74, 0.28, 0.54);
pub const STANDING_STONE: Color = Color::srgb(0.52, 0.55, 0.58);
pub const OBELISK: Color = Color::srgb(0.28, 0.24, 0.42);
pub const ANCIENT_PILLAR: Color = Color::srgb(0.60, 0.58, 0.52);
pub const WATCHTOWER: Color = Color::srgb(0.40, 0.32, 0.28);
pub const MARKET_STALL: Color = Color::srgb(0.72, 0.42, 0.22);

pub fn gesture_trail(alpha: f32) -> Color {
    Color::srgba(1.0, 0.82, 0.18, alpha)
}

pub fn gesture_announcement(alpha: f32) -> Color {
    Color::srgba(1.0, 0.96, 0.72, alpha)
}

pub fn meadow_grass_variants() -> [Color; 4] {
    [
        Color::srgb(0.42, 0.72, 0.34),
        Color::srgb(0.37, 0.66, 0.31),
        Color::srgb(0.50, 0.76, 0.38),
        Color::srgb(0.45, 0.70, 0.32),
    ]
}

pub fn clearing_grass_variants() -> [Color; 4] {
    [
        Color::srgb(0.58, 0.78, 0.38),
        Color::srgb(0.64, 0.78, 0.43),
        Color::srgb(0.52, 0.72, 0.36),
        Color::srgb(0.68, 0.74, 0.42),
    ]
}

pub fn forest_floor_variants() -> [Color; 4] {
    [
        Color::srgb(0.25, 0.47, 0.24),
        Color::srgb(0.21, 0.40, 0.22),
        Color::srgb(0.29, 0.50, 0.25),
        Color::srgb(0.30, 0.42, 0.22),
    ]
}

pub fn pine_needle_variants() -> [Color; 4] {
    [
        Color::srgb(0.17, 0.35, 0.28),
        Color::srgb(0.13, 0.30, 0.25),
        Color::srgb(0.20, 0.39, 0.30),
        Color::srgb(0.18, 0.33, 0.24),
    ]
}

pub fn wet_mud_variants() -> [Color; 4] {
    [
        Color::srgb(0.31, 0.36, 0.25),
        Color::srgb(0.25, 0.31, 0.23),
        Color::srgb(0.36, 0.42, 0.28),
        Color::srgb(0.29, 0.35, 0.27),
    ]
}

pub fn hill_stone_variants() -> [Color; 4] {
    [
        Color::srgb(0.49, 0.54, 0.48),
        Color::srgb(0.43, 0.49, 0.45),
        Color::srgb(0.55, 0.58, 0.50),
        Color::srgb(0.46, 0.51, 0.50),
    ]
}

pub fn shore_sand_variants() -> [Color; 4] {
    [
        Color::srgb(0.72, 0.66, 0.45),
        Color::srgb(0.66, 0.60, 0.40),
        Color::srgb(0.76, 0.70, 0.50),
        Color::srgb(0.68, 0.64, 0.47),
    ]
}

pub fn river_water_variants() -> [Color; 4] {
    [
        Color::srgb(0.24, 0.55, 0.68),
        Color::srgb(0.20, 0.49, 0.64),
        Color::srgb(0.30, 0.62, 0.72),
        Color::srgb(0.23, 0.53, 0.72),
    ]
}

pub fn lake_water_variants() -> [Color; 4] {
    [
        Color::srgb(0.22, 0.48, 0.70),
        Color::srgb(0.18, 0.42, 0.62),
        Color::srgb(0.27, 0.54, 0.76),
        Color::srgb(0.20, 0.46, 0.67),
    ]
}

pub fn crystal_moss_variants() -> [Color; 4] {
    [
        Color::srgb(0.35, 0.62, 0.62),
        Color::srgb(0.30, 0.55, 0.58),
        Color::srgb(0.42, 0.68, 0.65),
        Color::srgb(0.38, 0.58, 0.68),
    ]
}

pub fn mushroom_loam_variants() -> [Color; 4] {
    [
        Color::srgb(0.34, 0.30, 0.34),
        Color::srgb(0.29, 0.25, 0.30),
        Color::srgb(0.42, 0.32, 0.38),
        Color::srgb(0.36, 0.28, 0.31),
    ]
}

pub fn frost_grass_variants() -> [Color; 4] {
    [
        Color::srgb(0.52, 0.68, 0.66),
        Color::srgb(0.47, 0.62, 0.62),
        Color::srgb(0.58, 0.72, 0.70),
        Color::srgb(0.50, 0.64, 0.70),
    ]
}

pub fn ash_soil_variants() -> [Color; 4] {
    [
        Color::srgb(0.36, 0.34, 0.31),
        Color::srgb(0.30, 0.29, 0.28),
        Color::srgb(0.42, 0.39, 0.34),
        Color::srgb(0.34, 0.32, 0.36),
    ]
}

pub fn sun_grass_variants() -> [Color; 4] {
    [
        Color::srgb(0.66, 0.72, 0.34),
        Color::srgb(0.58, 0.66, 0.30),
        Color::srgb(0.74, 0.76, 0.40),
        Color::srgb(0.62, 0.70, 0.36),
    ]
}

pub fn ancient_paving_variants() -> [Color; 4] {
    [
        Color::srgb(0.48, 0.48, 0.43),
        Color::srgb(0.42, 0.42, 0.39),
        Color::srgb(0.54, 0.52, 0.46),
        Color::srgb(0.46, 0.44, 0.41),
    ]
}
