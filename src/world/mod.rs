use bevy::prelude::*;

use crate::actors::player::PlayerSet;

pub mod dungeons;
pub mod generation;
pub mod mode;
pub mod terrain;

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(generation::WorldSeed::default())
            .init_resource::<mode::WorldMode>()
            .add_plugins(dungeons::DungeonPlugin)
            .add_systems(Startup, terrain::setup_world_generation)
            .add_systems(
                Update,
                terrain::stream_world_chunks.after(PlayerSet::Movement),
            );
    }
}
