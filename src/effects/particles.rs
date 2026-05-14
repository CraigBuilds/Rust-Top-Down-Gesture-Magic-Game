use bevy::prelude::*;

const PARTICLE_Z: f32 = 72.0;

#[derive(Resource)]
pub(super) struct ParticleAssets {
    particle_mesh: Handle<Mesh>,
}

#[derive(Message, Debug, Copy, Clone)]
pub(crate) struct ParticleBurst {
    pub position: Vec2,
    pub color: Color,
    pub count: u16,
    pub speed: f32,
    pub spread_radius: f32,
    pub particle_radius: f32,
    pub lifetime_secs: f32,
}

impl ParticleBurst {
    pub(crate) fn small(position: Vec2, color: Color) -> Self {
        Self {
            position,
            color,
            count: 18,
            speed: 145.0,
            spread_radius: 18.0,
            particle_radius: 3.0,
            lifetime_secs: 0.32,
        }
    }

    pub(crate) fn medium(position: Vec2, color: Color) -> Self {
        Self {
            position,
            color,
            count: 42,
            speed: 230.0,
            spread_radius: 42.0,
            particle_radius: 4.0,
            lifetime_secs: 0.48,
        }
    }

    pub(crate) fn large(position: Vec2, color: Color) -> Self {
        Self {
            position,
            color,
            count: 84,
            speed: 340.0,
            spread_radius: 72.0,
            particle_radius: 5.0,
            lifetime_secs: 0.68,
        }
    }
}

#[derive(Component)]
#[require(Transform, Visibility, Mesh2d, MeshMaterial2d<ColorMaterial>)]
pub(super) struct MagicParticle {
    velocity: Vec2,
    age_secs: f32,
    lifetime_secs: f32,
    base_radius: f32,
    base_color: Color,
}

pub(super) fn setup_particle_assets(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    commands.insert_resource(ParticleAssets {
        particle_mesh: meshes.add(Circle::new(1.0)),
    });
}

pub(super) fn spawn_particle_bursts(
    mut commands: Commands,
    assets: Option<Res<ParticleAssets>>,
    mut bursts: MessageReader<ParticleBurst>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let Some(assets) = assets else {
        bursts.clear();
        return;
    };

    for burst in bursts.read() {
        for index in 0..burst.count {
            let seed = particle_seed(burst.position, index);
            let direction = Vec2::from_angle(unit(seed) * std::f32::consts::TAU);
            let radius = unit(seed.rotate_left(7)) * burst.spread_radius;
            let speed = burst.speed * (0.45 + unit(seed.rotate_left(13)) * 0.75);
            let start = burst.position + direction * radius;

            let mut particle = commands.spawn(MagicParticle {
                velocity: direction * speed,
                age_secs: 0.0,
                lifetime_secs: burst.lifetime_secs * (0.75 + unit(seed.rotate_left(19)) * 0.45),
                base_radius: burst.particle_radius * (0.65 + unit(seed.rotate_left(23)) * 0.8),
                base_color: burst.color,
            });
            particle.insert(Mesh2d(assets.particle_mesh.clone()));
            particle.insert(MeshMaterial2d(materials.add(burst.color)));
            particle.insert(Transform {
                translation: Vec3::new(start.x, start.y, PARTICLE_Z),
                scale: Vec3::splat(burst.particle_radius),
                ..default()
            });
        }
    }
}

pub(super) fn update_particles(
    time: Res<Time>,
    mut commands: Commands,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut particles: Query<(
        Entity,
        &mut MagicParticle,
        &mut Transform,
        &MeshMaterial2d<ColorMaterial>,
    )>,
) {
    for (entity, mut particle, mut transform, material) in &mut particles {
        particle.age_secs += time.delta_secs();
        if particle.age_secs >= particle.lifetime_secs {
            commands.entity(entity).despawn();
            continue;
        }

        let progress = particle.age_secs / particle.lifetime_secs;
        transform.translation.x += particle.velocity.x * time.delta_secs();
        transform.translation.y += particle.velocity.y * time.delta_secs();
        transform.scale = Vec3::splat(particle.base_radius * (1.0 - progress * 0.55));

        if let Some(material) = materials.get_mut(&material.0) {
            material.color = particle
                .base_color
                .with_alpha((1.0 - progress).clamp(0.0, 1.0));
        }
    }
}

fn particle_seed(position: Vec2, index: u16) -> u32 {
    let mut hash = position.x.to_bits().wrapping_mul(0x9E37_79B9);
    hash ^= position.y.to_bits().rotate_left(9);
    hash ^= (index as u32).wrapping_mul(0x85EB_CA6B);
    hash ^= hash >> 16;
    hash = hash.wrapping_mul(0xC2B2_AE35);
    hash ^ (hash >> 13)
}

fn unit(seed: u32) -> f32 {
    seed as f32 / u32::MAX as f32
}
