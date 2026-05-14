use bevy::prelude::*;

use crate::actors::enemies::{Enemy, EnemyHealth, EnemyProfile};
use crate::combat::projectiles::damage_enemy;
use crate::combat::rewards::ExperienceDropRequested;
use crate::effects::blood::BloodSplatRequested;
use crate::effects::particles::ParticleBurst;
use crate::hud::HudState;

const WARD_HEAL_INTERVAL_SECS: f32 = 0.75;
const WARD_HEAL_AMOUNT: u32 = 3;

#[derive(Resource, Debug, Copy, Clone)]
pub(crate) struct PlayerStatusEffects {
    haste_remaining_secs: f32,
    haste_speed_multiplier: f32,
    haste_damage_multiplier: f32,
    ward_remaining_secs: f32,
    ward_damage_taken_multiplier: f32,
    ward_heal_timer_secs: f32,
}

impl Default for PlayerStatusEffects {
    fn default() -> Self {
        Self {
            haste_remaining_secs: 0.0,
            haste_speed_multiplier: 1.0,
            haste_damage_multiplier: 1.0,
            ward_remaining_secs: 0.0,
            ward_damage_taken_multiplier: 1.0,
            ward_heal_timer_secs: WARD_HEAL_INTERVAL_SECS,
        }
    }
}

impl PlayerStatusEffects {
    pub(crate) fn speed_multiplier(self) -> f32 {
        if self.haste_remaining_secs > 0.0 {
            self.haste_speed_multiplier.max(1.0)
        } else {
            1.0
        }
    }

    pub(crate) fn damage_multiplier(self) -> f32 {
        if self.haste_remaining_secs > 0.0 {
            self.haste_damage_multiplier.max(1.0)
        } else {
            1.0
        }
    }

    pub(crate) fn incoming_damage_multiplier(self) -> f32 {
        if self.ward_remaining_secs > 0.0 {
            self.ward_damage_taken_multiplier.clamp(0.0, 1.0)
        } else {
            1.0
        }
    }

    pub(crate) fn apply_haste(
        &mut self,
        duration_secs: f32,
        speed_multiplier: f32,
        damage_multiplier: f32,
    ) {
        self.haste_remaining_secs = self.haste_remaining_secs.max(duration_secs);
        self.haste_speed_multiplier = self.haste_speed_multiplier.max(speed_multiplier);
        self.haste_damage_multiplier = self.haste_damage_multiplier.max(damage_multiplier);
    }

    pub(crate) fn apply_ward(&mut self, duration_secs: f32, damage_taken_multiplier: f32) {
        self.ward_remaining_secs = self.ward_remaining_secs.max(duration_secs);
        self.ward_damage_taken_multiplier = self
            .ward_damage_taken_multiplier
            .min(damage_taken_multiplier.clamp(0.0, 1.0));
        self.ward_heal_timer_secs = 0.0;
    }

    fn tick(&mut self, delta_secs: f32) {
        self.haste_remaining_secs = (self.haste_remaining_secs - delta_secs).max(0.0);
        if self.haste_remaining_secs <= 0.0 {
            self.haste_speed_multiplier = 1.0;
            self.haste_damage_multiplier = 1.0;
        }

        self.ward_remaining_secs = (self.ward_remaining_secs - delta_secs).max(0.0);
        if self.ward_remaining_secs <= 0.0 {
            self.ward_damage_taken_multiplier = 1.0;
            self.ward_heal_timer_secs = WARD_HEAL_INTERVAL_SECS;
        }
    }
}

#[derive(Debug, Copy, Clone)]
pub(crate) struct BurnSpec {
    pub damage_per_tick: f32,
    pub tick_interval_secs: f32,
    pub duration_secs: f32,
    pub color: Color,
}

#[derive(Component, Debug, Copy, Clone)]
pub(crate) struct BurnStatus {
    damage_per_tick: f32,
    tick_interval_secs: f32,
    tick_timer_secs: f32,
    remaining_secs: f32,
    color: Color,
}

impl BurnStatus {
    fn new(spec: BurnSpec) -> Self {
        Self {
            damage_per_tick: spec.damage_per_tick,
            tick_interval_secs: spec.tick_interval_secs.max(0.05),
            tick_timer_secs: spec.tick_interval_secs.max(0.05),
            remaining_secs: spec.duration_secs,
            color: spec.color,
        }
    }

    fn refresh(&mut self, spec: BurnSpec) {
        if spec.damage_per_tick >= self.damage_per_tick {
            self.damage_per_tick = spec.damage_per_tick;
            self.tick_interval_secs = spec.tick_interval_secs.max(0.05);
            self.color = spec.color;
        }

        self.remaining_secs = self.remaining_secs.max(spec.duration_secs);
        self.tick_timer_secs = self.tick_timer_secs.min(self.tick_interval_secs);
    }
}

pub(crate) fn apply_burn(
    commands: &mut Commands,
    enemy: Entity,
    existing: Option<Mut<BurnStatus>>,
    spec: BurnSpec,
) {
    if let Some(mut burn) = existing {
        burn.refresh(spec);
    } else {
        commands.entity(enemy).insert(BurnStatus::new(spec));
    }
}

pub(crate) fn tick_player_status_effects(
    time: Res<Time>,
    mut status: ResMut<PlayerStatusEffects>,
    mut hud: ResMut<HudState>,
) {
    if status.ward_remaining_secs > 0.0 {
        status.ward_heal_timer_secs -= time.delta_secs();
        while status.ward_heal_timer_secs <= 0.0 && status.ward_remaining_secs > 0.0 {
            heal_hud(&mut hud, WARD_HEAL_AMOUNT);
            status.ward_heal_timer_secs += WARD_HEAL_INTERVAL_SECS;
        }
    }

    status.tick(time.delta_secs());
}

pub(crate) fn damage_enemies_with_burns(
    time: Res<Time>,
    mut commands: Commands,
    mut hud: ResMut<HudState>,
    mut blood_splats: MessageWriter<BloodSplatRequested>,
    mut particle_bursts: MessageWriter<ParticleBurst>,
    mut experience_drops: MessageWriter<ExperienceDropRequested>,
    mut enemies: Query<
        (
            Entity,
            &Transform,
            &mut EnemyHealth,
            &EnemyProfile,
            &mut BurnStatus,
        ),
        With<Enemy>,
    >,
) {
    for (enemy_entity, enemy_transform, mut health, profile, mut burn) in &mut enemies {
        burn.remaining_secs -= time.delta_secs();
        burn.tick_timer_secs -= time.delta_secs();

        if burn.remaining_secs <= 0.0 {
            commands.entity(enemy_entity).remove::<BurnStatus>();
            continue;
        }

        while burn.tick_timer_secs <= 0.0 && !health.is_empty() {
            burn.tick_timer_secs += burn.tick_interval_secs;
            let enemy_position = enemy_transform.translation.truncate();
            damage_enemy(
                &mut commands,
                &mut hud,
                &mut blood_splats,
                &mut particle_bursts,
                &mut experience_drops,
                enemy_entity,
                enemy_position,
                &mut health,
                *profile,
                burn.damage_per_tick,
                Some((enemy_position, burn.color)),
            );
        }
    }
}

pub(crate) fn heal_hud(hud: &mut HudState, amount: u32) {
    hud.health.current = hud
        .health
        .current
        .saturating_add(amount)
        .min(hud.health.max);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn healing_clamps_to_max_health() {
        let mut hud = HudState::default();
        hud.health.current = 93;

        heal_hud(&mut hud, 20);

        assert_eq!(hud.health.current, hud.health.max);
    }

    #[test]
    fn haste_expires_to_neutral_multipliers() {
        let mut status = PlayerStatusEffects::default();

        status.apply_haste(2.0, 1.55, 1.10);
        assert_eq!(status.speed_multiplier(), 1.55);
        assert_eq!(status.damage_multiplier(), 1.10);

        status.tick(2.1);

        assert_eq!(status.speed_multiplier(), 1.0);
        assert_eq!(status.damage_multiplier(), 1.0);
    }

    #[test]
    fn burn_refresh_keeps_stronger_damage_and_longer_duration() {
        let mut burn = BurnStatus::new(BurnSpec {
            damage_per_tick: 3.0,
            tick_interval_secs: 0.5,
            duration_secs: 2.0,
            color: Color::WHITE,
        });

        burn.refresh(BurnSpec {
            damage_per_tick: 6.0,
            tick_interval_secs: 0.4,
            duration_secs: 1.2,
            color: Color::BLACK,
        });
        burn.refresh(BurnSpec {
            damage_per_tick: 2.0,
            tick_interval_secs: 0.8,
            duration_secs: 4.0,
            color: Color::WHITE,
        });

        assert_eq!(burn.damage_per_tick, 6.0);
        assert_eq!(burn.tick_interval_secs, 0.4);
        assert_eq!(burn.remaining_secs, 4.0);
    }
}
