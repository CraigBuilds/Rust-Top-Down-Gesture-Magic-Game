use bevy::prelude::*;

use crate::world::generation::EnemyNestKind;

pub(super) const ENEMY_Z: f32 = 18.0;
pub(super) const ENEMY_RADIUS: f32 = 18.0;
pub(super) const ENEMY_SEPARATION_RADIUS: f32 = 86.0;
pub(super) const ENEMY_PERSONAL_SPACE: f32 = 72.0;
pub(super) const HEALTH_BAR_WIDTH: f32 = 42.0;
pub(super) const HEALTH_BAR_HEIGHT: f32 = 6.0;
pub(super) const HEALTH_BAR_OFFSET_Y: f32 = 30.0;
pub(super) const HEALTH_BAR_Z: f32 = 55.0;
pub(super) const ENEMY_PROJECTILE_Z: f32 = 44.0;

#[derive(Component)]
#[require(
    Transform = Transform::from_xyz(0.0, 0.0, ENEMY_Z),
    Visibility,
    Mesh2d,
    MeshMaterial2d<ColorMaterial>
)]
pub(crate) struct Enemy;

#[derive(Component, Debug, Copy, Clone)]
pub(crate) struct EnemyProfile {
    kind: EnemyKind,
}

impl EnemyProfile {
    pub(crate) const fn new(kind: EnemyKind) -> Self {
        Self { kind }
    }

    pub(crate) const fn xp_reward(self) -> u32 {
        self.kind.xp_reward()
    }
}

#[derive(Component, Debug, Copy, Clone)]
pub(crate) struct EnemyHealth {
    pub current: f32,
    max: f32,
}

impl EnemyHealth {
    pub(crate) const fn new(max: f32) -> Self {
        Self { current: max, max }
    }

    pub(crate) fn apply_damage(&mut self, damage: f32) {
        self.current = (self.current - damage).max(0.0);
    }

    pub(crate) fn is_empty(self) -> bool {
        self.current <= 0.0
    }

    pub(super) fn ratio(self) -> f32 {
        if self.max <= f32::EPSILON {
            0.0
        } else {
            (self.current / self.max).clamp(0.0, 1.0)
        }
    }
}

#[derive(Component, Debug, Copy, Clone)]
pub(crate) struct EnemyMovement {
    pub speed: f32,
}

#[derive(Component, Debug, Copy, Clone)]
pub(crate) struct EnemyLeash {
    pub center: Vec2,
    pub radius: f32,
}

impl EnemyLeash {
    pub(crate) const fn new(center: Vec2, radius: f32) -> Self {
        Self { center, radius }
    }
}

#[derive(Component, Debug, Copy, Clone)]
pub(crate) struct EnemyBrain {
    pub(crate) kind: EnemyKind,
    pub(crate) mode: EnemyMode,
    pub(crate) mode_timer: f32,
    pub(crate) orbit_direction: f32,
    pub(crate) phase: f32,
    pub(crate) preferred_range: f32,
}

impl EnemyBrain {
    pub(crate) fn new(kind: EnemyKind, index: usize) -> Self {
        Self {
            kind,
            mode: EnemyMode::Advance,
            mode_timer: 0.45 + index as f32 * 0.17,
            orbit_direction: if index % 2 == 0 { 1.0 } else { -1.0 },
            phase: index as f32 * 1.7,
            preferred_range: kind.preferred_range(),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub(crate) enum EnemyKind {
    Gloomling,
    Skitter,
    EmberBrute,
    MireWisp,
}

impl EnemyKind {
    pub(crate) const fn max_health(self) -> f32 {
        match self {
            Self::Gloomling => 60.0,
            Self::Skitter => 38.0,
            Self::EmberBrute => 118.0,
            Self::MireWisp => 48.0,
        }
    }

    pub(crate) const fn movement_speed(self) -> f32 {
        match self {
            Self::Gloomling => 88.0,
            Self::Skitter => 142.0,
            Self::EmberBrute => 112.0,
            Self::MireWisp => 96.0,
        }
    }

    const fn xp_reward(self) -> u32 {
        match self {
            Self::Gloomling => 8,
            Self::Skitter => 10,
            Self::EmberBrute => 22,
            Self::MireWisp => 14,
        }
    }

    pub(crate) const fn preferred_range(self) -> f32 {
        match self {
            Self::Gloomling => 148.0,
            Self::Skitter => 218.0,
            Self::EmberBrute => 190.0,
            Self::MireWisp => 310.0,
        }
    }

    pub(crate) const fn has_ranged_attack(self) -> bool {
        matches!(self, Self::MireWisp)
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) enum EnemyMode {
    Advance,
    Orbit,
    Retreat,
    WindUp,
    Charge,
}

pub(super) const FOREST_NEST_GROUP: &[EnemyKind] = &[
    EnemyKind::Gloomling,
    EnemyKind::Skitter,
    EnemyKind::Skitter,
    EnemyKind::MireWisp,
];
pub(super) const RUIN_NEST_GROUP: &[EnemyKind] = &[
    EnemyKind::Gloomling,
    EnemyKind::EmberBrute,
    EnemyKind::MireWisp,
    EnemyKind::Skitter,
];
pub(super) const WETLAND_NEST_GROUP: &[EnemyKind] = &[
    EnemyKind::MireWisp,
    EnemyKind::Gloomling,
    EnemyKind::Skitter,
    EnemyKind::MireWisp,
];
pub(super) const HILL_NEST_GROUP: &[EnemyKind] = &[
    EnemyKind::EmberBrute,
    EnemyKind::Skitter,
    EnemyKind::Gloomling,
    EnemyKind::MireWisp,
];

pub(super) fn enemy_group_for_nest(kind: EnemyNestKind) -> &'static [EnemyKind] {
    match kind {
        EnemyNestKind::Forest => FOREST_NEST_GROUP,
        EnemyNestKind::Ruin => RUIN_NEST_GROUP,
        EnemyNestKind::Wetland => WETLAND_NEST_GROUP,
        EnemyNestKind::Hill => HILL_NEST_GROUP,
    }
}

#[derive(Component, Debug, Copy, Clone)]
pub(super) struct EnemyRangedAttack {
    pub cooldown_remaining: f32,
    pub cooldown_secs: f32,
    pub range: f32,
    pub projectile_speed: f32,
    pub damage: f32,
}

impl EnemyRangedAttack {
    pub(super) fn mire_wisp(index: usize) -> Self {
        Self {
            cooldown_remaining: 0.8 + index as f32 * 0.18,
            cooldown_secs: 2.35,
            range: 440.0,
            projectile_speed: 320.0,
            damage: 7.0,
        }
    }
}

#[derive(Component)]
#[require(Transform, Visibility, Mesh2d, MeshMaterial2d<ColorMaterial>)]
pub(super) struct EnemyProjectile {
    pub velocity: Vec2,
    pub damage: f32,
    pub hit_radius: f32,
    pub lifetime_secs: f32,
    pub age_secs: f32,
}

#[derive(Component)]
#[require(Transform, Visibility, Mesh2d, MeshMaterial2d<ColorMaterial>)]
pub(super) struct EnemyNestMarker {
    pub _sector: IVec2,
    pub _kind: EnemyNestKind,
}

#[derive(Component)]
#[require(Transform, Visibility, Mesh2d, MeshMaterial2d<ColorMaterial>)]
pub(super) struct EnemyEye;

#[derive(Component)]
#[require(Transform, Visibility, Mesh2d, MeshMaterial2d<ColorMaterial>)]
pub(super) struct EnemyHealthBarTrack {
    pub owner: Entity,
}

#[derive(Component)]
#[require(Transform, Visibility, Mesh2d, MeshMaterial2d<ColorMaterial>)]
pub(super) struct EnemyHealthBarFill {
    pub owner: Entity,
}
