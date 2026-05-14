use bevy::prelude::*;

pub mod display;
pub mod recognizers;
pub mod tap;
pub mod trail;

pub struct GesturePlugin;

impl Plugin for GesturePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<trail::GestureSettings>()
            .init_resource::<trail::DragGestureState>()
            .init_resource::<tap::TapSettings>()
            .init_resource::<tap::TapState>()
            .init_resource::<recognizers::GestureStroke>()
            .init_resource::<recognizers::GestureSequenceSettings>()
            .init_resource::<recognizers::GestureSequenceState>()
            .add_message::<trail::FastDragSample>()
            .add_message::<trail::DragStrokeSample>()
            .add_message::<trail::FastDragEnded>()
            .add_message::<recognizers::GesturePrimitiveDetected>()
            .add_message::<recognizers::GestureDetected>()
            .add_systems(Startup, trail::setup_trail_assets)
            .add_systems(
                Update,
                (
                    trail::detect_fast_drag.in_set(GestureSet::Detect),
                    tap::detect_taps.in_set(GestureSet::Detect),
                    recognizers::collect_drag_stroke_samples
                        .in_set(GestureSet::CollectStroke)
                        .after(GestureSet::Detect),
                    recognizers::recognize_completed_strokes
                        .in_set(GestureSet::Recognize)
                        .after(GestureSet::CollectStroke),
                    recognizers::recognize_gesture_sequences
                        .in_set(GestureSet::Recognize)
                        .after(recognizers::recognize_completed_strokes),
                    display::spawn_gesture_announcements
                        .in_set(GestureSet::Announce)
                        .after(GestureSet::Recognize),
                    display::fade_gesture_announcements
                        .in_set(GestureSet::FadeAnnouncement)
                        .after(GestureSet::Announce),
                    trail::spawn_trail_points
                        .in_set(GestureSet::RenderTrail)
                        .after(GestureSet::Detect)
                        .after(crate::game::camera::CameraSet::Follow),
                    trail::fade_trail_points
                        .in_set(GestureSet::FadeTrail)
                        .after(GestureSet::RenderTrail),
                ),
            );
    }
}

#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone)]
pub(crate) enum GestureSet {
    Detect,
    CollectStroke,
    Recognize,
    Announce,
    FadeAnnouncement,
    RenderTrail,
    FadeTrail,
}
