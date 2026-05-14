use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::art::palette;
use crate::game::camera::{MainCamera, screen_length_to_world, screen_to_world};
use crate::input::control_mode::PlayerControlMode;
use crate::input::movement::MovementIntent;

const JOYSTICK_RADIUS: f32 = 72.0;
const JOYSTICK_KNOB_RADIUS: f32 = 28.0;
const JOYSTICK_Z: f32 = 900.0;

#[derive(Resource, Debug)]
pub(crate) struct VirtualJoystick {
    direction: Vec2,
    origin_screen_position: Option<Vec2>,
    active_touch: Option<u64>,
    mouse_active: bool,
}

impl Default for VirtualJoystick {
    fn default() -> Self {
        Self {
            direction: Vec2::ZERO,
            origin_screen_position: None,
            active_touch: None,
            mouse_active: false,
        }
    }
}

#[derive(Component)]
#[require(Transform, Visibility, Mesh2d, MeshMaterial2d<ColorMaterial>)]
pub(crate) struct JoystickBase;

#[derive(Component)]
#[require(Transform, Visibility, Mesh2d, MeshMaterial2d<ColorMaterial>)]
pub(crate) struct JoystickKnob;

pub(crate) fn spawn_virtual_joystick(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let mut base = commands.spawn(JoystickBase);
    base.insert(Mesh2d(meshes.add(Circle::new(JOYSTICK_RADIUS))));
    base.insert(MeshMaterial2d(materials.add(palette::JOYSTICK_BASE)));
    base.insert(Visibility::Hidden);
    base.insert(Transform::from_xyz(0.0, 0.0, JOYSTICK_Z));

    let mut knob = commands.spawn(JoystickKnob);
    knob.insert(Mesh2d(meshes.add(Circle::new(JOYSTICK_KNOB_RADIUS))));
    knob.insert(MeshMaterial2d(materials.add(palette::JOYSTICK_KNOB)));
    knob.insert(Visibility::Hidden);
    knob.insert(Transform::from_xyz(0.0, 0.0, JOYSTICK_Z + 1.0));
}

pub(crate) fn update_virtual_joystick(
    touches: Res<Touches>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    control_mode: Res<PlayerControlMode>,
    mut joystick: ResMut<VirtualJoystick>,
    mut movement: ResMut<MovementIntent>,
) {
    if control_mode.is_aiming() {
        reset_joystick(&mut joystick, &mut movement);
        return;
    }

    let Ok(window) = windows.single() else {
        reset_joystick(&mut joystick, &mut movement);
        return;
    };

    if let Some(touch_id) = joystick.active_touch {
        if let Some(touch) = touches.iter().find(|touch| touch.id() == touch_id) {
            update_pointer(touch.position(), &mut joystick, &mut movement);
            return;
        }

        reset_joystick(&mut joystick, &mut movement);
    }

    if let Some(touch) = touches.iter().next() {
        joystick.active_touch = Some(touch.id());
        joystick.mouse_active = false;
        start_pointer(touch.position(), &mut joystick, &mut movement);
        return;
    }

    let cursor_position = window.cursor_position();
    if mouse_buttons.just_pressed(MouseButton::Left) {
        joystick.mouse_active = cursor_position.is_some();
        if let Some(position) = cursor_position {
            start_pointer(position, &mut joystick, &mut movement);
            return;
        }
    }

    if joystick.mouse_active && mouse_buttons.pressed(MouseButton::Left) {
        if let Some(position) = cursor_position {
            update_pointer(position, &mut joystick, &mut movement);
            return;
        }
    }

    reset_joystick(&mut joystick, &mut movement);
}

pub(crate) fn position_joystick_visuals(
    joystick: Res<VirtualJoystick>,
    windows: Query<&Window, With<PrimaryWindow>>,
    camera: Query<
        (&Transform, &Projection),
        (
            With<MainCamera>,
            Without<JoystickBase>,
            Without<JoystickKnob>,
        ),
    >,
    mut base: Query<
        (&mut Transform, &mut Visibility),
        (
            With<JoystickBase>,
            Without<JoystickKnob>,
            Without<MainCamera>,
        ),
    >,
    mut knob: Query<
        (&mut Transform, &mut Visibility),
        (
            With<JoystickKnob>,
            Without<JoystickBase>,
            Without<MainCamera>,
        ),
    >,
) {
    let (
        Ok((mut base_transform, mut base_visibility)),
        Ok((mut knob_transform, mut knob_visibility)),
    ) = (base.single_mut(), knob.single_mut())
    else {
        return;
    };

    let Some(origin) = joystick.origin_screen_position else {
        *base_visibility = Visibility::Hidden;
        *knob_visibility = Visibility::Hidden;
        return;
    };

    let (Ok(window), Ok((camera, projection))) = (windows.single(), camera.single()) else {
        *base_visibility = Visibility::Hidden;
        *knob_visibility = Visibility::Hidden;
        return;
    };

    let Some(base_position) = screen_to_world(origin, window, camera, projection) else {
        *base_visibility = Visibility::Hidden;
        *knob_visibility = Visibility::Hidden;
        return;
    };
    let world_radius =
        screen_length_to_world(JOYSTICK_RADIUS, window, projection).unwrap_or(JOYSTICK_RADIUS);
    let visual_scale = world_radius / JOYSTICK_RADIUS;

    *base_visibility = Visibility::Visible;
    *knob_visibility = Visibility::Visible;
    base_transform.scale = Vec3::splat(visual_scale);
    knob_transform.scale = Vec3::splat(visual_scale);
    base_transform.translation.x = base_position.x;
    base_transform.translation.y = base_position.y;
    knob_transform.translation.x = base_position.x + joystick.direction.x * world_radius;
    knob_transform.translation.y = base_position.y + joystick.direction.y * world_radius;
}

fn start_pointer(position: Vec2, joystick: &mut VirtualJoystick, movement: &mut MovementIntent) {
    joystick.origin_screen_position = Some(position);
    set_direction(Vec2::ZERO, joystick, movement);
}

fn update_pointer(position: Vec2, joystick: &mut VirtualJoystick, movement: &mut MovementIntent) {
    let origin = joystick.origin_screen_position.unwrap_or(position);
    let delta = position - origin;
    let game_space_delta = Vec2::new(delta.x, -delta.y);
    let direction = if game_space_delta.length_squared() <= f32::EPSILON {
        Vec2::ZERO
    } else {
        game_space_delta.clamp_length_max(JOYSTICK_RADIUS) / JOYSTICK_RADIUS
    };

    joystick.origin_screen_position = Some(origin);
    set_direction(direction, joystick, movement);
}

fn reset_joystick(joystick: &mut VirtualJoystick, movement: &mut MovementIntent) {
    joystick.origin_screen_position = None;
    joystick.active_touch = None;
    joystick.mouse_active = false;
    set_direction(Vec2::ZERO, joystick, movement);
}

fn set_direction(direction: Vec2, joystick: &mut VirtualJoystick, movement: &mut MovementIntent) {
    joystick.direction = direction;
    movement.direction = direction;
}
