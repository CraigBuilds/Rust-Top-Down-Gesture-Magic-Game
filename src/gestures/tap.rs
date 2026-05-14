use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::gestures::recognizers::{GesturePrimitive, GesturePrimitiveDetected};

#[derive(Resource, Debug, Copy, Clone)]
pub(crate) struct TapSettings {
    max_gap_secs: f32,
    max_screen_distance: f32,
}

impl Default for TapSettings {
    fn default() -> Self {
        Self {
            max_gap_secs: 0.28,
            max_screen_distance: 42.0,
        }
    }
}

#[derive(Resource, Debug, Default)]
pub(crate) struct TapState {
    active_press: Option<ActivePress>,
    pending_count: u8,
    pending_position: Vec2,
    elapsed_since_tap: f32,
}

#[derive(Debug, Copy, Clone)]
struct ActivePress {
    id: PointerId,
    start_position: Vec2,
    max_distance: f32,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum PointerId {
    Mouse,
    Touch(u64),
}

#[derive(Debug, Copy, Clone)]
struct TapSample {
    position: Vec2,
}

pub(crate) fn detect_taps(
    time: Res<Time>,
    touches: Res<Touches>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    settings: Res<TapSettings>,
    mut state: ResMut<TapState>,
    mut detected_primitives: MessageWriter<GesturePrimitiveDetected>,
) {
    if state.pending_count > 0 {
        state.elapsed_since_tap += time.delta_secs();
        if state.elapsed_since_tap > settings.max_gap_secs {
            emit_pending_tap_gesture(&mut state, &mut detected_primitives);
        }
    }

    update_active_press(
        &touches,
        &mouse_buttons,
        &windows,
        settings.max_screen_distance,
        &mut state,
        &mut detected_primitives,
    );
}

fn update_active_press(
    touches: &Touches,
    mouse_buttons: &ButtonInput<MouseButton>,
    windows: &Query<&Window, With<PrimaryWindow>>,
    max_screen_distance: f32,
    state: &mut TapState,
    detected_primitives: &mut MessageWriter<GesturePrimitiveDetected>,
) {
    if state.active_press.is_none() {
        state.active_press =
            just_pressed_sample(touches, mouse_buttons, windows).map(|sample| ActivePress {
                id: sample.id,
                start_position: sample.position,
                max_distance: 0.0,
            });
        return;
    }

    let mut active = state.active_press.unwrap();
    if let Some(position) = current_position(active.id, touches, mouse_buttons, windows) {
        active.max_distance = active
            .max_distance
            .max(position.distance(active.start_position));
        state.active_press = Some(active);
        return;
    }

    let Some(released_position) = released_position(active.id, touches, mouse_buttons, windows)
    else {
        state.active_press = None;
        return;
    };

    state.active_press = None;
    active.max_distance = active
        .max_distance
        .max(released_position.distance(active.start_position));

    if active.max_distance <= max_screen_distance {
        register_tap(
            TapSample {
                position: released_position,
            },
            max_screen_distance,
            state,
            detected_primitives,
        );
    }
}

#[derive(Debug, Copy, Clone)]
struct PointerSample {
    id: PointerId,
    position: Vec2,
}

fn just_pressed_sample(
    touches: &Touches,
    mouse_buttons: &ButtonInput<MouseButton>,
    windows: &Query<&Window, With<PrimaryWindow>>,
) -> Option<PointerSample> {
    if let Some(touch) = touches.iter_just_pressed().next() {
        return Some(PointerSample {
            id: PointerId::Touch(touch.id()),
            position: touch.position(),
        });
    }

    if mouse_buttons.just_pressed(MouseButton::Left) {
        let Ok(window) = windows.single() else {
            return None;
        };

        return window.cursor_position().map(|position| PointerSample {
            id: PointerId::Mouse,
            position,
        });
    }

    None
}

fn current_position(
    id: PointerId,
    touches: &Touches,
    mouse_buttons: &ButtonInput<MouseButton>,
    windows: &Query<&Window, With<PrimaryWindow>>,
) -> Option<Vec2> {
    match id {
        PointerId::Touch(touch_id) => touches
            .iter()
            .find(|touch| touch.id() == touch_id)
            .map(|touch| touch.position()),
        PointerId::Mouse if mouse_buttons.pressed(MouseButton::Left) => windows
            .single()
            .ok()
            .and_then(|window| window.cursor_position()),
        PointerId::Mouse => None,
    }
}

fn released_position(
    id: PointerId,
    touches: &Touches,
    mouse_buttons: &ButtonInput<MouseButton>,
    windows: &Query<&Window, With<PrimaryWindow>>,
) -> Option<Vec2> {
    match id {
        PointerId::Touch(touch_id) => touches
            .iter_just_released()
            .find(|touch| touch.id() == touch_id)
            .map(|touch| touch.position()),
        PointerId::Mouse if mouse_buttons.just_released(MouseButton::Left) => windows
            .single()
            .ok()
            .and_then(|window| window.cursor_position()),
        PointerId::Mouse => None,
    }
}

fn register_tap(
    sample: TapSample,
    max_screen_distance: f32,
    state: &mut TapState,
    detected_primitives: &mut MessageWriter<GesturePrimitiveDetected>,
) {
    if state.pending_count == 0
        || state.pending_position.distance(sample.position) > max_screen_distance
    {
        emit_pending_tap_gesture(state, detected_primitives);
        state.pending_count = 1;
        state.pending_position = sample.position;
        state.elapsed_since_tap = 0.0;
        return;
    }

    state.pending_count += 1;
    state.pending_position = sample.position;
    state.elapsed_since_tap = 0.0;

    if state.pending_count >= 3 {
        detected_primitives.write(GesturePrimitiveDetected {
            primitive: GesturePrimitive::TripleTap,
            cast_direction: None,
        });
        reset_tap_state(state);
    }
}

fn emit_pending_tap_gesture(
    state: &mut TapState,
    detected_primitives: &mut MessageWriter<GesturePrimitiveDetected>,
) {
    let primitive = match state.pending_count {
        1 => Some(GesturePrimitive::Tap),
        2 => Some(GesturePrimitive::DoubleTap),
        _ => None,
    };

    if let Some(primitive) = primitive {
        detected_primitives.write(GesturePrimitiveDetected {
            primitive,
            cast_direction: None,
        });
    }

    reset_tap_state(state);
}

fn reset_tap_state(state: &mut TapState) {
    state.pending_count = 0;
    state.pending_position = Vec2::ZERO;
    state.elapsed_since_tap = 0.0;
}
