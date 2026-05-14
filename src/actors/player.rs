use avian2d::prelude::*;
use bevy::prelude::*;

use crate::art::palette;
use crate::combat::status_effects::PlayerStatusEffects;
use crate::input::movement::MovementIntent;

const PLAYER_RADIUS: f32 = 24.0;
const PLAYER_COLLIDER_RADIUS: f32 = 22.0;
const PLAYER_SPEED: f32 = 260.0;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_player)
            .add_systems(
                Update,
                update_player_velocity
                    .in_set(PlayerSet::Velocity)
                    .after(crate::input::InputSet::ReadControls),
            )
            .add_systems(
                Update,
                move_player
                    .in_set(PlayerSet::Movement)
                    .after(PlayerSet::Velocity),
            );
    }
}

#[derive(Component)]
#[require(
    Transform = Transform::from_xyz(0.0, 0.0, 20.0),
    Visibility,
    Mesh2d,
    MeshMaterial2d<ColorMaterial>,
    RigidBody::Kinematic,
    Collider = Collider::circle(PLAYER_COLLIDER_RADIUS),
    LinearVelocity,
    CustomPositionIntegration,
    TransformInterpolation
)]
pub(crate) struct Player;

#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone)]
pub(crate) enum PlayerSet {
    Velocity,
    Movement,
}

#[derive(Component, Default)]
struct PlayerCollisionMemory;

fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let mut entity = commands.spawn(Player);
    entity.insert(Mesh2d(meshes.add(Circle::new(PLAYER_RADIUS))));
    entity.insert(MeshMaterial2d(materials.add(palette::PLAYER)));
    entity.insert(PlayerCollisionMemory);
}

fn update_player_velocity(
    movement: Res<MovementIntent>,
    status: Res<PlayerStatusEffects>,
    mut player: Query<&mut LinearVelocity, With<Player>>,
) {
    let Ok(mut velocity) = player.single_mut() else {
        return;
    };

    velocity.0 = movement.direction * PLAYER_SPEED * status.speed_multiplier();
}

fn move_player(
    time: Res<Time>,
    move_and_slide: MoveAndSlide,
    mut player: Query<(Entity, &Collider, &mut LinearVelocity, &mut Transform), With<Player>>,
) {
    let Ok((entity, collider, mut velocity, mut transform)) = player.single_mut() else {
        return;
    };

    let filter = SpatialQueryFilter::from_excluded_entities([entity]);
    let output = move_and_slide.move_and_slide(
        collider,
        transform.translation.truncate(),
        transform.rotation.to_euler(EulerRot::XYZ).2,
        velocity.0,
        time.delta(),
        &MoveAndSlideConfig::default(),
        &filter,
        |_| MoveAndSlideHitResponse::Accept,
    );

    transform.translation.x = output.position.x;
    transform.translation.y = output.position.y;
    velocity.0 = output.projected_velocity;
}
