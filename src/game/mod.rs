use bevy::prelude::*;

pub mod camera;
pub mod physics;

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            physics::GamePhysicsPlugin,
            crate::actors::ActorsPlugin,
            camera::CameraPlugin,
        ));
    }
}
