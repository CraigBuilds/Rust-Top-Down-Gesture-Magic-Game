use bevy::prelude::*;

pub(crate) fn seek(position: Vec2, target: Vec2) -> Vec2 {
    direction_or_zero(target - position)
}

pub(crate) fn arrive(position: Vec2, target: Vec2, slowing_radius: f32) -> Vec2 {
    let to_target = target - position;
    let distance = to_target.length();
    if distance <= f32::EPSILON {
        return Vec2::ZERO;
    }

    let speed_scale = (distance / slowing_radius.max(1.0)).clamp(0.0, 1.0);
    to_target / distance * speed_scale
}

pub(crate) fn separation(
    position: Vec2,
    neighbors: impl IntoIterator<Item = Vec2>,
    desired_spacing: f32,
) -> Vec2 {
    let mut force = Vec2::ZERO;
    let spacing_squared = desired_spacing * desired_spacing;

    for neighbor in neighbors {
        let offset = position - neighbor;
        let distance_squared = offset.length_squared();
        if distance_squared <= f32::EPSILON || distance_squared > spacing_squared {
            continue;
        }

        force += offset.normalize() / distance_squared.sqrt().max(1.0);
    }

    force.clamp_length_max(1.0)
}

pub(crate) fn blend(weighted_behaviors: impl IntoIterator<Item = (Vec2, f32)>) -> Vec2 {
    weighted_behaviors
        .into_iter()
        .fold(Vec2::ZERO, |total, (behavior, weight)| {
            total + behavior * weight
        })
        .clamp_length_max(1.0)
}

fn direction_or_zero(value: Vec2) -> Vec2 {
    if value.length_squared() <= f32::EPSILON {
        Vec2::ZERO
    } else {
        value.normalize()
    }
}
