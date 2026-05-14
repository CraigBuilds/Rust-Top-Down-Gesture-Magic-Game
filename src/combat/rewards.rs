use bevy::prelude::*;

use crate::actors::player::Player;
use crate::art::palette;
use crate::effects::particles::ParticleBurst;
use crate::hud::HudState;

const EXPERIENCE_Z: f32 = 46.0;
const EXPERIENCE_RADIUS: f32 = 5.5;
const EXPERIENCE_PER_SHARD: u32 = 5;
const MAX_EXPERIENCE_SHARDS: u32 = 6;
const EXPERIENCE_ATTRACTION_RADIUS: f32 = 210.0;
const EXPERIENCE_COLLECT_RADIUS: f32 = 30.0;
const EXPERIENCE_MIN_ATTRACT_SPEED: f32 = 220.0;
const EXPERIENCE_MAX_ATTRACT_SPEED: f32 = 640.0;
const EXPERIENCE_IDLE_DRAG: f32 = 5.5;
const EXPERIENCE_LIFETIME_SECS: f32 = 90.0;
const EXPERIENCE_FADE_SECS: f32 = 10.0;

#[derive(Resource)]
pub(super) struct ExperienceAssets {
    drop_mesh: Handle<Mesh>,
}

#[derive(Message, Debug, Copy, Clone)]
pub(crate) struct ExperienceDropRequested {
    pub position: Vec2,
    pub amount: u32,
}

#[derive(Component)]
#[require(Transform, Visibility, Mesh2d, MeshMaterial2d<ColorMaterial>)]
pub(super) struct ExperienceDrop {
    amount: u32,
    velocity: Vec2,
    age_secs: f32,
    phase: f32,
}

pub(super) fn setup_experience_assets(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    commands.insert_resource(ExperienceAssets {
        drop_mesh: meshes.add(Circle::new(1.0)),
    });
}

pub(super) fn spawn_requested_experience_drops(
    mut commands: Commands,
    assets: Option<Res<ExperienceAssets>>,
    mut requests: MessageReader<ExperienceDropRequested>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let Some(assets) = assets else {
        requests.clear();
        return;
    };

    for request in requests.read() {
        spawn_experience_drops(
            &mut commands,
            &assets,
            &mut materials,
            request.position,
            request.amount,
        );
    }
}

pub(super) fn update_experience_drops(
    time: Res<Time>,
    mut commands: Commands,
    mut hud: ResMut<HudState>,
    player: Query<&Transform, With<Player>>,
    mut drops: Query<
        (
            Entity,
            &mut ExperienceDrop,
            &mut Transform,
            &MeshMaterial2d<ColorMaterial>,
        ),
        Without<Player>,
    >,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut particle_bursts: MessageWriter<ParticleBurst>,
) {
    let Ok(player) = player.single() else {
        return;
    };

    let delta_secs = time.delta_secs();
    let player_position = player.translation.truncate();

    for (entity, mut drop, mut transform, material) in &mut drops {
        drop.age_secs += delta_secs;
        if drop.age_secs >= EXPERIENCE_LIFETIME_SECS {
            commands.entity(entity).despawn();
            continue;
        }

        let position = transform.translation.truncate();
        let to_player = player_position - position;
        let distance_to_player = to_player.length();

        if distance_to_player <= EXPERIENCE_COLLECT_RADIUS {
            hud.experience = hud.experience.saturating_add(drop.amount);
            particle_bursts.write(ParticleBurst {
                position,
                color: palette::EXPERIENCE,
                count: 9,
                speed: 135.0,
                spread_radius: 12.0,
                particle_radius: 2.5,
                lifetime_secs: 0.24,
            });
            commands.entity(entity).despawn();
            continue;
        }

        if distance_to_player <= EXPERIENCE_ATTRACTION_RADIUS && distance_to_player > f32::EPSILON {
            let pull = 1.0 - distance_to_player / EXPERIENCE_ATTRACTION_RADIUS;
            let speed = EXPERIENCE_MIN_ATTRACT_SPEED
                + (EXPERIENCE_MAX_ATTRACT_SPEED - EXPERIENCE_MIN_ATTRACT_SPEED) * pull;
            let target_velocity = to_player / distance_to_player * speed;
            drop.velocity = drop
                .velocity
                .lerp(target_velocity, (10.0 * delta_secs).min(1.0));
        } else {
            drop.velocity = drop
                .velocity
                .lerp(Vec2::ZERO, (EXPERIENCE_IDLE_DRAG * delta_secs).min(1.0));
        }

        transform.translation.x += drop.velocity.x * delta_secs;
        transform.translation.y += drop.velocity.y * delta_secs;

        let pulse = 1.0 + (drop.age_secs * 6.5 + drop.phase).sin() * 0.14;
        transform.scale = Vec3::splat(EXPERIENCE_RADIUS * pulse);

        if let Some(material) = materials.get_mut(&material.0) {
            let fade_start = EXPERIENCE_LIFETIME_SECS - EXPERIENCE_FADE_SECS;
            let fade_alpha = if drop.age_secs <= fade_start {
                1.0
            } else {
                1.0 - (drop.age_secs - fade_start) / EXPERIENCE_FADE_SECS
            };
            material.color =
                palette::EXPERIENCE.with_alpha((0.84 + pulse * 0.08) * fade_alpha.clamp(0.0, 1.0));
        }
    }
}

fn spawn_experience_drops(
    commands: &mut Commands,
    assets: &ExperienceAssets,
    materials: &mut Assets<ColorMaterial>,
    position: Vec2,
    total_amount: u32,
) {
    if total_amount == 0 {
        return;
    }

    let shard_count = experience_shard_count(total_amount);
    for index in 0..shard_count {
        let amount = experience_shard_amount(total_amount, index, shard_count);
        if amount == 0 {
            continue;
        }

        let seed = experience_seed(position, index);
        let direction = Vec2::from_angle(unit(seed) * std::f32::consts::TAU);
        let offset = direction * (10.0 + unit(seed.rotate_left(9)) * 22.0);
        let velocity = direction * (70.0 + unit(seed.rotate_left(17)) * 120.0);

        let mut drop = commands.spawn(ExperienceDrop {
            amount,
            velocity,
            age_secs: 0.0,
            phase: unit(seed.rotate_left(23)) * std::f32::consts::TAU,
        });
        drop.insert(Mesh2d(assets.drop_mesh.clone()));
        drop.insert(MeshMaterial2d(materials.add(palette::EXPERIENCE)));
        drop.insert(Transform {
            translation: Vec3::new(position.x + offset.x, position.y + offset.y, EXPERIENCE_Z),
            scale: Vec3::splat(EXPERIENCE_RADIUS),
            ..default()
        });
    }
}

fn experience_shard_count(total_amount: u32) -> u32 {
    total_amount
        .div_ceil(EXPERIENCE_PER_SHARD)
        .clamp(1, MAX_EXPERIENCE_SHARDS)
}

fn experience_shard_amount(total_amount: u32, index: u32, shard_count: u32) -> u32 {
    total_amount / shard_count + u32::from(index < total_amount % shard_count)
}

fn experience_seed(position: Vec2, index: u32) -> u32 {
    let mut hash = position.x.to_bits().wrapping_mul(0x9E37_79B9);
    hash ^= position.y.to_bits().rotate_left(11);
    hash ^= index.wrapping_mul(0x85EB_CA6B);
    hash ^= hash >> 16;
    hash = hash.wrapping_mul(0xC2B2_AE35);
    hash ^ (hash >> 13)
}

fn unit(seed: u32) -> f32 {
    seed as f32 / u32::MAX as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn experience_shards_preserve_total_amount() {
        for total_amount in 1..80 {
            let shard_count = experience_shard_count(total_amount);
            let distributed = (0..shard_count)
                .map(|index| experience_shard_amount(total_amount, index, shard_count))
                .sum::<u32>();

            assert_eq!(distributed, total_amount);
            assert!(shard_count <= MAX_EXPERIENCE_SHARDS);
        }
    }
}
