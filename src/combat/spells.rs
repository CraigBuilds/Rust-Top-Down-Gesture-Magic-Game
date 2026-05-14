use bevy::prelude::*;

use crate::actors::enemies::Enemy;
use crate::actors::player::Player;
use crate::art::palette;
use crate::combat::projectiles::{
    AreaEffectSpec, BeamSpec, CombatAssets, FlamePatchSpec, MeteorSpec, OrbSpec, ProjectileMesh,
    ProjectileSpec, RepeaterSpec, RocketSpec, WardVisualSpec, nearest_enemy_position, rotate_vec2,
    spawn_area_effect, spawn_beam, spawn_flame_patch, spawn_meteor, spawn_orb, spawn_projectile,
    spawn_repeater, spawn_rocket, spawn_ward_effect,
};
use crate::combat::status_effects::{BurnSpec, PlayerStatusEffects, heal_hud};
use crate::effects::particles::ParticleBurst;
use crate::gestures::recognizers::{GestureDetected, GestureKind};
use crate::hud::HudState;

const TRI_LANCE_OFFSETS: &[f32] = &[-0.16, 0.0, 0.16];
const FAN_OFFSETS: &[f32] = &[-0.42, -0.21, 0.0, 0.21, 0.42];
const TWIN_ROCKET_OFFSETS: &[f32] = &[-0.20, 0.20];
const METEOR_OFFSETS: &[Vec2] = &[
    Vec2::new(0.0, 0.0),
    Vec2::new(74.0, 22.0),
    Vec2::new(-68.0, 36.0),
    Vec2::new(38.0, -70.0),
    Vec2::new(-46.0, -58.0),
];

const MAX_MANA: f32 = 100.0;
const MANA_REGEN_PER_SEC: f32 = 38.0;

#[derive(Resource, Debug, Copy, Clone)]
pub(crate) struct SpellMana {
    current: f32,
    max: f32,
    regen_per_sec: f32,
}

impl Default for SpellMana {
    fn default() -> Self {
        Self {
            current: MAX_MANA,
            max: MAX_MANA,
            regen_per_sec: MANA_REGEN_PER_SEC,
        }
    }
}

impl SpellMana {
    fn regenerate(&mut self, delta_secs: f32) {
        self.current = (self.current + self.regen_per_sec * delta_secs).min(self.max);
    }

    fn spend(&mut self, cost: f32) -> bool {
        if !self.can_afford(cost) {
            return false;
        }

        self.current = (self.current - cost.max(0.0)).max(0.0);
        true
    }

    fn can_afford(&self, cost: f32) -> bool {
        self.current + f32::EPSILON >= cost.max(0.0)
    }

    pub(crate) fn current(self) -> f32 {
        self.current
    }

    pub(crate) fn max(self) -> f32 {
        self.max
    }
}

pub(crate) fn cast_gesture_spells(
    time: Res<Time>,
    mut detected_gestures: MessageReader<GestureDetected>,
    mut mana: ResMut<SpellMana>,
    combat_assets: Option<Res<CombatAssets>>,
    player: Query<&Transform, With<Player>>,
    enemies: Query<&Transform, (With<Enemy>, Without<Player>)>,
    mut hud: ResMut<HudState>,
    mut player_status: ResMut<PlayerStatusEffects>,
    mut commands: Commands,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut particle_bursts: MessageWriter<ParticleBurst>,
) {
    mana.regenerate(time.delta_secs());
    sync_mana_to_hud(&mana, &mut hud);

    let (Ok(player), Some(combat_assets)) = (player.single(), combat_assets) else {
        detected_gestures.clear();
        return;
    };

    let player_position = player.translation.truncate();
    for detected in detected_gestures.read() {
        let Some(definition) = SpellDefinition::for_gesture(detected.kind) else {
            continue;
        };

        if !mana.can_afford(definition.mana_cost) {
            info!(
                "Not enough mana for {} ({:.0}/{:.0})",
                definition.name,
                mana.current(),
                definition.mana_cost
            );
            continue;
        }

        let cast = cast_spell(
            &mut commands,
            &combat_assets,
            &mut materials,
            &mut particle_bursts,
            &mut hud,
            &mut player_status,
            player_position,
            &enemies,
            *detected,
            definition,
        );

        if cast && mana.spend(definition.mana_cost) {
            sync_mana_to_hud(&mana, &mut hud);
            info!(
                "Cast {} ({:?}, {:.0} mana)",
                definition.name, definition.tier, definition.mana_cost
            );
        }
    }
}

#[derive(Debug, Copy, Clone)]
struct SpellDefinition {
    name: &'static str,
    tier: SpellTier,
    mana_cost: f32,
    targeting: SpellTargeting,
    pattern: SpellPattern,
    particles: ParticleScale,
}

impl SpellDefinition {
    fn for_gesture(kind: GestureKind) -> Option<Self> {
        let definition = match kind {
            GestureKind::PrismBeam => Self {
                name: "Prism Beam",
                tier: SpellTier::Basic,
                mana_cost: 14.0,
                targeting: SpellTargeting::NearestEnemyOrDirection { range: 560.0 },
                pattern: SpellPattern::Beam(BeamSpec {
                    length: 340.0,
                    width: 36.0,
                    damage: 34.0,
                    lifetime_secs: 0.22,
                    color: Color::srgba(0.45, 0.95, 1.0, 0.88),
                }),
                particles: ParticleScale::Medium(Color::srgba(0.45, 0.95, 1.0, 0.88)),
            },
            GestureKind::FanKnives => Self {
                name: "Fan Knives",
                tier: SpellTier::Basic,
                mana_cost: 18.0,
                targeting: SpellTargeting::NearestEnemyOrDirection { range: 620.0 },
                pattern: SpellPattern::ProjectileSpread {
                    offsets: FAN_OFFSETS,
                    projectile: ProjectileSpec {
                        speed: 700.0,
                        damage: 16.0,
                        hit_radius: 11.0,
                        lifetime_secs: 1.08,
                        color: palette::POWER_MAGIC,
                        mesh: ProjectileMesh::Power,
                        pierces: 0,
                    },
                },
                particles: ParticleScale::Medium(palette::POWER_MAGIC),
            },
            GestureKind::MendingNova => Self {
                name: "Mending Nova",
                tier: SpellTier::Basic,
                mana_cost: 28.0,
                targeting: SpellTargeting::SelfCentered,
                pattern: SpellPattern::HealNova {
                    heal_amount: 18,
                    area: AreaEffectSpec {
                        radius: 170.0,
                        damage: 18.0,
                        lifetime_secs: 0.46,
                        color: Color::srgba(0.34, 1.0, 0.66, 0.82),
                    },
                },
                particles: ParticleScale::Medium(Color::srgba(0.34, 1.0, 0.66, 0.82)),
            },
            GestureKind::TriLance => Self {
                name: "Tri-Lance",
                tier: SpellTier::Advanced,
                mana_cost: 34.0,
                targeting: SpellTargeting::NearestEnemyOrDirection { range: 660.0 },
                pattern: SpellPattern::ProjectileSpread {
                    offsets: TRI_LANCE_OFFSETS,
                    projectile: ProjectileSpec {
                        speed: 760.0,
                        damage: 30.0,
                        hit_radius: 13.0,
                        lifetime_secs: 1.35,
                        color: palette::SPELL_MAGIC,
                        mesh: ProjectileMesh::Power,
                        pierces: 1,
                    },
                },
                particles: ParticleScale::Medium(palette::SPELL_MAGIC),
            },
            GestureKind::StormNeedler => Self {
                name: "Storm Needler",
                tier: SpellTier::Advanced,
                mana_cost: 40.0,
                targeting: SpellTargeting::NearestEnemyOrDirection { range: 690.0 },
                pattern: SpellPattern::Repeater(RepeaterSpec {
                    shots: 12,
                    interval_secs: 0.045,
                    spread_step: 0.055,
                    projectile: ProjectileSpec {
                        speed: 870.0,
                        damage: 9.0,
                        hit_radius: 8.0,
                        lifetime_secs: 1.04,
                        color: palette::AUTO_MAGIC,
                        mesh: ProjectileMesh::Auto,
                        pierces: 0,
                    },
                }),
                particles: ParticleScale::Large(palette::AUTO_MAGIC),
            },
            GestureKind::FlameWave => Self {
                name: "Flame Wave",
                tier: SpellTier::Advanced,
                mana_cost: 44.0,
                targeting: SpellTargeting::NearestEnemyOrDirection { range: 640.0 },
                pattern: SpellPattern::FlameWave {
                    patch_count: 6,
                    spacing: 74.0,
                    side_sway: 42.0,
                    patch: FlamePatchSpec {
                        radius: 58.0,
                        damage: 8.0,
                        lifetime_secs: 2.35,
                        tick_interval_secs: 0.48,
                        burn: BurnSpec {
                            damage_per_tick: 5.0,
                            tick_interval_secs: 0.55,
                            duration_secs: 2.4,
                            color: Color::srgba(1.0, 0.24, 0.06, 0.9),
                        },
                        color: Color::srgba(1.0, 0.34, 0.08, 0.82),
                    },
                },
                particles: ParticleScale::Large(Color::srgba(1.0, 0.34, 0.08, 0.82)),
            },
            GestureKind::HasteGlyph => Self {
                name: "Haste Glyph",
                tier: SpellTier::Advanced,
                mana_cost: 46.0,
                targeting: SpellTargeting::SelfCentered,
                pattern: SpellPattern::Haste {
                    duration_secs: 4.0,
                    speed_multiplier: 1.55,
                    damage_multiplier: 1.08,
                    visual: AreaEffectSpec {
                        radius: 118.0,
                        damage: 0.0,
                        lifetime_secs: 0.62,
                        color: Color::srgba(1.0, 0.92, 0.20, 0.82),
                    },
                },
                particles: ParticleScale::Medium(Color::srgba(1.0, 0.92, 0.20, 0.82)),
            },
            GestureKind::RunicWard => Self {
                name: "Runic Ward",
                tier: SpellTier::Advanced,
                mana_cost: 50.0,
                targeting: SpellTargeting::SelfCentered,
                pattern: SpellPattern::Ward {
                    duration_secs: 4.5,
                    damage_taken_multiplier: 0.55,
                    visual: WardVisualSpec {
                        radius: 126.0,
                        lifetime_secs: 4.5,
                        color: Color::srgba(0.36, 0.88, 1.0, 0.76),
                    },
                },
                particles: ParticleScale::Medium(Color::srgba(0.36, 0.88, 1.0, 0.76)),
            },
            GestureKind::TwinRockets => Self {
                name: "Twin Rockets",
                tier: SpellTier::Master,
                mana_cost: 58.0,
                targeting: SpellTargeting::NearestEnemyOrDirection { range: 760.0 },
                pattern: SpellPattern::Rockets {
                    offsets: TWIN_ROCKET_OFFSETS,
                    rocket: RocketSpec {
                        speed: 370.0,
                        turn_strength: 3.8,
                        damage: 54.0,
                        hit_radius: 13.0,
                        explosion_radius: 96.0,
                        lifetime_secs: 2.65,
                        color: Color::srgba(1.0, 0.55, 0.10, 0.95),
                    },
                },
                particles: ParticleScale::Large(Color::srgba(1.0, 0.55, 0.10, 0.95)),
            },
            GestureKind::SingularityOrb => Self {
                name: "Singularity Orb",
                tier: SpellTier::Master,
                mana_cost: 70.0,
                targeting: SpellTargeting::NearestEnemyOrDirection { range: 720.0 },
                pattern: SpellPattern::Orb(OrbSpec {
                    speed: 120.0,
                    radius: 112.0,
                    damage_per_tick: 18.0,
                    tick_interval_secs: 0.52,
                    lifetime_secs: 3.2,
                    color: palette::SPELL_MAGIC.with_alpha(0.82),
                }),
                particles: ParticleScale::Large(palette::SPELL_MAGIC.with_alpha(0.98)),
            },
            GestureKind::MeteorBloom => Self {
                name: "Meteor Bloom",
                tier: SpellTier::Master,
                mana_cost: 78.0,
                targeting: SpellTargeting::TargetPoint {
                    range: 820.0,
                    fallback_distance: 360.0,
                },
                pattern: SpellPattern::MeteorBloom(MeteorSpec {
                    radius: 82.0,
                    damage: 34.0,
                    delay_secs: 0.64,
                    color: Color::srgba(1.0, 0.30, 0.15, 0.88),
                }),
                particles: ParticleScale::Large(Color::srgba(1.0, 0.30, 0.15, 0.88)),
            },
        };

        Some(definition)
    }
}

#[derive(Debug, Copy, Clone)]
enum SpellTier {
    Basic,
    Advanced,
    Master,
}

#[derive(Debug, Copy, Clone)]
enum SpellTargeting {
    SelfCentered,
    NearestEnemyOrDirection { range: f32 },
    TargetPoint { range: f32, fallback_distance: f32 },
}

#[derive(Debug, Copy, Clone)]
enum SpellPattern {
    ProjectileSpread {
        offsets: &'static [f32],
        projectile: ProjectileSpec,
    },
    Beam(BeamSpec),
    Repeater(RepeaterSpec),
    HealNova {
        heal_amount: u32,
        area: AreaEffectSpec,
    },
    Haste {
        duration_secs: f32,
        speed_multiplier: f32,
        damage_multiplier: f32,
        visual: AreaEffectSpec,
    },
    Ward {
        duration_secs: f32,
        damage_taken_multiplier: f32,
        visual: WardVisualSpec,
    },
    FlameWave {
        patch_count: u8,
        spacing: f32,
        side_sway: f32,
        patch: FlamePatchSpec,
    },
    Rockets {
        offsets: &'static [f32],
        rocket: RocketSpec,
    },
    Orb(OrbSpec),
    MeteorBloom(MeteorSpec),
}

#[derive(Debug, Copy, Clone)]
enum ParticleScale {
    Medium(Color),
    Large(Color),
}

fn cast_spell(
    commands: &mut Commands,
    combat_assets: &CombatAssets,
    materials: &mut Assets<ColorMaterial>,
    particle_bursts: &mut MessageWriter<ParticleBurst>,
    hud: &mut HudState,
    player_status: &mut PlayerStatusEffects,
    player_position: Vec2,
    enemies: &Query<&Transform, (With<Enemy>, Without<Player>)>,
    detected: GestureDetected,
    definition: SpellDefinition,
) -> bool {
    match definition.pattern {
        SpellPattern::ProjectileSpread {
            offsets,
            projectile,
        } => {
            let direction = spell_direction(
                definition.targeting,
                detected.cast_direction,
                player_position,
                enemies,
            );
            emit_particles(particle_bursts, definition.particles, player_position);
            for offset in offsets {
                spawn_projectile(
                    commands,
                    combat_assets,
                    materials,
                    player_position,
                    rotate_vec2(direction, *offset),
                    projectile,
                );
            }
        }
        SpellPattern::Beam(beam) => {
            let direction = spell_direction(
                definition.targeting,
                detected.cast_direction,
                player_position,
                enemies,
            );
            emit_particles(particle_bursts, definition.particles, player_position);
            spawn_beam(
                commands,
                combat_assets,
                materials,
                player_position,
                direction,
                beam,
            );
        }
        SpellPattern::Repeater(repeater) => {
            let direction = spell_direction(
                definition.targeting,
                detected.cast_direction,
                player_position,
                enemies,
            );
            emit_particles(particle_bursts, definition.particles, player_position);
            spawn_repeater(commands, player_position, direction, repeater);
        }
        SpellPattern::HealNova { heal_amount, area } => {
            heal_hud(hud, heal_amount);
            spawn_area_effect(commands, combat_assets, materials, player_position, area);
            emit_particles(particle_bursts, definition.particles, player_position);
        }
        SpellPattern::Haste {
            duration_secs,
            speed_multiplier,
            damage_multiplier,
            visual,
        } => {
            player_status.apply_haste(duration_secs, speed_multiplier, damage_multiplier);
            spawn_area_effect(commands, combat_assets, materials, player_position, visual);
            emit_particles(particle_bursts, definition.particles, player_position);
        }
        SpellPattern::Ward {
            duration_secs,
            damage_taken_multiplier,
            visual,
        } => {
            player_status.apply_ward(duration_secs, damage_taken_multiplier);
            spawn_ward_effect(commands, combat_assets, materials, player_position, visual);
            emit_particles(particle_bursts, definition.particles, player_position);
        }
        SpellPattern::FlameWave {
            patch_count,
            spacing,
            side_sway,
            patch,
        } => {
            let direction = spell_direction(
                definition.targeting,
                detected.cast_direction,
                player_position,
                enemies,
            );
            let side = Vec2::new(-direction.y, direction.x);
            emit_particles(particle_bursts, definition.particles, player_position);
            for index in 0..patch_count {
                let forward = spacing * (index as f32 + 0.75);
                let sway = if index % 2 == 0 {
                    side_sway
                } else {
                    -side_sway
                };
                let center = player_position + direction * forward + side * sway;
                spawn_flame_patch(commands, combat_assets, materials, center, patch);
            }
        }
        SpellPattern::Rockets { offsets, rocket } => {
            let direction = spell_direction(
                definition.targeting,
                detected.cast_direction,
                player_position,
                enemies,
            );
            emit_particles(particle_bursts, definition.particles, player_position);
            for offset in offsets {
                spawn_rocket(
                    commands,
                    combat_assets,
                    materials,
                    player_position,
                    rotate_vec2(direction, *offset),
                    rocket,
                );
            }
        }
        SpellPattern::Orb(orb) => {
            let direction = spell_direction(
                definition.targeting,
                detected.cast_direction,
                player_position,
                enemies,
            );
            emit_particles(particle_bursts, definition.particles, player_position);
            spawn_orb(
                commands,
                combat_assets,
                materials,
                player_position + direction * 54.0,
                direction,
                orb,
            );
        }
        SpellPattern::MeteorBloom(meteor) => {
            let target = spell_target_position(
                definition.targeting,
                detected.cast_direction,
                player_position,
                enemies,
            );
            emit_particles(particle_bursts, definition.particles, player_position);
            for offset in METEOR_OFFSETS {
                spawn_meteor(commands, combat_assets, materials, target + *offset, meteor);
            }
        }
    }

    true
}

fn spell_direction(
    targeting: SpellTargeting,
    fallback_direction: Option<Vec2>,
    player_position: Vec2,
    enemies: &Query<&Transform, (With<Enemy>, Without<Player>)>,
) -> Vec2 {
    match targeting {
        SpellTargeting::SelfCentered => Vec2::Y,
        SpellTargeting::NearestEnemyOrDirection { range }
        | SpellTargeting::TargetPoint { range, .. } => {
            nearest_enemy_position(player_position, range, enemies.iter())
                .map(|target_position| target_position - player_position)
                .or(fallback_direction)
                .filter(|direction| direction.length_squared() > f32::EPSILON)
                .map(|direction| direction.normalize())
                .unwrap_or(Vec2::Y)
        }
    }
}

fn spell_target_position(
    targeting: SpellTargeting,
    fallback_direction: Option<Vec2>,
    player_position: Vec2,
    enemies: &Query<&Transform, (With<Enemy>, Without<Player>)>,
) -> Vec2 {
    match targeting {
        SpellTargeting::TargetPoint {
            range,
            fallback_distance,
        } => nearest_enemy_position(player_position, range, enemies.iter()).unwrap_or_else(|| {
            player_position
                + fallback_direction
                    .filter(|direction| direction.length_squared() > f32::EPSILON)
                    .map(|direction| direction.normalize())
                    .unwrap_or(Vec2::Y)
                    * fallback_distance
        }),
        SpellTargeting::SelfCentered => player_position,
        SpellTargeting::NearestEnemyOrDirection { range } => {
            nearest_enemy_position(player_position, range, enemies.iter())
                .unwrap_or(player_position)
        }
    }
}

fn emit_particles(
    particle_bursts: &mut MessageWriter<ParticleBurst>,
    particles: ParticleScale,
    player_position: Vec2,
) {
    match particles {
        ParticleScale::Medium(color) => {
            particle_bursts.write(ParticleBurst::medium(player_position, color))
        }
        ParticleScale::Large(color) => {
            particle_bursts.write(ParticleBurst::large(player_position, color))
        }
    };
}

fn sync_mana_to_hud(mana: &SpellMana, hud: &mut HudState) {
    hud.set_mana(mana.current(), mana.max());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mana_spend_blocks_until_it_regenerates() {
        let mut mana = SpellMana::default();

        assert!(mana.spend(78.0));
        assert!(!mana.can_afford(78.0));

        mana.regenerate(1.0);
        assert!(!mana.can_afford(78.0));

        mana.regenerate(1.5);
        assert!(mana.can_afford(78.0));
    }
}
