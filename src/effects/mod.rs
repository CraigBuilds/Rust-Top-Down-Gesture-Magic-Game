use bevy::prelude::*;

pub mod blood;
pub mod particles;

pub struct EffectsPlugin;

impl Plugin for EffectsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<blood::BloodSplatRequested>()
            .add_message::<particles::ParticleBurst>()
            .add_systems(
                Startup,
                (
                    blood::setup_blood_splat_assets,
                    particles::setup_particle_assets,
                ),
            )
            .add_systems(
                Update,
                (
                    blood::spawn_blood_splats,
                    particles::spawn_particle_bursts,
                    particles::update_particles,
                ),
            );
    }
}
