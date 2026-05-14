use bevy::prelude::*;

pub mod projectiles;
mod rewards;
pub mod spells;
pub mod status_effects;

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<projectiles::CombatSettings>()
            .init_resource::<projectiles::AutoFireState>()
            .init_resource::<projectiles::ManualFireState>()
            .init_resource::<spells::SpellMana>()
            .init_resource::<status_effects::PlayerStatusEffects>()
            .add_message::<rewards::ExperienceDropRequested>()
            .add_systems(
                Startup,
                (
                    projectiles::setup_combat_assets,
                    rewards::setup_experience_assets,
                ),
            )
            .add_systems(
                Update,
                (
                    spells::cast_gesture_spells
                        .in_set(CombatSet::Cast)
                        .after(crate::gestures::GestureSet::Recognize),
                    projectiles::update_spell_emitters
                        .in_set(CombatSet::Cast)
                        .after(spells::cast_gesture_spells),
                    projectiles::auto_fire_at_enemies
                        .in_set(CombatSet::Cast)
                        .after(crate::actors::enemies::EnemySet::Steer),
                    projectiles::manual_fire_aim_spell
                        .in_set(CombatSet::Cast)
                        .after(crate::input::InputSet::ReadControls),
                    projectiles::move_projectiles
                        .in_set(CombatSet::MoveProjectiles)
                        .after(CombatSet::Cast),
                    projectiles::move_rockets_and_orbs
                        .in_set(CombatSet::MoveProjectiles)
                        .after(CombatSet::Cast),
                    projectiles::arm_meteors
                        .in_set(CombatSet::MoveProjectiles)
                        .after(CombatSet::Cast),
                    projectiles::damage_enemies_with_projectiles
                        .in_set(CombatSet::Damage)
                        .after(CombatSet::MoveProjectiles),
                    projectiles::damage_enemies_with_beams
                        .in_set(CombatSet::Damage)
                        .after(CombatSet::MoveProjectiles),
                    projectiles::damage_enemies_with_area_effects
                        .in_set(CombatSet::Damage)
                        .after(CombatSet::MoveProjectiles),
                    projectiles::damage_enemies_with_flame_patches
                        .in_set(CombatSet::Damage)
                        .after(CombatSet::MoveProjectiles),
                    projectiles::damage_enemies_with_rockets
                        .in_set(CombatSet::Damage)
                        .after(CombatSet::MoveProjectiles),
                    projectiles::damage_enemies_with_orbs
                        .in_set(CombatSet::Damage)
                        .after(CombatSet::MoveProjectiles),
                    projectiles::damage_enemies_with_meteors
                        .in_set(CombatSet::Damage)
                        .after(CombatSet::MoveProjectiles),
                    status_effects::damage_enemies_with_burns
                        .in_set(CombatSet::Damage)
                        .after(CombatSet::MoveProjectiles),
                    rewards::spawn_requested_experience_drops
                        .in_set(CombatSet::Rewards)
                        .after(CombatSet::Damage),
                    rewards::update_experience_drops
                        .in_set(CombatSet::Rewards)
                        .after(rewards::spawn_requested_experience_drops),
                    projectiles::fade_magic_effects
                        .in_set(CombatSet::Cleanup)
                        .after(CombatSet::Rewards),
                    status_effects::tick_player_status_effects
                        .in_set(CombatSet::Cleanup)
                        .after(CombatSet::Rewards),
                ),
            );
    }
}

#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone)]
pub(crate) enum CombatSet {
    Cast,
    MoveProjectiles,
    Damage,
    Rewards,
    Cleanup,
}
