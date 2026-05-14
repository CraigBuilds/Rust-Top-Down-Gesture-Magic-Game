use std::collections::HashMap;

use bevy::prelude::*;

use crate::actors::player::Player;
use crate::world::generation::{self, WorldGenerator, WorldSeed};
use crate::world::mode::WorldMode;
use crate::world::terrain::assets::WorldArt;
use crate::world::terrain::spawning::spawn_chunk;

const CHUNK_RENDER_RADIUS: i32 = 2;
const CHUNK_UNLOAD_RADIUS: i32 = CHUNK_RENDER_RADIUS + 1;

#[derive(Resource, Default)]
pub(crate) struct LoadedWorldChunks {
    chunks: HashMap<IVec2, Vec<Entity>>,
}

pub(crate) fn setup_world_generation(
    mut commands: Commands,
    seed: Res<WorldSeed>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.insert_resource(WorldGenerator::new(*seed));
    commands.insert_resource(WorldArt::new(&mut meshes, &mut materials));
    commands.insert_resource(LoadedWorldChunks::default());
}

pub(crate) fn stream_world_chunks(
    mut commands: Commands,
    mode: Res<WorldMode>,
    player: Query<&Transform, With<Player>>,
    generator: Option<Res<WorldGenerator>>,
    art: Option<Res<WorldArt>>,
    mut loaded: Option<ResMut<LoadedWorldChunks>>,
) {
    if !mode.is_overworld() {
        return;
    }

    let (Ok(player), Some(generator), Some(art), Some(loaded)) =
        (player.single(), generator, art, loaded.as_deref_mut())
    else {
        return;
    };

    let player_tile = generation::world_to_tile(player.translation.truncate());
    let center_chunk = generation::tile_to_chunk(player_tile);

    for chunk in chunks_around(center_chunk, CHUNK_RENDER_RADIUS) {
        if !loaded.chunks.contains_key(&chunk) {
            let entities = spawn_chunk(&mut commands, &generator, &art, chunk);
            loaded.chunks.insert(chunk, entities);
        }
    }

    let stale_chunks = loaded
        .chunks
        .keys()
        .copied()
        .filter(|chunk| chunk_distance(*chunk, center_chunk) > CHUNK_UNLOAD_RADIUS)
        .collect::<Vec<_>>();

    for chunk in stale_chunks {
        if let Some(entities) = loaded.chunks.remove(&chunk) {
            for entity in entities {
                commands.entity(entity).despawn();
            }
        }
    }
}

fn chunks_around(center: IVec2, radius: i32) -> impl Iterator<Item = IVec2> {
    (-radius..=radius).flat_map(move |y| (-radius..=radius).map(move |x| center + IVec2::new(x, y)))
}

fn chunk_distance(a: IVec2, b: IVec2) -> i32 {
    (a.x - b.x).abs().max((a.y - b.y).abs())
}
