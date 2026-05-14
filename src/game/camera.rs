#[cfg(target_os = "android")]
use bevy::camera::ScalingMode;
use bevy::prelude::*;

use crate::actors::player::{Player, PlayerSet};

#[cfg(target_os = "android")]
const MOBILE_MIN_VIEW_WIDTH: f32 = 720.0;
#[cfg(target_os = "android")]
const MOBILE_MIN_VIEW_HEIGHT: f32 = 405.0;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_camera).add_systems(
            Update,
            follow_player
                .in_set(CameraSet::Follow)
                .after(PlayerSet::Movement),
        );
    }
}

#[derive(Component)]
#[require(Camera2d)]
pub(crate) struct MainCamera;

#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone)]
pub(crate) enum CameraSet {
    Follow,
}

fn spawn_camera(mut commands: Commands) {
    #[cfg(target_os = "android")]
    {
        commands.spawn((
            MainCamera,
            Projection::Orthographic(OrthographicProjection {
                scaling_mode: ScalingMode::AutoMin {
                    min_width: MOBILE_MIN_VIEW_WIDTH,
                    min_height: MOBILE_MIN_VIEW_HEIGHT,
                },
                ..OrthographicProjection::default_2d()
            }),
        ));
    }

    #[cfg(not(target_os = "android"))]
    {
        commands.spawn(MainCamera);
    }
}

fn follow_player(
    player: Query<&Transform, (With<Player>, Without<MainCamera>)>,
    mut camera: Query<&mut Transform, (With<MainCamera>, Without<Player>)>,
) {
    let (Ok(player), Ok(mut camera)) = (player.single(), camera.single_mut()) else {
        return;
    };

    camera.translation.x = player.translation.x;
    camera.translation.y = player.translation.y;
}

pub(crate) fn screen_to_world(
    position: Vec2,
    window: &Window,
    camera: &Transform,
    projection: &Projection,
) -> Option<Vec2> {
    let Projection::Orthographic(projection) = projection else {
        return None;
    };

    let window_size = Vec2::new(window.width(), window.height());
    if window_size.x <= f32::EPSILON || window_size.y <= f32::EPSILON {
        return None;
    }

    let area = projection.area;
    let world_offset = Vec2::new(
        area.min.x + position.x / window_size.x * (area.max.x - area.min.x),
        area.max.y - position.y / window_size.y * (area.max.y - area.min.y),
    );

    Some(camera.translation.truncate() + world_offset)
}

pub(crate) fn screen_length_to_world(
    length: f32,
    window: &Window,
    projection: &Projection,
) -> Option<f32> {
    let Projection::Orthographic(projection) = projection else {
        return None;
    };

    let width = window.width();
    if width <= f32::EPSILON {
        return None;
    }

    Some(length * (projection.area.max.x - projection.area.min.x) / width)
}
