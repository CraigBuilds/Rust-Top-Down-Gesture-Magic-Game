mod ai;
mod assets;
mod components;
mod health_bars;
mod projectiles;
mod spawning;

use bevy::prelude::*;

use crate::actors::player::PlayerSet;

pub(crate) use components::{
    Enemy, EnemyBrain, EnemyHealth, EnemyKind, EnemyMovement, EnemyProfile,
};

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, assets::setup_enemy_assets)
            .init_resource::<spawning::LoadedEnemyNests>()
            .add_systems(
                Update,
                spawning::stream_enemy_nests
                    .in_set(EnemySet::Spawn)
                    .after(PlayerSet::Movement),
            )
            .add_systems(
                Update,
                ai::steer_enemies
                    .in_set(EnemySet::Steer)
                    .after(EnemySet::Spawn),
            )
            .add_systems(
                Update,
                projectiles::fire_enemy_projectiles
                    .in_set(EnemySet::Attack)
                    .after(EnemySet::Steer),
            )
            .add_systems(
                Update,
                (
                    projectiles::move_enemy_projectiles,
                    projectiles::damage_player_with_enemy_projectiles,
                )
                    .chain()
                    .in_set(EnemySet::Projectiles)
                    .after(EnemySet::Attack),
            )
            .add_systems(
                Update,
                health_bars::sync_enemy_health_bars
                    .in_set(EnemySet::SyncHealthBars)
                    .after(EnemySet::Projectiles),
            );
    }
}

#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone)]
pub(crate) enum EnemySet {
    Spawn,
    Steer,
    Attack,
    Projectiles,
    SyncHealthBars,
}
