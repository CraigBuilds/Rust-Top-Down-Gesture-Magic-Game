use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::art::palette;
use crate::game::camera::{MainCamera, screen_length_to_world, screen_to_world};

const TRAIL_LIFETIME_SECS: f32 = 1.0;
const TRAIL_RADIUS: f32 = 7.0;
const TRAIL_SAMPLE_SPACING: f32 = 10.0;
const TRAIL_Z: f32 = 850.0;
const STROKE_SAMPLE_MIN_MOVEMENT: f32 = 1.0;
const STROKE_LEAD_IN_MAX_POINTS: usize = 24;

#[derive(Resource, Debug)]
pub(crate) struct GestureSettings {
    pub fast_drag_threshold: f32,
    pub gesture_finish_grace_secs: f32,
}

impl Default for GestureSettings {
    fn default() -> Self {
        Self {
            fast_drag_threshold: 650.0,
            gesture_finish_grace_secs: 0.42,
        }
    }
}

#[derive(Resource, Debug)]
pub(crate) struct DragGestureState {
    active_pointer: Option<PointerId>,
    previous_position: Option<Vec2>,
    last_trail_position: Option<Vec2>,
    stroke_active: bool,
    trail_active: bool,
    below_threshold_secs: f32,
    lead_in_points: Vec<Vec2>,
}

impl Default for DragGestureState {
    fn default() -> Self {
        Self {
            active_pointer: None,
            previous_position: None,
            last_trail_position: None,
            stroke_active: false,
            trail_active: false,
            below_threshold_secs: 0.0,
            lead_in_points: Vec::new(),
        }
    }
}

#[derive(Resource)]
pub(crate) struct TrailAssets {
    point_mesh: Handle<Mesh>,
}

#[derive(Message, Debug, Copy, Clone)]
pub(crate) struct FastDragSample {
    pub screen_position: Vec2,
    pub speed: f32,
}

#[derive(Message, Debug, Copy, Clone)]
pub(crate) struct DragStrokeSample {
    pub screen_position: Vec2,
}

#[derive(Message, Debug, Copy, Clone)]
pub(crate) struct FastDragEnded;

#[derive(Component)]
#[require(Transform, Visibility, Mesh2d, MeshMaterial2d<ColorMaterial>)]
pub(crate) struct GestureTrailPoint {
    age: f32,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum PointerId {
    Mouse,
    Touch(u64),
}

#[derive(Debug, Copy, Clone)]
struct PointerSample {
    id: PointerId,
    position: Vec2,
}

pub(crate) fn setup_trail_assets(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    commands.insert_resource(TrailAssets {
        point_mesh: meshes.add(Circle::new(TRAIL_RADIUS)),
    });
}

pub(crate) fn detect_fast_drag(
    time: Res<Time>,
    touches: Res<Touches>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    settings: Res<GestureSettings>,
    mut state: ResMut<DragGestureState>,
    mut fast_drag_samples: MessageWriter<FastDragSample>,
    mut drag_stroke_samples: MessageWriter<DragStrokeSample>,
    mut fast_drag_ended: MessageWriter<FastDragEnded>,
) {
    let Ok(window) = windows.single() else {
        reset_drag(&mut state, &mut fast_drag_ended);
        return;
    };

    let Some(sample) = active_pointer_sample(window, &touches, &mouse_buttons, &state) else {
        reset_drag(&mut state, &mut fast_drag_ended);
        return;
    };

    if state.active_pointer != Some(sample.id) {
        finish_stroke_if_active(&mut state, &mut fast_drag_ended);
        state.active_pointer = Some(sample.id);
        state.previous_position = Some(sample.position);
        reset_lead_in(&mut state, sample.position);
        return;
    }

    let delta_secs = time.delta_secs().max(f32::EPSILON);
    let previous_position = state.previous_position.unwrap_or(sample.position);
    let movement = sample.position.distance(previous_position);
    let speed = movement / delta_secs;

    if speed >= settings.fast_drag_threshold {
        state.below_threshold_secs = 0.0;

        if state.trail_active {
            emit_trail_samples(sample.position, speed, &mut state, &mut fast_drag_samples);
            write_stroke_sample_if_active(
                &state,
                movement,
                sample.position,
                &mut drag_stroke_samples,
            );
        } else {
            state.stroke_active = true;
            state.trail_active = true;
            state.last_trail_position = Some(sample.position);
            record_lead_in_sample(&mut state, sample.position);
            emit_lead_in_stroke_samples(&state, &mut drag_stroke_samples);
            fast_drag_samples.write(FastDragSample {
                screen_position: sample.position,
                speed,
            });
        }
    } else {
        record_lead_in_sample(&mut state, sample.position);
        write_stroke_sample_if_active(&state, movement, sample.position, &mut drag_stroke_samples);
        pause_trail(&mut state);

        if state.stroke_active {
            state.below_threshold_secs += delta_secs;
            if state.below_threshold_secs >= settings.gesture_finish_grace_secs {
                finish_stroke_if_active(&mut state, &mut fast_drag_ended);
            }
        } else {
            state.below_threshold_secs = 0.0;
        }
    }

    state.previous_position = Some(sample.position);
}

pub(crate) fn spawn_trail_points(
    mut commands: Commands,
    mut fast_drag_samples: MessageReader<FastDragSample>,
    windows: Query<&Window, With<PrimaryWindow>>,
    camera: Query<(&Transform, &Projection), With<MainCamera>>,
    trail_assets: Option<Res<TrailAssets>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let (Ok(window), Ok((camera, projection)), Some(trail_assets)) =
        (windows.single(), camera.single(), trail_assets)
    else {
        fast_drag_samples.clear();
        return;
    };

    let trail_scale = screen_length_to_world(TRAIL_RADIUS, window, projection)
        .map(|radius| radius / TRAIL_RADIUS)
        .unwrap_or(1.0);

    for sample in fast_drag_samples.read() {
        let Some(world_position) =
            screen_to_world(sample.screen_position, window, camera, projection)
        else {
            continue;
        };
        let mut trail_point = commands.spawn(GestureTrailPoint { age: 0.0 });
        trail_point.insert(Mesh2d(trail_assets.point_mesh.clone()));
        trail_point.insert(MeshMaterial2d(materials.add(palette::gesture_trail(0.82))));
        let mut transform = Transform::from_xyz(
            world_position.x,
            world_position.y,
            TRAIL_Z + (sample.speed / 10_000.0).min(0.1),
        );
        transform.scale = Vec3::splat(trail_scale);
        trail_point.insert(transform);
    }
}

pub(crate) fn fade_trail_points(
    time: Res<Time>,
    mut commands: Commands,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut trail_points: Query<(
        Entity,
        &mut GestureTrailPoint,
        &MeshMaterial2d<ColorMaterial>,
    )>,
) {
    for (entity, mut trail_point, material) in &mut trail_points {
        trail_point.age += time.delta_secs();
        if trail_point.age >= TRAIL_LIFETIME_SECS {
            commands.entity(entity).despawn();
            continue;
        }

        let alpha = 1.0 - trail_point.age / TRAIL_LIFETIME_SECS;
        if let Some(material) = materials.get_mut(&material.0) {
            material.color = palette::gesture_trail(alpha * 0.82);
        }
    }
}

fn active_pointer_sample(
    window: &Window,
    touches: &Touches,
    mouse_buttons: &ButtonInput<MouseButton>,
    state: &DragGestureState,
) -> Option<PointerSample> {
    if let Some(PointerId::Touch(touch_id)) = state.active_pointer {
        if let Some(touch) = touches.iter().find(|touch| touch.id() == touch_id) {
            return Some(PointerSample {
                id: PointerId::Touch(touch.id()),
                position: touch.position(),
            });
        }
    }

    if let Some(touch) = touches.iter().next() {
        return Some(PointerSample {
            id: PointerId::Touch(touch.id()),
            position: touch.position(),
        });
    }

    if mouse_buttons.pressed(MouseButton::Left) {
        return window.cursor_position().map(|position| PointerSample {
            id: PointerId::Mouse,
            position,
        });
    }

    None
}

fn emit_trail_samples(
    current_position: Vec2,
    speed: f32,
    state: &mut DragGestureState,
    fast_drag_samples: &mut MessageWriter<FastDragSample>,
) {
    let start_position = state.last_trail_position.unwrap_or(current_position);
    let offset = current_position - start_position;
    let distance = offset.length();

    if distance < TRAIL_SAMPLE_SPACING {
        return;
    }

    let steps = (distance / TRAIL_SAMPLE_SPACING).floor() as u32;
    let direction = offset / distance;
    for step in 1..=steps {
        let position = start_position + direction * TRAIL_SAMPLE_SPACING * step as f32;
        fast_drag_samples.write(FastDragSample {
            screen_position: position,
            speed,
        });
    }

    state.last_trail_position =
        Some(start_position + direction * TRAIL_SAMPLE_SPACING * steps as f32);
}

fn write_stroke_sample_if_active(
    state: &DragGestureState,
    movement: f32,
    position: Vec2,
    drag_stroke_samples: &mut MessageWriter<DragStrokeSample>,
) {
    if state.stroke_active && movement > 1.0 {
        drag_stroke_samples.write(DragStrokeSample {
            screen_position: position,
        });
    }
}

fn reset_drag(state: &mut DragGestureState, fast_drag_ended: &mut MessageWriter<FastDragEnded>) {
    finish_stroke_if_active(state, fast_drag_ended);
    state.active_pointer = None;
    state.previous_position = None;
    state.lead_in_points.clear();
}

fn finish_stroke_if_active(
    state: &mut DragGestureState,
    fast_drag_ended: &mut MessageWriter<FastDragEnded>,
) {
    if state.stroke_active {
        fast_drag_ended.write(FastDragEnded);
    }

    state.stroke_active = false;
    state.below_threshold_secs = 0.0;
    state.lead_in_points.clear();
    pause_trail(state);
}

fn pause_trail(state: &mut DragGestureState) {
    state.last_trail_position = None;
    state.trail_active = false;
}

fn reset_lead_in(state: &mut DragGestureState, position: Vec2) {
    state.lead_in_points.clear();
    state.lead_in_points.push(position);
}

fn record_lead_in_sample(state: &mut DragGestureState, position: Vec2) {
    if state
        .lead_in_points
        .last()
        .is_some_and(|last| last.distance(position) <= STROKE_SAMPLE_MIN_MOVEMENT)
    {
        return;
    }

    state.lead_in_points.push(position);
    if state.lead_in_points.len() > STROKE_LEAD_IN_MAX_POINTS {
        let remove_count = state.lead_in_points.len() - STROKE_LEAD_IN_MAX_POINTS;
        state.lead_in_points.drain(0..remove_count);
    }
}

fn emit_lead_in_stroke_samples(
    state: &DragGestureState,
    drag_stroke_samples: &mut MessageWriter<DragStrokeSample>,
) {
    let mut previous = None;
    for &position in &state.lead_in_points {
        if previous.is_none_or(|last: Vec2| last.distance(position) > STROKE_SAMPLE_MIN_MOVEMENT) {
            drag_stroke_samples.write(DragStrokeSample {
                screen_position: position,
            });
            previous = Some(position);
        }
    }
}
