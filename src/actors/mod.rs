use bevy::prelude::*;

pub mod bosses;
pub mod enemies;
pub mod npcs;
pub mod player;
pub mod steering_behaviors;

pub struct ActorsPlugin;

impl Plugin for ActorsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            player::PlayerPlugin,
            enemies::EnemyPlugin,
            npcs::NpcPlugin,
            bosses::BossPlugin,
        ));
    }
}
