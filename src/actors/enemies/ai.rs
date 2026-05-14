use bevy::prelude::*;

use crate::actors::enemies::components::{
    ENEMY_PERSONAL_SPACE, ENEMY_SEPARATION_RADIUS, Enemy, EnemyBrain, EnemyKind, EnemyLeash,
    EnemyMode, EnemyMovement,
};
use crate::actors::player::Player;
use crate::actors::steering_behaviors;

pub(super) fn steer_enemies(
    time: Res<Time>,
    player: Query<&Transform, (With<Player>, Without<Enemy>)>,
    mut enemies: Query<
        (
            Entity,
            &EnemyMovement,
            &mut EnemyBrain,
            Option<&EnemyLeash>,
            &mut Transform,
        ),
        (With<Enemy>, Without<Player>),
    >,
) {
    let Ok(player_transform) = player.single() else {
        return;
    };

    let player_position = player_transform.translation.truncate();
    let enemy_positions: Vec<(Entity, Vec2)> = enemies
        .iter()
        .map(|(entity, _, _, _, transform)| (entity, transform.translation.truncate()))
        .collect();

    for (entity, movement, mut brain, leash, mut transform) in &mut enemies {
        let position = transform.translation.truncate();
        let distance_to_player = position.distance(player_position);
        let can_engage_player = leash.is_none_or(|leash| {
            player_position.distance(leash.center) <= leash.radius
                && position.distance(leash.center) <= leash.radius
        });

        if can_engage_player {
            update_enemy_mode(&mut brain, distance_to_player, time.delta_secs());
        } else {
            idle_leashed_enemy(&mut brain, time.delta_secs());
        }

        let neighbor_positions =
            enemy_positions
                .iter()
                .filter_map(|(neighbor_entity, neighbor_position)| {
                    (*neighbor_entity != entity).then_some(*neighbor_position)
                });

        let behavior = leashed_behavior_force(
            &mut brain,
            leash,
            can_engage_player,
            position,
            player_position,
            distance_to_player,
        );
        let separation =
            steering_behaviors::separation(position, neighbor_positions, ENEMY_SEPARATION_RADIUS);
        let personal_space = if can_engage_player && distance_to_player < ENEMY_PERSONAL_SPACE {
            steering_behaviors::seek(player_position, position)
        } else {
            Vec2::ZERO
        };

        let desired =
            steering_behaviors::blend([(behavior, 1.0), (separation, 2.35), (personal_space, 1.8)]);

        let velocity = desired * movement.speed;
        let next_position = clamp_to_leash(position + velocity * time.delta_secs(), leash);
        transform.translation.x = next_position.x;
        transform.translation.y = next_position.y;
    }
}

fn idle_leashed_enemy(brain: &mut EnemyBrain, delta_secs: f32) {
    brain.phase += delta_secs * brain.orbit_direction * 0.65;
    brain.mode = EnemyMode::Advance;
    brain.mode_timer = brain.mode_timer.max(0.25);
}

fn update_enemy_mode(brain: &mut EnemyBrain, distance_to_player: f32, delta_secs: f32) {
    brain.phase += delta_secs * brain.orbit_direction * 1.15;
    brain.mode_timer -= delta_secs;

    if distance_to_player < ENEMY_PERSONAL_SPACE {
        brain.mode = EnemyMode::Retreat;
        brain.mode_timer = brain.mode_timer.max(0.32);
        return;
    }

    if brain.mode_timer > 0.0 {
        return;
    }

    match brain.kind {
        EnemyKind::Gloomling => set_stalker_mode(brain, distance_to_player),
        EnemyKind::Skitter => set_flanker_mode(brain),
        EnemyKind::EmberBrute => set_charger_mode(brain),
        EnemyKind::MireWisp => set_skirmisher_mode(brain, distance_to_player),
    }
}

fn set_stalker_mode(brain: &mut EnemyBrain, distance_to_player: f32) {
    brain.mode = if distance_to_player > brain.preferred_range + 40.0 {
        EnemyMode::Advance
    } else {
        EnemyMode::Orbit
    };
    brain.mode_timer = 0.9;
}

fn set_flanker_mode(brain: &mut EnemyBrain) {
    brain.mode = if brain.mode == EnemyMode::Orbit {
        EnemyMode::Advance
    } else {
        EnemyMode::Orbit
    };
    brain.mode_timer = 1.15;
}

fn set_charger_mode(brain: &mut EnemyBrain) {
    brain.mode = match brain.mode {
        EnemyMode::WindUp => EnemyMode::Charge,
        EnemyMode::Charge => EnemyMode::Retreat,
        _ => EnemyMode::WindUp,
    };
    brain.mode_timer = match brain.mode {
        EnemyMode::WindUp => 0.55,
        EnemyMode::Charge => 0.35,
        EnemyMode::Retreat => 0.75,
        _ => 0.8,
    };
}

fn set_skirmisher_mode(brain: &mut EnemyBrain, distance_to_player: f32) {
    brain.mode = if distance_to_player < brain.preferred_range {
        EnemyMode::Retreat
    } else {
        EnemyMode::Orbit
    };
    brain.mode_timer = 0.65;
}

fn behavior_force(
    brain: &mut EnemyBrain,
    position: Vec2,
    player_position: Vec2,
    distance_to_player: f32,
) -> Vec2 {
    match brain.mode {
        EnemyMode::Advance => {
            steering_behaviors::arrive(position, player_position, brain.preferred_range)
        }
        EnemyMode::Orbit => {
            let flank_offset =
                Vec2::from_angle(brain.phase) * brain.preferred_range * brain.orbit_direction;
            steering_behaviors::arrive(position, player_position + flank_offset, 92.0)
        }
        EnemyMode::Retreat => steering_behaviors::seek(player_position, position),
        EnemyMode::WindUp => wind_up_force(brain, position, player_position),
        EnemyMode::Charge => charge_force(brain, position, player_position, distance_to_player),
    }
}

fn leashed_behavior_force(
    brain: &mut EnemyBrain,
    leash: Option<&EnemyLeash>,
    can_engage_player: bool,
    position: Vec2,
    player_position: Vec2,
    distance_to_player: f32,
) -> Vec2 {
    let Some(leash) = leash else {
        return behavior_force(brain, position, player_position, distance_to_player);
    };

    let distance_to_center = position.distance(leash.center);
    if !can_engage_player || distance_to_center > leash.radius * 0.82 {
        return steering_behaviors::arrive(position, leash.center, ENEMY_PERSONAL_SPACE);
    }

    behavior_force(brain, position, player_position, distance_to_player)
}

fn clamp_to_leash(position: Vec2, leash: Option<&EnemyLeash>) -> Vec2 {
    let Some(leash) = leash else {
        return position;
    };

    let offset = position - leash.center;
    let distance = offset.length();
    if distance <= leash.radius {
        position
    } else if distance <= f32::EPSILON {
        leash.center
    } else {
        leash.center + offset / distance * leash.radius
    }
}

fn wind_up_force(brain: &EnemyBrain, position: Vec2, player_position: Vec2) -> Vec2 {
    let tangent = tangent_to_player(position, player_position, brain.orbit_direction);
    steering_behaviors::blend([
        (steering_behaviors::seek(player_position, position), 0.8),
        (tangent, 0.45),
    ])
}

fn charge_force(
    brain: &mut EnemyBrain,
    position: Vec2,
    player_position: Vec2,
    distance_to_player: f32,
) -> Vec2 {
    if distance_to_player < ENEMY_PERSONAL_SPACE * 0.75 {
        brain.mode = EnemyMode::Retreat;
        brain.mode_timer = 0.6;
    }

    steering_behaviors::seek(position, player_position)
}

fn tangent_to_player(position: Vec2, player_position: Vec2, direction: f32) -> Vec2 {
    let to_player = player_position - position;
    if to_player.length_squared() <= f32::EPSILON {
        return Vec2::ZERO;
    }

    let normalized = to_player.normalize();
    Vec2::new(-normalized.y, normalized.x) * direction
}
