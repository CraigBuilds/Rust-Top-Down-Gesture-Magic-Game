use bevy::prelude::*;

use crate::gestures::trail::{DragStrokeSample, FastDragEnded};

const MIN_STROKE_LENGTH: f32 = 76.0;
const MIN_TURN_SPAN: f32 = 58.0;
const MIN_TURN_PATH_LENGTH: f32 = 112.0;
const MIN_CIRCLE_DIAMETER: f32 = 58.0;
const MIN_CIRCLE_PATH_LENGTH: f32 = 190.0;
const MAX_SEQUENCE_LEN: usize = 3;

const PRISM_BEAM_COMBO: &[GesturePrimitive] = &[GesturePrimitive::Turn180, GesturePrimitive::Tap];
const FAN_KNIVES_COMBO: &[GesturePrimitive] = &[GesturePrimitive::Stroke, GesturePrimitive::Tap];
const MENDING_NOVA_COMBO: &[GesturePrimitive] = &[GesturePrimitive::Circle, GesturePrimitive::Tap];
const TRI_LANCE_COMBO: &[GesturePrimitive] =
    &[GesturePrimitive::Stroke, GesturePrimitive::DoubleTap];
const STORM_NEEDLER_COMBO: &[GesturePrimitive] =
    &[GesturePrimitive::Stroke, GesturePrimitive::Turn180];
const FLAME_WAVE_COMBO: &[GesturePrimitive] = &[GesturePrimitive::Circle, GesturePrimitive::Stroke];
const HASTE_GLYPH_COMBO: &[GesturePrimitive] =
    &[GesturePrimitive::Tap, GesturePrimitive::DoubleTap];
const RUNIC_WARD_COMBO: &[GesturePrimitive] =
    &[GesturePrimitive::Turn180, GesturePrimitive::DoubleTap];
const TWIN_ROCKETS_COMBO: &[GesturePrimitive] =
    &[GesturePrimitive::DoubleTap, GesturePrimitive::Stroke];
const SINGULARITY_ORB_COMBO: &[GesturePrimitive] =
    &[GesturePrimitive::Circle, GesturePrimitive::Turn180];
const METEOR_BLOOM_COMBO: &[GesturePrimitive] = &[
    GesturePrimitive::Tap,
    GesturePrimitive::DoubleTap,
    GesturePrimitive::TripleTap,
];

const SPELL_COMBOS: &[SpellCombo] = &[
    SpellCombo {
        kind: GestureKind::PrismBeam,
        sequence: PRISM_BEAM_COMBO,
    },
    SpellCombo {
        kind: GestureKind::FanKnives,
        sequence: FAN_KNIVES_COMBO,
    },
    SpellCombo {
        kind: GestureKind::MendingNova,
        sequence: MENDING_NOVA_COMBO,
    },
    SpellCombo {
        kind: GestureKind::TriLance,
        sequence: TRI_LANCE_COMBO,
    },
    SpellCombo {
        kind: GestureKind::StormNeedler,
        sequence: STORM_NEEDLER_COMBO,
    },
    SpellCombo {
        kind: GestureKind::FlameWave,
        sequence: FLAME_WAVE_COMBO,
    },
    SpellCombo {
        kind: GestureKind::HasteGlyph,
        sequence: HASTE_GLYPH_COMBO,
    },
    SpellCombo {
        kind: GestureKind::RunicWard,
        sequence: RUNIC_WARD_COMBO,
    },
    SpellCombo {
        kind: GestureKind::TwinRockets,
        sequence: TWIN_ROCKETS_COMBO,
    },
    SpellCombo {
        kind: GestureKind::SingularityOrb,
        sequence: SINGULARITY_ORB_COMBO,
    },
    SpellCombo {
        kind: GestureKind::MeteorBloom,
        sequence: METEOR_BLOOM_COMBO,
    },
];

const SPELL_BOOK_ENTRIES: &[SpellBookEntry] = &[
    SpellBookEntry {
        kind: GestureKind::PrismBeam,
        sequence: PRISM_BEAM_COMBO,
    },
    SpellBookEntry {
        kind: GestureKind::FanKnives,
        sequence: FAN_KNIVES_COMBO,
    },
    SpellBookEntry {
        kind: GestureKind::MendingNova,
        sequence: MENDING_NOVA_COMBO,
    },
    SpellBookEntry {
        kind: GestureKind::TriLance,
        sequence: TRI_LANCE_COMBO,
    },
    SpellBookEntry {
        kind: GestureKind::StormNeedler,
        sequence: STORM_NEEDLER_COMBO,
    },
    SpellBookEntry {
        kind: GestureKind::FlameWave,
        sequence: FLAME_WAVE_COMBO,
    },
    SpellBookEntry {
        kind: GestureKind::HasteGlyph,
        sequence: HASTE_GLYPH_COMBO,
    },
    SpellBookEntry {
        kind: GestureKind::RunicWard,
        sequence: RUNIC_WARD_COMBO,
    },
    SpellBookEntry {
        kind: GestureKind::TwinRockets,
        sequence: TWIN_ROCKETS_COMBO,
    },
    SpellBookEntry {
        kind: GestureKind::SingularityOrb,
        sequence: SINGULARITY_ORB_COMBO,
    },
    SpellBookEntry {
        kind: GestureKind::MeteorBloom,
        sequence: METEOR_BLOOM_COMBO,
    },
];

#[derive(Resource, Debug, Default)]
pub(crate) struct GestureStroke {
    points: Vec<Vec2>,
}

#[derive(Resource, Debug)]
pub(crate) struct GestureSequenceSettings {
    max_gap_secs: f32,
}

impl Default for GestureSequenceSettings {
    fn default() -> Self {
        Self { max_gap_secs: 1.15 }
    }
}

#[derive(Resource, Debug, Default)]
pub(crate) struct GestureSequenceState {
    tokens: Vec<SequenceToken>,
    elapsed_since_last_token: f32,
}

#[derive(Message, Debug, Copy, Clone, PartialEq)]
pub(crate) struct GestureDetected {
    pub kind: GestureKind,
    pub cast_direction: Option<Vec2>,
}

#[derive(Message, Debug, Copy, Clone, PartialEq)]
pub(crate) struct GesturePrimitiveDetected {
    pub primitive: GesturePrimitive,
    pub cast_direction: Option<Vec2>,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub(crate) enum GestureKind {
    PrismBeam,
    FanKnives,
    MendingNova,
    TriLance,
    StormNeedler,
    FlameWave,
    HasteGlyph,
    RunicWard,
    TwinRockets,
    SingularityOrb,
    MeteorBloom,
}

impl GestureKind {
    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::PrismBeam => "Prism Beam",
            Self::FanKnives => "Fan Knives",
            Self::MendingNova => "Mending Nova",
            Self::TriLance => "Tri-Lance",
            Self::StormNeedler => "Storm Needler",
            Self::FlameWave => "Flame Wave",
            Self::HasteGlyph => "Haste Glyph",
            Self::RunicWard => "Runic Ward",
            Self::TwinRockets => "Twin Rockets",
            Self::SingularityOrb => "Singularity Orb",
            Self::MeteorBloom => "Meteor Bloom",
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub(crate) enum GesturePrimitive {
    Stroke,
    Turn180,
    Circle,
    Tap,
    DoubleTap,
    TripleTap,
}

impl GesturePrimitive {
    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Stroke => "Stroke",
            Self::Turn180 => "180",
            Self::Circle => "Circle",
            Self::Tap => "Tap",
            Self::DoubleTap => "Double Tap",
            Self::TripleTap => "Triple Tap",
        }
    }
}

#[derive(Debug, Copy, Clone)]
pub(crate) struct SpellBookEntry {
    pub kind: GestureKind,
    pub sequence: &'static [GesturePrimitive],
}

#[derive(Debug, Copy, Clone)]
struct SpellCombo {
    kind: GestureKind,
    sequence: &'static [GesturePrimitive],
}

#[derive(Debug, Copy, Clone, PartialEq)]
struct SequenceToken {
    primitive: GesturePrimitive,
    cast_direction: Option<Vec2>,
}

#[derive(Debug, Copy, Clone)]
struct StrokeMetrics {
    path_length: f32,
    direct_distance: f32,
    min: Vec2,
    max: Vec2,
    first: Vec2,
    last: Vec2,
}

pub(crate) fn spell_book_entries() -> &'static [SpellBookEntry] {
    SPELL_BOOK_ENTRIES
}

pub(crate) fn format_primitive_sequence(sequence: &[GesturePrimitive]) -> String {
    sequence
        .iter()
        .map(|primitive| primitive.label())
        .collect::<Vec<_>>()
        .join(" -> ")
}

pub(crate) fn collect_drag_stroke_samples(
    mut drag_stroke_samples: MessageReader<DragStrokeSample>,
    mut stroke: ResMut<GestureStroke>,
) {
    for sample in drag_stroke_samples.read() {
        if stroke
            .points
            .last()
            .is_none_or(|last| last.distance(sample.screen_position) > 1.0)
        {
            stroke.points.push(sample.screen_position);
        }
    }
}

pub(crate) fn recognize_completed_strokes(
    mut fast_drag_ended: MessageReader<FastDragEnded>,
    mut stroke: ResMut<GestureStroke>,
    mut detected_primitives: MessageWriter<GesturePrimitiveDetected>,
) {
    for _ in fast_drag_ended.read() {
        if let Some(detected) = recognize_stroke_primitive(&stroke.points) {
            detected_primitives.write(detected);
        }

        stroke.points.clear();
    }
}

pub(crate) fn recognize_gesture_sequences(
    time: Res<Time>,
    settings: Res<GestureSequenceSettings>,
    mut state: ResMut<GestureSequenceState>,
    mut primitives: MessageReader<GesturePrimitiveDetected>,
    mut detected_gestures: MessageWriter<GestureDetected>,
) {
    state.elapsed_since_last_token += time.delta_secs();
    if state.elapsed_since_last_token > settings.max_gap_secs {
        if let Some(kind) = combo_for_tokens(&state.tokens) {
            emit_detected(kind, &state.tokens, &mut detected_gestures);
        }
        state.tokens.clear();
    }

    for primitive in primitives.read() {
        info!("Gesture primitive: {}", primitive.primitive.label());
        accept_sequence_token(
            SequenceToken {
                primitive: primitive.primitive,
                cast_direction: primitive.cast_direction,
            },
            &mut state,
            &mut detected_gestures,
        );
    }
}

fn accept_sequence_token(
    token: SequenceToken,
    state: &mut GestureSequenceState,
    detected_gestures: &mut MessageWriter<GestureDetected>,
) {
    let pending_combo = combo_for_tokens(&state.tokens);
    state.elapsed_since_last_token = 0.0;

    state.tokens.push(token);
    if state.tokens.len() > MAX_SEQUENCE_LEN {
        state.tokens.remove(0);
    }

    if let Some(kind) = combo_for_tokens(&state.tokens) {
        if !has_longer_combo_prefix(&state.tokens) {
            emit_detected(kind, &state.tokens, detected_gestures);
            state.tokens.clear();
        }
        return;
    }

    if !is_combo_prefix(&state.tokens) {
        if let Some(kind) = pending_combo {
            let previous_tokens = state.tokens[..state.tokens.len() - 1].to_vec();
            let fresh_token = *state.tokens.last().unwrap();
            emit_detected(kind, &previous_tokens, detected_gestures);
            state.tokens.clear();
            state.tokens.push(fresh_token);
        }
    }

    while !state.tokens.is_empty() && !is_combo_prefix(&state.tokens) {
        state.tokens.remove(0);
    }
}

fn emit_detected(
    kind: GestureKind,
    tokens: &[SequenceToken],
    detected_gestures: &mut MessageWriter<GestureDetected>,
) {
    info!(
        "Gesture combo: {} ({})",
        kind.label(),
        format_primitive_sequence(
            &tokens
                .iter()
                .map(|token| token.primitive)
                .collect::<Vec<_>>()
        )
    );
    detected_gestures.write(GestureDetected {
        kind,
        cast_direction: tokens.iter().rev().find_map(|token| token.cast_direction),
    });
}

fn combo_for_tokens(tokens: &[SequenceToken]) -> Option<GestureKind> {
    SPELL_COMBOS
        .iter()
        .find(|combo| sequence_matches_tokens(combo.sequence, tokens))
        .map(|combo| combo.kind)
}

fn is_combo_prefix(tokens: &[SequenceToken]) -> bool {
    SPELL_COMBOS.iter().any(|combo| {
        combo.sequence.len() >= tokens.len()
            && sequence_matches_tokens_prefix(combo.sequence, tokens)
    })
}

fn has_longer_combo_prefix(tokens: &[SequenceToken]) -> bool {
    SPELL_COMBOS.iter().any(|combo| {
        combo.sequence.len() > tokens.len()
            && sequence_matches_tokens_prefix(combo.sequence, tokens)
    })
}

fn sequence_matches_tokens(sequence: &[GesturePrimitive], tokens: &[SequenceToken]) -> bool {
    sequence.len() == tokens.len() && sequence_matches_tokens_prefix(sequence, tokens)
}

fn sequence_matches_tokens_prefix(sequence: &[GesturePrimitive], tokens: &[SequenceToken]) -> bool {
    tokens
        .iter()
        .zip(sequence.iter())
        .all(|(token, primitive)| token.primitive == *primitive)
}

fn recognize_stroke_primitive(points: &[Vec2]) -> Option<GesturePrimitiveDetected> {
    let metrics = StrokeMetrics::from_points(points)?;

    if is_circle(points, metrics) {
        return Some(GesturePrimitiveDetected {
            primitive: GesturePrimitive::Circle,
            cast_direction: None,
        });
    }

    if is_turn_180(points, metrics) {
        return Some(GesturePrimitiveDetected {
            primitive: GesturePrimitive::Turn180,
            cast_direction: farthest_excursion_direction(points, metrics),
        });
    }

    if is_stroke(metrics) {
        return Some(GesturePrimitiveDetected {
            primitive: GesturePrimitive::Stroke,
            cast_direction: screen_delta_to_world_direction(metrics.last - metrics.first),
        });
    }

    None
}

impl StrokeMetrics {
    fn from_points(points: &[Vec2]) -> Option<Self> {
        let (&first, rest) = points.split_first()?;
        let &last = points.last()?;
        if rest.is_empty() {
            return None;
        }

        let mut min = first;
        let mut max = first;
        let mut path_length = 0.0;
        let mut previous = first;

        for &point in rest {
            min = min.min(point);
            max = max.max(point);
            path_length += previous.distance(point);
            previous = point;
        }

        Some(Self {
            path_length,
            direct_distance: first.distance(last),
            min,
            max,
            first,
            last,
        })
    }

    fn center(self) -> Vec2 {
        (self.min + self.max) * 0.5
    }

    fn size(self) -> Vec2 {
        self.max - self.min
    }
}

fn is_stroke(metrics: StrokeMetrics) -> bool {
    metrics.path_length >= MIN_STROKE_LENGTH
        && metrics.direct_distance >= MIN_STROKE_LENGTH * 0.76
        && metrics.direct_distance / metrics.path_length.max(1.0) >= 0.76
}

fn is_turn_180(points: &[Vec2], metrics: StrokeMetrics) -> bool {
    if points.len() < 5 || metrics.path_length < MIN_TURN_PATH_LENGTH {
        return false;
    }

    let Some((farthest_index, farthest_distance)) = farthest_point_from_start(points, metrics)
    else {
        return false;
    };

    if farthest_distance < MIN_TURN_SPAN {
        return false;
    }

    let outward_length = path_length(&points[..=farthest_index]);
    let return_length = path_length(&points[farthest_index..]);
    let endpoint_return_ratio = metrics.last.distance(metrics.first) / farthest_distance.max(1.0);
    let out = points[farthest_index] - metrics.first;
    let back = metrics.last - points[farthest_index];
    let reversed = out.length_squared() > 1.0
        && back.length_squared() > 1.0
        && out.normalize().dot(back.normalize()) <= -0.34;

    outward_length >= farthest_distance * 0.78
        && return_length >= farthest_distance * 0.42
        && metrics.path_length >= farthest_distance * 1.36
        && endpoint_return_ratio <= 0.76
        && reversed
}

fn is_circle(points: &[Vec2], metrics: StrokeMetrics) -> bool {
    if points.len() < 12 || metrics.path_length < MIN_CIRCLE_PATH_LENGTH {
        return false;
    }

    let size = metrics.size();
    if size.x < MIN_CIRCLE_DIAMETER || size.y < MIN_CIRCLE_DIAMETER {
        return false;
    }

    let aspect = size.x / size.y.max(1.0);
    if !(0.55..=1.82).contains(&aspect) {
        return false;
    }

    let span = size.max_element();
    if metrics.direct_distance > span * 0.50 {
        return false;
    }

    let Some(features) = circular_features(points, metrics) else {
        return false;
    };

    features.total_angle_abs >= 4.65 && features.radial_error_ratio <= 0.50
}

#[derive(Debug, Copy, Clone)]
struct CircularFeatures {
    total_angle_abs: f32,
    radial_error_ratio: f32,
}

fn circular_features(points: &[Vec2], metrics: StrokeMetrics) -> Option<CircularFeatures> {
    let center = metrics.center();
    let mut radius_total = 0.0;
    let mut radius_count = 0;

    for point in points {
        let radius = point.distance(center);
        if radius > 1.0 {
            radius_total += radius;
            radius_count += 1;
        }
    }

    if radius_count == 0 {
        return None;
    }

    let average_radius = radius_total / radius_count as f32;
    let mut radial_error = 0.0;
    for point in points {
        radial_error += (point.distance(center) - average_radius).abs();
    }
    radial_error /= points.len() as f32;

    let mut total_angle: f32 = 0.0;
    for window in points.windows(2) {
        let from = window[0] - center;
        let to = window[1] - center;
        if from.length_squared() > 1.0 && to.length_squared() > 1.0 {
            total_angle += signed_angle_between(from, to);
        }
    }

    Some(CircularFeatures {
        total_angle_abs: total_angle.abs(),
        radial_error_ratio: radial_error / average_radius.max(1.0),
    })
}

fn farthest_excursion_direction(points: &[Vec2], metrics: StrokeMetrics) -> Option<Vec2> {
    let farthest = points.iter().copied().max_by(|a, b| {
        a.distance_squared(metrics.first)
            .total_cmp(&b.distance_squared(metrics.first))
    })?;
    screen_delta_to_world_direction(farthest - metrics.first)
}

fn farthest_point_from_start(points: &[Vec2], metrics: StrokeMetrics) -> Option<(usize, f32)> {
    points
        .iter()
        .enumerate()
        .map(|(index, point)| (index, point.distance(metrics.first)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
}

fn path_length(points: &[Vec2]) -> f32 {
    points
        .windows(2)
        .map(|window| window[0].distance(window[1]))
        .sum()
}

fn screen_delta_to_world_direction(delta: Vec2) -> Option<Vec2> {
    let world_delta = Vec2::new(delta.x, -delta.y);
    (world_delta.length_squared() > 1.0).then(|| world_delta.normalize())
}

fn signed_angle_between(from: Vec2, to: Vec2) -> f32 {
    let cross = from.x * to.y - from.y * to.x;
    let dot = from.dot(to);
    cross.atan2(dot)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn straight_strokes_ignore_direction_for_recognition() {
        for points in [
            sampled_polyline(&[Vec2::new(80.0, 220.0), Vec2::new(260.0, 220.0)]),
            sampled_polyline(&[Vec2::new(260.0, 220.0), Vec2::new(80.0, 220.0)]),
            sampled_polyline(&[Vec2::new(180.0, 90.0), Vec2::new(180.0, 280.0)]),
            sampled_polyline(&[Vec2::new(180.0, 280.0), Vec2::new(180.0, 90.0)]),
        ] {
            let detected = recognize_stroke_primitive(&points).expect("stroke should be detected");

            assert_eq!(detected.primitive, GesturePrimitive::Stroke);
            assert!(detected.cast_direction.is_some());
        }
    }

    #[test]
    fn turn_180_accepts_all_cardinal_orientations() {
        for points in [
            sampled_polyline(&[
                Vec2::new(220.0, 116.0),
                Vec2::new(224.0, 318.0),
                Vec2::new(216.0, 134.0),
            ]),
            sampled_polyline(&[
                Vec2::new(220.0, 318.0),
                Vec2::new(224.0, 116.0),
                Vec2::new(216.0, 300.0),
            ]),
            sampled_polyline(&[
                Vec2::new(92.0, 220.0),
                Vec2::new(318.0, 224.0),
                Vec2::new(108.0, 216.0),
            ]),
            sampled_polyline(&[
                Vec2::new(318.0, 220.0),
                Vec2::new(92.0, 224.0),
                Vec2::new(300.0, 216.0),
            ]),
        ] {
            let detected = recognize_stroke_primitive(&points).expect("180 should be detected");

            assert_eq!(detected.primitive, GesturePrimitive::Turn180);
            assert!(detected.cast_direction.is_some());
        }
    }

    #[test]
    fn circle_is_detected_as_simple_primitive() {
        let detected =
            recognize_stroke_primitive(&circle_points()).expect("circle should be detected");

        assert_eq!(detected.primitive, GesturePrimitive::Circle);
        assert!(detected.cast_direction.is_none());
    }

    #[test]
    fn open_arc_is_not_a_circle_or_spell_primitive() {
        let points = (0..42)
            .map(|index| {
                let t = index as f32 / 41.0 * std::f32::consts::TAU * 0.62;
                Vec2::new(230.0 + t.cos() * 102.0, 230.0 + t.sin() * 102.0)
            })
            .collect::<Vec<_>>();

        assert!(recognize_stroke_primitive(&points).is_none());
    }

    #[test]
    fn spell_combos_match_expected_sequences() {
        assert_eq!(
            combo_for_primitives(FAN_KNIVES_COMBO),
            Some(GestureKind::FanKnives)
        );
        assert_eq!(
            combo_for_primitives(PRISM_BEAM_COMBO),
            Some(GestureKind::PrismBeam)
        );
        assert_eq!(
            combo_for_primitives(METEOR_BLOOM_COMBO),
            Some(GestureKind::MeteorBloom)
        );
        assert!(has_longer_combo_prefix(&tokens_for_primitives(
            HASTE_GLYPH_COMBO
        )));
        assert!(!has_longer_combo_prefix(&tokens_for_primitives(
            METEOR_BLOOM_COMBO
        )));
    }

    fn combo_for_primitives(sequence: &[GesturePrimitive]) -> Option<GestureKind> {
        let tokens = tokens_for_primitives(sequence);
        combo_for_tokens(&tokens)
    }

    fn tokens_for_primitives(sequence: &[GesturePrimitive]) -> Vec<SequenceToken> {
        sequence
            .iter()
            .copied()
            .map(|primitive| SequenceToken {
                primitive,
                cast_direction: None,
            })
            .collect()
    }

    fn circle_points() -> Vec<Vec2> {
        (0..=72)
            .map(|index| {
                let t = index as f32 / 72.0 * std::f32::consts::TAU;
                let radius = 104.0 + (t * 5.0).sin() * 3.5;
                Vec2::new(240.0 + t.cos() * radius, 230.0 + t.sin() * radius)
            })
            .collect()
    }

    fn sampled_polyline(corners: &[Vec2]) -> Vec<Vec2> {
        let mut points = Vec::new();
        for window in corners.windows(2) {
            let start = window[0];
            let end = window[1];
            for step in 0..=14 {
                let t = step as f32 / 14.0;
                points.push(start.lerp(end, t));
            }
        }
        points
    }
}
