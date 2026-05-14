use bevy::prelude::*;

use crate::actors::enemies::{Enemy, EnemyHealth, EnemyProfile};
use crate::actors::player::Player;
use crate::art::palette;
use crate::combat::rewards::ExperienceDropRequested;
use crate::combat::status_effects::{self, BurnSpec, BurnStatus, PlayerStatusEffects};
use crate::effects::blood::BloodSplatRequested;
use crate::effects::particles::ParticleBurst;
use crate::hud::HudState;
use crate::input::control_mode::{AimPointer, PlayerControlMode};

const PROJECTILE_Z: f32 = 42.0;
const EFFECT_Z: f32 = 38.0;
const BEAM_Z: f32 = 41.0;
const FLAME_Z: f32 = 39.0;
const ROCKET_Z: f32 = 43.0;
const ORB_Z: f32 = 40.0;
const WARD_Z: f32 = 37.0;
const METEOR_Z: f32 = 45.0;
const ENEMY_HIT_RADIUS: f32 = 22.0;
const ENEMY_SCORE_VALUE: u32 = 10;

#[derive(Resource, Debug, Copy, Clone)]
pub(crate) struct CombatSettings {
    pub auto_range: f32,
    pub auto_fire_interval_secs: f32,
    pub auto_projectile_speed: f32,
    pub auto_projectile_damage: f32,
    pub manual_fire_interval_secs: f32,
    pub manual_projectile_speed: f32,
    pub manual_projectile_damage: f32,
}

impl Default for CombatSettings {
    fn default() -> Self {
        Self {
            auto_range: 420.0,
            auto_fire_interval_secs: 0.85,
            auto_projectile_speed: 540.0,
            auto_projectile_damage: 16.0,
            manual_fire_interval_secs: 0.22,
            manual_projectile_speed: 760.0,
            manual_projectile_damage: 34.0,
        }
    }
}

#[derive(Resource, Debug, Copy, Clone, Default)]
pub(crate) struct AutoFireState {
    fire_delay_remaining: f32,
}

#[derive(Resource, Debug, Copy, Clone, Default)]
pub(crate) struct ManualFireState {
    fire_delay_remaining: f32,
}

#[derive(Resource)]
pub(crate) struct CombatAssets {
    auto_projectile_mesh: Handle<Mesh>,
    power_projectile_mesh: Handle<Mesh>,
    area_effect_mesh: Handle<Mesh>,
    beam_mesh: Handle<Mesh>,
    flame_patch_mesh: Handle<Mesh>,
    rocket_mesh: Handle<Mesh>,
    orb_mesh: Handle<Mesh>,
    ward_mesh: Handle<Mesh>,
    meteor_mesh: Handle<Mesh>,
}

#[derive(Component)]
#[require(Transform, Visibility, Mesh2d, MeshMaterial2d<ColorMaterial>)]
pub(crate) struct MagicProjectile {
    velocity: Vec2,
    damage: f32,
    hit_radius: f32,
    lifetime_secs: f32,
    age_secs: f32,
    base_color: Color,
    pierces_remaining: u8,
    hit_entities: Vec<Entity>,
}

#[derive(Component)]
#[require(Transform, Visibility, Mesh2d, MeshMaterial2d<ColorMaterial>)]
pub(crate) struct MagicAreaEffect {
    radius: f32,
    damage: f32,
    lifetime_secs: f32,
    age_secs: f32,
    applied: bool,
    base_color: Color,
}

#[derive(Component)]
#[require(Transform, Visibility, Mesh2d, MeshMaterial2d<ColorMaterial>)]
pub(crate) struct MagicBeam {
    direction: Vec2,
    length: f32,
    width: f32,
    damage: f32,
    lifetime_secs: f32,
    age_secs: f32,
    applied: bool,
    base_color: Color,
}

#[derive(Component)]
pub(crate) struct MagicRepeater {
    origin: Vec2,
    direction: Vec2,
    shots_remaining: u8,
    shots_fired: u8,
    interval_secs: f32,
    timer_secs: f32,
    spread_step: f32,
    projectile: ProjectileSpec,
}

#[derive(Component)]
#[require(Transform, Visibility, Mesh2d, MeshMaterial2d<ColorMaterial>)]
pub(crate) struct MagicFlamePatch {
    radius: f32,
    damage: f32,
    lifetime_secs: f32,
    age_secs: f32,
    tick_interval_secs: f32,
    tick_timer_secs: f32,
    burn: BurnSpec,
    base_color: Color,
}

#[derive(Component)]
#[require(Transform, Visibility, Mesh2d, MeshMaterial2d<ColorMaterial>)]
pub(crate) struct MagicRocket {
    velocity: Vec2,
    speed: f32,
    turn_strength: f32,
    damage: f32,
    hit_radius: f32,
    explosion_radius: f32,
    lifetime_secs: f32,
    age_secs: f32,
    explode_now: bool,
    base_color: Color,
}

#[derive(Component)]
#[require(Transform, Visibility, Mesh2d, MeshMaterial2d<ColorMaterial>)]
pub(crate) struct MagicOrb {
    velocity: Vec2,
    radius: f32,
    damage_per_tick: f32,
    tick_interval_secs: f32,
    tick_timer_secs: f32,
    lifetime_secs: f32,
    age_secs: f32,
    base_color: Color,
}

#[derive(Component)]
#[require(Transform, Visibility, Mesh2d, MeshMaterial2d<ColorMaterial>)]
pub(crate) struct MagicWard {
    radius: f32,
    lifetime_secs: f32,
    age_secs: f32,
    base_color: Color,
}

#[derive(Component)]
#[require(Transform, Visibility, Mesh2d, MeshMaterial2d<ColorMaterial>)]
pub(crate) struct MagicMeteor {
    radius: f32,
    damage: f32,
    delay_secs: f32,
    age_secs: f32,
    armed: bool,
    base_color: Color,
}

#[derive(Debug, Copy, Clone)]
pub(crate) struct ProjectileSpec {
    pub speed: f32,
    pub damage: f32,
    pub hit_radius: f32,
    pub lifetime_secs: f32,
    pub color: Color,
    pub mesh: ProjectileMesh,
    pub pierces: u8,
}

#[derive(Debug, Copy, Clone)]
pub(crate) enum ProjectileMesh {
    Auto,
    Power,
}

#[derive(Debug, Copy, Clone)]
pub(crate) struct AreaEffectSpec {
    pub radius: f32,
    pub damage: f32,
    pub lifetime_secs: f32,
    pub color: Color,
}

#[derive(Debug, Copy, Clone)]
pub(crate) struct BeamSpec {
    pub length: f32,
    pub width: f32,
    pub damage: f32,
    pub lifetime_secs: f32,
    pub color: Color,
}

#[derive(Debug, Copy, Clone)]
pub(crate) struct RepeaterSpec {
    pub shots: u8,
    pub interval_secs: f32,
    pub spread_step: f32,
    pub projectile: ProjectileSpec,
}

#[derive(Debug, Copy, Clone)]
pub(crate) struct FlamePatchSpec {
    pub radius: f32,
    pub damage: f32,
    pub lifetime_secs: f32,
    pub tick_interval_secs: f32,
    pub burn: BurnSpec,
    pub color: Color,
}

#[derive(Debug, Copy, Clone)]
pub(crate) struct RocketSpec {
    pub speed: f32,
    pub turn_strength: f32,
    pub damage: f32,
    pub hit_radius: f32,
    pub explosion_radius: f32,
    pub lifetime_secs: f32,
    pub color: Color,
}

#[derive(Debug, Copy, Clone)]
pub(crate) struct OrbSpec {
    pub speed: f32,
    pub radius: f32,
    pub damage_per_tick: f32,
    pub tick_interval_secs: f32,
    pub lifetime_secs: f32,
    pub color: Color,
}

#[derive(Debug, Copy, Clone)]
pub(crate) struct WardVisualSpec {
    pub radius: f32,
    pub lifetime_secs: f32,
    pub color: Color,
}

#[derive(Debug, Copy, Clone)]
pub(crate) struct MeteorSpec {
    pub radius: f32,
    pub damage: f32,
    pub delay_secs: f32,
    pub color: Color,
}

pub(crate) fn setup_combat_assets(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    commands.insert_resource(CombatAssets {
        auto_projectile_mesh: meshes.add(Circle::new(5.0)),
        power_projectile_mesh: meshes.add(Circle::new(8.0)),
        area_effect_mesh: meshes.add(Circle::new(1.0)),
        beam_mesh: meshes.add(Circle::new(1.0)),
        flame_patch_mesh: meshes.add(Circle::new(1.0)),
        rocket_mesh: meshes.add(Circle::new(6.0)),
        orb_mesh: meshes.add(Circle::new(1.0)),
        ward_mesh: meshes.add(Circle::new(1.0)),
        meteor_mesh: meshes.add(Circle::new(1.0)),
    });
}

pub(crate) fn auto_fire_at_enemies(
    time: Res<Time>,
    settings: Res<CombatSettings>,
    combat_assets: Option<Res<CombatAssets>>,
    control_mode: Res<PlayerControlMode>,
    player_status: Res<PlayerStatusEffects>,
    player: Query<&Transform, With<Player>>,
    enemies: Query<&Transform, (With<Enemy>, Without<Player>)>,
    mut state: ResMut<AutoFireState>,
    mut commands: Commands,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    state.fire_delay_remaining = (state.fire_delay_remaining - time.delta_secs()).max(0.0);
    if control_mode.is_aiming() || state.fire_delay_remaining > 0.0 {
        return;
    }

    let (Ok(player), Some(combat_assets)) = (player.single(), combat_assets) else {
        return;
    };

    let player_position = player.translation.truncate();
    let Some(target_position) =
        nearest_enemy_position(player_position, settings.auto_range, enemies.iter())
    else {
        return;
    };

    spawn_projectile(
        &mut commands,
        &combat_assets,
        &mut materials,
        player_position,
        target_position - player_position,
        ProjectileSpec {
            speed: settings.auto_projectile_speed,
            damage: settings.auto_projectile_damage * player_status.damage_multiplier(),
            hit_radius: 10.0,
            lifetime_secs: 1.25,
            color: palette::AUTO_MAGIC,
            mesh: ProjectileMesh::Auto,
            pierces: 0,
        },
    );
    state.fire_delay_remaining = settings.auto_fire_interval_secs;
}

pub(crate) fn manual_fire_aim_spell(
    time: Res<Time>,
    settings: Res<CombatSettings>,
    combat_assets: Option<Res<CombatAssets>>,
    control_mode: Res<PlayerControlMode>,
    player_status: Res<PlayerStatusEffects>,
    aim_pointer: Res<AimPointer>,
    player: Query<&Transform, With<Player>>,
    mut state: ResMut<ManualFireState>,
    mut commands: Commands,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    state.fire_delay_remaining = (state.fire_delay_remaining - time.delta_secs()).max(0.0);
    if !control_mode.is_aiming() || !aim_pointer.pressed || state.fire_delay_remaining > 0.0 {
        return;
    }

    let (Ok(player), Some(combat_assets)) = (player.single(), combat_assets) else {
        return;
    };

    spawn_projectile(
        &mut commands,
        &combat_assets,
        &mut materials,
        player.translation.truncate(),
        aim_pointer.direction,
        ProjectileSpec {
            speed: settings.manual_projectile_speed,
            damage: settings.manual_projectile_damage * player_status.damage_multiplier(),
            hit_radius: 15.0,
            lifetime_secs: 1.55,
            color: palette::POWER_MAGIC,
            mesh: ProjectileMesh::Power,
            pierces: 0,
        },
    );
    state.fire_delay_remaining = settings.manual_fire_interval_secs;
}

pub(crate) fn update_spell_emitters(
    time: Res<Time>,
    combat_assets: Option<Res<CombatAssets>>,
    mut commands: Commands,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut repeaters: Query<(Entity, &mut MagicRepeater)>,
) {
    let Some(combat_assets) = combat_assets else {
        return;
    };

    for (entity, mut repeater) in &mut repeaters {
        repeater.timer_secs -= time.delta_secs();
        while repeater.shots_remaining > 0 && repeater.timer_secs <= 0.0 {
            let spread_index = repeater.shots_fired as i16 % 5 - 2;
            let direction = rotate_vec2(
                repeater.direction,
                repeater.spread_step * spread_index as f32,
            );
            spawn_projectile(
                &mut commands,
                &combat_assets,
                &mut materials,
                repeater.origin,
                direction,
                repeater.projectile,
            );
            repeater.shots_remaining -= 1;
            repeater.shots_fired += 1;
            repeater.timer_secs += repeater.interval_secs;
        }

        if repeater.shots_remaining == 0 {
            commands.entity(entity).despawn();
        }
    }
}

pub(crate) fn move_projectiles(
    time: Res<Time>,
    mut commands: Commands,
    mut projectiles: Query<(Entity, &mut MagicProjectile, &mut Transform)>,
) {
    for (entity, mut projectile, mut transform) in &mut projectiles {
        projectile.age_secs += time.delta_secs();
        if projectile.age_secs >= projectile.lifetime_secs {
            commands.entity(entity).despawn();
            continue;
        }

        transform.translation.x += projectile.velocity.x * time.delta_secs();
        transform.translation.y += projectile.velocity.y * time.delta_secs();
    }
}

pub(crate) fn move_rockets_and_orbs(
    time: Res<Time>,
    enemies: Query<&Transform, (With<Enemy>, Without<MagicRocket>, Without<MagicOrb>)>,
    mut rockets: Query<(&mut MagicRocket, &mut Transform), (Without<Enemy>, Without<MagicOrb>)>,
    mut orbs: Query<(&mut MagicOrb, &mut Transform), (Without<Enemy>, Without<MagicRocket>)>,
) {
    for (mut rocket, mut transform) in &mut rockets {
        if rocket.explode_now {
            continue;
        }

        rocket.age_secs += time.delta_secs();
        if rocket.age_secs >= rocket.lifetime_secs {
            rocket.explode_now = true;
            continue;
        }

        let position = transform.translation.truncate();
        if let Some(target) = nearest_enemy_position(position, 760.0, enemies.iter()) {
            let desired = target - position;
            if desired.length_squared() > f32::EPSILON {
                let turn = (rocket.turn_strength * time.delta_secs()).clamp(0.0, 1.0);
                let velocity = rocket
                    .velocity
                    .lerp(desired.normalize() * rocket.speed, turn);
                rocket.velocity =
                    normalized_or(velocity, rocket.velocity.normalize_or_zero()) * rocket.speed;
            }
        }

        transform.translation.x += rocket.velocity.x * time.delta_secs();
        transform.translation.y += rocket.velocity.y * time.delta_secs();
    }

    for (mut orb, mut transform) in &mut orbs {
        orb.age_secs += time.delta_secs();
        if orb.age_secs >= orb.lifetime_secs {
            continue;
        }

        transform.translation.x += orb.velocity.x * time.delta_secs();
        transform.translation.y += orb.velocity.y * time.delta_secs();
    }
}

pub(crate) fn arm_meteors(time: Res<Time>, mut meteors: Query<&mut MagicMeteor>) {
    for mut meteor in &mut meteors {
        if meteor.armed {
            continue;
        }

        meteor.age_secs += time.delta_secs();
        if meteor.age_secs >= meteor.delay_secs {
            meteor.armed = true;
        }
    }
}

pub(crate) fn damage_enemies_with_projectiles(
    mut commands: Commands,
    mut hud: ResMut<HudState>,
    mut blood_splats: MessageWriter<BloodSplatRequested>,
    mut particle_bursts: MessageWriter<ParticleBurst>,
    mut experience_drops: MessageWriter<ExperienceDropRequested>,
    mut projectiles: Query<(Entity, &mut MagicProjectile, &Transform)>,
    mut enemies: Query<(Entity, &Transform, &mut EnemyHealth, &EnemyProfile), With<Enemy>>,
) {
    for (projectile_entity, mut projectile, projectile_transform) in &mut projectiles {
        let projectile_position = projectile_transform.translation.truncate();
        let mut consumed = false;

        for (enemy_entity, enemy_transform, mut health, profile) in &mut enemies {
            if health.is_empty() || projectile.hit_entities.contains(&enemy_entity) {
                continue;
            }

            let enemy_position = enemy_transform.translation.truncate();
            let hit_distance = projectile.hit_radius + ENEMY_HIT_RADIUS;
            if projectile_position.distance(enemy_position) > hit_distance {
                continue;
            }

            damage_enemy(
                &mut commands,
                &mut hud,
                &mut blood_splats,
                &mut particle_bursts,
                &mut experience_drops,
                enemy_entity,
                enemy_position,
                &mut health,
                *profile,
                projectile.damage,
                Some((projectile_position, projectile.base_color)),
            );
            projectile.hit_entities.push(enemy_entity);

            if projectile.pierces_remaining == 0 {
                consumed = true;
                break;
            }

            projectile.pierces_remaining -= 1;
        }

        if consumed {
            commands.entity(projectile_entity).despawn();
        }
    }
}

pub(crate) fn damage_enemies_with_beams(
    mut commands: Commands,
    mut hud: ResMut<HudState>,
    mut blood_splats: MessageWriter<BloodSplatRequested>,
    mut particle_bursts: MessageWriter<ParticleBurst>,
    mut experience_drops: MessageWriter<ExperienceDropRequested>,
    mut beams: Query<(&Transform, &mut MagicBeam)>,
    mut enemies: Query<(Entity, &Transform, &mut EnemyHealth, &EnemyProfile), With<Enemy>>,
) {
    for (beam_transform, mut beam) in &mut beams {
        if beam.applied || beam.damage <= 0.0 {
            continue;
        }

        beam.applied = true;
        let center = beam_transform.translation.truncate();
        let start = center - beam.direction * beam.length * 0.5;
        let end = center + beam.direction * beam.length * 0.5;
        particle_bursts.write(ParticleBurst::medium(start, beam.base_color));

        for (enemy_entity, enemy_transform, mut health, profile) in &mut enemies {
            if health.is_empty() {
                continue;
            }

            let enemy_position = enemy_transform.translation.truncate();
            let hit_distance = beam.width * 0.5 + ENEMY_HIT_RADIUS;
            if point_segment_distance(enemy_position, start, end) > hit_distance {
                continue;
            }

            damage_enemy(
                &mut commands,
                &mut hud,
                &mut blood_splats,
                &mut particle_bursts,
                &mut experience_drops,
                enemy_entity,
                enemy_position,
                &mut health,
                *profile,
                beam.damage,
                Some((enemy_position, beam.base_color)),
            );
        }
    }
}

pub(crate) fn damage_enemies_with_area_effects(
    mut commands: Commands,
    mut hud: ResMut<HudState>,
    mut blood_splats: MessageWriter<BloodSplatRequested>,
    mut particle_bursts: MessageWriter<ParticleBurst>,
    mut experience_drops: MessageWriter<ExperienceDropRequested>,
    mut effects: Query<(&Transform, &mut MagicAreaEffect)>,
    mut enemies: Query<(Entity, &Transform, &mut EnemyHealth, &EnemyProfile), With<Enemy>>,
) {
    for (effect_transform, mut effect) in &mut effects {
        if effect.applied || effect.damage <= 0.0 {
            continue;
        }

        effect.applied = true;
        let center = effect_transform.translation.truncate();
        particle_bursts.write(ParticleBurst::large(center, effect.base_color));
        for (enemy_entity, enemy_transform, mut health, profile) in &mut enemies {
            if health.is_empty() {
                continue;
            }

            let enemy_position = enemy_transform.translation.truncate();
            if center.distance(enemy_position) > effect.radius {
                continue;
            }

            damage_enemy(
                &mut commands,
                &mut hud,
                &mut blood_splats,
                &mut particle_bursts,
                &mut experience_drops,
                enemy_entity,
                enemy_position,
                &mut health,
                *profile,
                effect.damage,
                None,
            );
        }
    }
}

pub(crate) fn damage_enemies_with_flame_patches(
    mut commands: Commands,
    mut hud: ResMut<HudState>,
    mut blood_splats: MessageWriter<BloodSplatRequested>,
    mut particle_bursts: MessageWriter<ParticleBurst>,
    mut experience_drops: MessageWriter<ExperienceDropRequested>,
    mut patches: Query<(&Transform, &mut MagicFlamePatch)>,
    mut enemies: Query<
        (
            Entity,
            &Transform,
            &mut EnemyHealth,
            &EnemyProfile,
            Option<&mut BurnStatus>,
        ),
        With<Enemy>,
    >,
) {
    for (patch_transform, mut patch) in &mut patches {
        if patch.tick_timer_secs > 0.0 {
            continue;
        }

        patch.tick_timer_secs = patch.tick_interval_secs;
        let center = patch_transform.translation.truncate();
        particle_bursts.write(ParticleBurst::small(center, patch.base_color));

        for (enemy_entity, enemy_transform, mut health, profile, burn) in &mut enemies {
            if health.is_empty() {
                continue;
            }

            let enemy_position = enemy_transform.translation.truncate();
            if center.distance(enemy_position) > patch.radius + ENEMY_HIT_RADIUS {
                continue;
            }

            damage_enemy(
                &mut commands,
                &mut hud,
                &mut blood_splats,
                &mut particle_bursts,
                &mut experience_drops,
                enemy_entity,
                enemy_position,
                &mut health,
                *profile,
                patch.damage,
                Some((enemy_position, patch.base_color)),
            );

            if !health.is_empty() {
                status_effects::apply_burn(&mut commands, enemy_entity, burn, patch.burn);
            }
        }
    }
}

pub(crate) fn damage_enemies_with_rockets(
    mut commands: Commands,
    mut hud: ResMut<HudState>,
    mut blood_splats: MessageWriter<BloodSplatRequested>,
    mut particle_bursts: MessageWriter<ParticleBurst>,
    mut experience_drops: MessageWriter<ExperienceDropRequested>,
    rockets: Query<(Entity, &MagicRocket, &Transform)>,
    mut enemies: Query<(Entity, &Transform, &mut EnemyHealth, &EnemyProfile), With<Enemy>>,
) {
    for (rocket_entity, rocket, rocket_transform) in &rockets {
        let center = rocket_transform.translation.truncate();
        let mut hit_enemy = false;
        for (_, enemy_transform, health, _) in &mut enemies {
            if !health.is_empty()
                && center.distance(enemy_transform.translation.truncate())
                    <= rocket.hit_radius + ENEMY_HIT_RADIUS
            {
                hit_enemy = true;
                break;
            }
        }

        if !rocket.explode_now && !hit_enemy {
            continue;
        }

        particle_bursts.write(ParticleBurst::large(center, rocket.base_color));
        for (enemy_entity, enemy_transform, mut health, profile) in &mut enemies {
            if health.is_empty() {
                continue;
            }

            let enemy_position = enemy_transform.translation.truncate();
            if center.distance(enemy_position) > rocket.explosion_radius {
                continue;
            }

            damage_enemy(
                &mut commands,
                &mut hud,
                &mut blood_splats,
                &mut particle_bursts,
                &mut experience_drops,
                enemy_entity,
                enemy_position,
                &mut health,
                *profile,
                rocket.damage,
                None,
            );
        }
        commands.entity(rocket_entity).despawn();
    }
}

pub(crate) fn damage_enemies_with_orbs(
    mut commands: Commands,
    mut hud: ResMut<HudState>,
    mut blood_splats: MessageWriter<BloodSplatRequested>,
    mut particle_bursts: MessageWriter<ParticleBurst>,
    mut experience_drops: MessageWriter<ExperienceDropRequested>,
    mut orbs: Query<(&Transform, &mut MagicOrb)>,
    mut enemies: Query<(Entity, &Transform, &mut EnemyHealth, &EnemyProfile), With<Enemy>>,
) {
    for (orb_transform, mut orb) in &mut orbs {
        if orb.tick_timer_secs > 0.0 || orb.age_secs >= orb.lifetime_secs {
            continue;
        }

        orb.tick_timer_secs = orb.tick_interval_secs;
        let center = orb_transform.translation.truncate();
        particle_bursts.write(ParticleBurst::medium(center, orb.base_color));

        for (enemy_entity, enemy_transform, mut health, profile) in &mut enemies {
            if health.is_empty() {
                continue;
            }

            let enemy_position = enemy_transform.translation.truncate();
            if center.distance(enemy_position) > orb.radius + ENEMY_HIT_RADIUS {
                continue;
            }

            damage_enemy(
                &mut commands,
                &mut hud,
                &mut blood_splats,
                &mut particle_bursts,
                &mut experience_drops,
                enemy_entity,
                enemy_position,
                &mut health,
                *profile,
                orb.damage_per_tick,
                Some((enemy_position, orb.base_color)),
            );
        }
    }
}

pub(crate) fn damage_enemies_with_meteors(
    mut commands: Commands,
    mut hud: ResMut<HudState>,
    mut blood_splats: MessageWriter<BloodSplatRequested>,
    mut particle_bursts: MessageWriter<ParticleBurst>,
    mut experience_drops: MessageWriter<ExperienceDropRequested>,
    meteors: Query<(Entity, &MagicMeteor, &Transform)>,
    mut enemies: Query<(Entity, &Transform, &mut EnemyHealth, &EnemyProfile), With<Enemy>>,
) {
    for (meteor_entity, meteor, meteor_transform) in &meteors {
        if !meteor.armed {
            continue;
        }

        let center = meteor_transform.translation.truncate();
        particle_bursts.write(ParticleBurst::large(center, meteor.base_color));
        for (enemy_entity, enemy_transform, mut health, profile) in &mut enemies {
            if health.is_empty() {
                continue;
            }

            let enemy_position = enemy_transform.translation.truncate();
            if center.distance(enemy_position) > meteor.radius {
                continue;
            }

            damage_enemy(
                &mut commands,
                &mut hud,
                &mut blood_splats,
                &mut particle_bursts,
                &mut experience_drops,
                enemy_entity,
                enemy_position,
                &mut health,
                *profile,
                meteor.damage,
                None,
            );
        }
        commands.entity(meteor_entity).despawn();
    }
}

pub(crate) fn fade_magic_effects(
    time: Res<Time>,
    player: Query<&Transform, With<Player>>,
    mut commands: Commands,
    mut materials: ResMut<Assets<ColorMaterial>>,
    projectiles: Query<(&MagicProjectile, &MeshMaterial2d<ColorMaterial>)>,
    mut effects: Query<
        (
            Entity,
            &mut MagicAreaEffect,
            &mut Transform,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            Without<Player>,
            Without<MagicBeam>,
            Without<MagicFlamePatch>,
            Without<MagicRocket>,
            Without<MagicOrb>,
            Without<MagicWard>,
            Without<MagicMeteor>,
        ),
    >,
    mut beams: Query<
        (
            Entity,
            &mut MagicBeam,
            &mut Transform,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            Without<Player>,
            Without<MagicFlamePatch>,
            Without<MagicRocket>,
            Without<MagicOrb>,
            Without<MagicWard>,
            Without<MagicMeteor>,
        ),
    >,
    mut flames: Query<
        (
            Entity,
            &mut MagicFlamePatch,
            &mut Transform,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            Without<Player>,
            Without<MagicRocket>,
            Without<MagicOrb>,
            Without<MagicWard>,
            Without<MagicMeteor>,
        ),
    >,
    mut rockets: Query<
        (&MagicRocket, &mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            Without<Player>,
            Without<MagicOrb>,
            Without<MagicWard>,
            Without<MagicMeteor>,
        ),
    >,
    mut orbs: Query<
        (
            Entity,
            &mut MagicOrb,
            &mut Transform,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (Without<Player>, Without<MagicWard>, Without<MagicMeteor>),
    >,
    mut wards: Query<
        (
            Entity,
            &mut MagicWard,
            &mut Transform,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (Without<Player>, Without<MagicMeteor>),
    >,
    mut meteors: Query<
        (&MagicMeteor, &mut Transform, &MeshMaterial2d<ColorMaterial>),
        Without<Player>,
    >,
) {
    for (projectile, material) in &projectiles {
        let alpha = 1.0 - projectile.age_secs / projectile.lifetime_secs;
        if let Some(material) = materials.get_mut(&material.0) {
            material.color = projectile.base_color.with_alpha(alpha.clamp(0.0, 1.0));
        }
    }

    for (entity, mut effect, mut transform, material) in &mut effects {
        effect.age_secs += time.delta_secs();
        if effect.age_secs >= effect.lifetime_secs {
            commands.entity(entity).despawn();
            continue;
        }

        let progress = effect.age_secs / effect.lifetime_secs;
        transform.scale = Vec3::splat(effect.radius * (0.72 + progress * 0.28));
        if let Some(material) = materials.get_mut(&material.0) {
            material.color = effect
                .base_color
                .with_alpha((1.0 - progress).clamp(0.0, 1.0) * 0.55);
        }
    }

    for (entity, mut beam, mut transform, material) in &mut beams {
        beam.age_secs += time.delta_secs();
        if beam.age_secs >= beam.lifetime_secs {
            commands.entity(entity).despawn();
            continue;
        }

        let progress = beam.age_secs / beam.lifetime_secs;
        transform.scale.y = beam.width * (0.5 + progress * 0.35);
        if let Some(material) = materials.get_mut(&material.0) {
            material.color = beam
                .base_color
                .with_alpha((1.0 - progress).clamp(0.0, 1.0) * 0.72);
        }
    }

    for (entity, mut flame, mut transform, material) in &mut flames {
        flame.age_secs += time.delta_secs();
        flame.tick_timer_secs -= time.delta_secs();
        if flame.age_secs >= flame.lifetime_secs {
            commands.entity(entity).despawn();
            continue;
        }

        let progress = flame.age_secs / flame.lifetime_secs;
        transform.scale = Vec3::splat(flame.radius * (0.82 + progress * 0.22));
        if let Some(material) = materials.get_mut(&material.0) {
            material.color = flame
                .base_color
                .with_alpha((1.0 - progress).clamp(0.0, 1.0) * 0.46);
        }
    }

    for (rocket, mut transform, material) in &mut rockets {
        let direction = normalized_or(rocket.velocity, Vec2::Y);
        transform.rotation = Quat::from_rotation_z(direction.y.atan2(direction.x));
        let alpha = 1.0 - rocket.age_secs / rocket.lifetime_secs;
        if let Some(material) = materials.get_mut(&material.0) {
            material.color = rocket.base_color.with_alpha(alpha.clamp(0.0, 1.0));
        }
    }

    for (entity, mut orb, mut transform, material) in &mut orbs {
        orb.tick_timer_secs -= time.delta_secs();
        if orb.age_secs >= orb.lifetime_secs {
            commands.entity(entity).despawn();
            continue;
        }

        let progress = orb.age_secs / orb.lifetime_secs;
        transform.scale = Vec3::splat(
            orb.radius * (0.86 + (progress * std::f32::consts::TAU).sin().abs() * 0.16),
        );
        if let Some(material) = materials.get_mut(&material.0) {
            material.color = orb
                .base_color
                .with_alpha((0.72 - progress * 0.36).clamp(0.0, 0.72));
        }
    }

    let player_position = player
        .single()
        .ok()
        .map(|transform| transform.translation.truncate());
    for (entity, mut ward, mut transform, material) in &mut wards {
        ward.age_secs += time.delta_secs();
        if ward.age_secs >= ward.lifetime_secs {
            commands.entity(entity).despawn();
            continue;
        }

        if let Some(player_position) = player_position {
            transform.translation.x = player_position.x;
            transform.translation.y = player_position.y;
        }

        let progress = ward.age_secs / ward.lifetime_secs;
        transform.scale = Vec3::splat(ward.radius * (0.92 + progress.sin().abs() * 0.08));
        if let Some(material) = materials.get_mut(&material.0) {
            material.color = ward
                .base_color
                .with_alpha((1.0 - progress).clamp(0.0, 1.0) * 0.34);
        }
    }

    for (meteor, mut transform, material) in &mut meteors {
        let progress = (meteor.age_secs / meteor.delay_secs.max(f32::EPSILON)).clamp(0.0, 1.0);
        transform.scale = Vec3::splat(meteor.radius * (0.24 + progress * 0.76));
        if let Some(material) = materials.get_mut(&material.0) {
            material.color = meteor
                .base_color
                .with_alpha((0.20 + progress * 0.44).clamp(0.0, 0.68));
        }
    }
}

pub(crate) fn spawn_projectile(
    commands: &mut Commands,
    combat_assets: &CombatAssets,
    materials: &mut Assets<ColorMaterial>,
    origin: Vec2,
    direction: Vec2,
    spec: ProjectileSpec,
) {
    if direction.length_squared() <= f32::EPSILON {
        return;
    }

    let mesh = match spec.mesh {
        ProjectileMesh::Auto => combat_assets.auto_projectile_mesh.clone(),
        ProjectileMesh::Power => combat_assets.power_projectile_mesh.clone(),
    };
    let direction = direction.normalize();

    let mut projectile = commands.spawn(MagicProjectile {
        velocity: direction * spec.speed,
        damage: spec.damage,
        hit_radius: spec.hit_radius,
        lifetime_secs: spec.lifetime_secs,
        age_secs: 0.0,
        base_color: spec.color,
        pierces_remaining: spec.pierces,
        hit_entities: Vec::new(),
    });
    projectile.insert(Mesh2d(mesh));
    projectile.insert(MeshMaterial2d(materials.add(spec.color)));
    projectile.insert(Transform::from_xyz(origin.x, origin.y, PROJECTILE_Z));
}

pub(crate) fn spawn_area_effect(
    commands: &mut Commands,
    combat_assets: &CombatAssets,
    materials: &mut Assets<ColorMaterial>,
    center: Vec2,
    spec: AreaEffectSpec,
) {
    let mut effect = commands.spawn(MagicAreaEffect {
        radius: spec.radius,
        damage: spec.damage,
        lifetime_secs: spec.lifetime_secs,
        age_secs: 0.0,
        applied: false,
        base_color: spec.color,
    });
    effect.insert(Mesh2d(combat_assets.area_effect_mesh.clone()));
    effect.insert(MeshMaterial2d(materials.add(spec.color.with_alpha(0.55))));
    effect.insert(Transform {
        translation: Vec3::new(center.x, center.y, EFFECT_Z),
        scale: Vec3::splat(spec.radius * 0.72),
        ..default()
    });
}

pub(crate) fn spawn_beam(
    commands: &mut Commands,
    combat_assets: &CombatAssets,
    materials: &mut Assets<ColorMaterial>,
    origin: Vec2,
    direction: Vec2,
    spec: BeamSpec,
) {
    if direction.length_squared() <= f32::EPSILON {
        return;
    }

    let direction = direction.normalize();
    let center = origin + direction * spec.length * 0.5;
    let mut beam = commands.spawn(MagicBeam {
        direction,
        length: spec.length,
        width: spec.width,
        damage: spec.damage,
        lifetime_secs: spec.lifetime_secs,
        age_secs: 0.0,
        applied: false,
        base_color: spec.color,
    });
    beam.insert(Mesh2d(combat_assets.beam_mesh.clone()));
    beam.insert(MeshMaterial2d(materials.add(spec.color.with_alpha(0.72))));
    beam.insert(Transform {
        translation: Vec3::new(center.x, center.y, BEAM_Z),
        rotation: Quat::from_rotation_z(direction.y.atan2(direction.x)),
        scale: Vec3::new(spec.length * 0.5, spec.width * 0.5, 1.0),
    });
}

pub(crate) fn spawn_repeater(
    commands: &mut Commands,
    origin: Vec2,
    direction: Vec2,
    spec: RepeaterSpec,
) {
    if spec.shots == 0 || direction.length_squared() <= f32::EPSILON {
        return;
    }

    commands.spawn(MagicRepeater {
        origin,
        direction: direction.normalize(),
        shots_remaining: spec.shots,
        shots_fired: 0,
        interval_secs: spec.interval_secs,
        timer_secs: 0.0,
        spread_step: spec.spread_step,
        projectile: spec.projectile,
    });
}

pub(crate) fn spawn_flame_patch(
    commands: &mut Commands,
    combat_assets: &CombatAssets,
    materials: &mut Assets<ColorMaterial>,
    center: Vec2,
    spec: FlamePatchSpec,
) {
    let mut patch = commands.spawn(MagicFlamePatch {
        radius: spec.radius,
        damage: spec.damage,
        lifetime_secs: spec.lifetime_secs,
        age_secs: 0.0,
        tick_interval_secs: spec.tick_interval_secs,
        tick_timer_secs: 0.0,
        burn: spec.burn,
        base_color: spec.color,
    });
    patch.insert(Mesh2d(combat_assets.flame_patch_mesh.clone()));
    patch.insert(MeshMaterial2d(materials.add(spec.color.with_alpha(0.46))));
    patch.insert(Transform {
        translation: Vec3::new(center.x, center.y, FLAME_Z),
        scale: Vec3::splat(spec.radius * 0.82),
        ..default()
    });
}

pub(crate) fn spawn_rocket(
    commands: &mut Commands,
    combat_assets: &CombatAssets,
    materials: &mut Assets<ColorMaterial>,
    origin: Vec2,
    direction: Vec2,
    spec: RocketSpec,
) {
    if direction.length_squared() <= f32::EPSILON {
        return;
    }

    let direction = direction.normalize();
    let mut rocket = commands.spawn(MagicRocket {
        velocity: direction * spec.speed,
        speed: spec.speed,
        turn_strength: spec.turn_strength,
        damage: spec.damage,
        hit_radius: spec.hit_radius,
        explosion_radius: spec.explosion_radius,
        lifetime_secs: spec.lifetime_secs,
        age_secs: 0.0,
        explode_now: false,
        base_color: spec.color,
    });
    rocket.insert(Mesh2d(combat_assets.rocket_mesh.clone()));
    rocket.insert(MeshMaterial2d(materials.add(spec.color)));
    rocket.insert(Transform {
        translation: Vec3::new(origin.x, origin.y, ROCKET_Z),
        rotation: Quat::from_rotation_z(direction.y.atan2(direction.x)),
        scale: Vec3::new(1.7, 0.82, 1.0),
    });
}

pub(crate) fn spawn_orb(
    commands: &mut Commands,
    combat_assets: &CombatAssets,
    materials: &mut Assets<ColorMaterial>,
    origin: Vec2,
    direction: Vec2,
    spec: OrbSpec,
) {
    if direction.length_squared() <= f32::EPSILON {
        return;
    }

    let direction = direction.normalize();
    let mut orb = commands.spawn(MagicOrb {
        velocity: direction * spec.speed,
        radius: spec.radius,
        damage_per_tick: spec.damage_per_tick,
        tick_interval_secs: spec.tick_interval_secs,
        tick_timer_secs: 0.0,
        lifetime_secs: spec.lifetime_secs,
        age_secs: 0.0,
        base_color: spec.color,
    });
    orb.insert(Mesh2d(combat_assets.orb_mesh.clone()));
    orb.insert(MeshMaterial2d(materials.add(spec.color.with_alpha(0.72))));
    orb.insert(Transform {
        translation: Vec3::new(origin.x, origin.y, ORB_Z),
        scale: Vec3::splat(spec.radius),
        ..default()
    });
}

pub(crate) fn spawn_ward_effect(
    commands: &mut Commands,
    combat_assets: &CombatAssets,
    materials: &mut Assets<ColorMaterial>,
    center: Vec2,
    spec: WardVisualSpec,
) {
    let mut ward = commands.spawn(MagicWard {
        radius: spec.radius,
        lifetime_secs: spec.lifetime_secs,
        age_secs: 0.0,
        base_color: spec.color,
    });
    ward.insert(Mesh2d(combat_assets.ward_mesh.clone()));
    ward.insert(MeshMaterial2d(materials.add(spec.color.with_alpha(0.34))));
    ward.insert(Transform {
        translation: Vec3::new(center.x, center.y, WARD_Z),
        scale: Vec3::splat(spec.radius),
        ..default()
    });
}

pub(crate) fn spawn_meteor(
    commands: &mut Commands,
    combat_assets: &CombatAssets,
    materials: &mut Assets<ColorMaterial>,
    center: Vec2,
    spec: MeteorSpec,
) {
    let mut meteor = commands.spawn(MagicMeteor {
        radius: spec.radius,
        damage: spec.damage,
        delay_secs: spec.delay_secs,
        age_secs: 0.0,
        armed: false,
        base_color: spec.color,
    });
    meteor.insert(Mesh2d(combat_assets.meteor_mesh.clone()));
    meteor.insert(MeshMaterial2d(materials.add(spec.color.with_alpha(0.30))));
    meteor.insert(Transform {
        translation: Vec3::new(center.x, center.y, METEOR_Z),
        scale: Vec3::splat(spec.radius * 0.24),
        ..default()
    });
}

pub(crate) fn nearest_enemy_position<'a>(
    origin: Vec2,
    max_range: f32,
    enemies: impl IntoIterator<Item = &'a Transform>,
) -> Option<Vec2> {
    enemies
        .into_iter()
        .filter_map(|enemy| {
            let position = enemy.translation.truncate();
            let distance = origin.distance(position);
            (distance <= max_range).then_some((position, distance))
        })
        .min_by(|(_, a), (_, b)| a.total_cmp(b))
        .map(|(position, _)| position)
}

pub(crate) fn damage_enemy(
    commands: &mut Commands,
    hud: &mut HudState,
    blood_splats: &mut MessageWriter<BloodSplatRequested>,
    particle_bursts: &mut MessageWriter<ParticleBurst>,
    experience_drops: &mut MessageWriter<ExperienceDropRequested>,
    enemy_entity: Entity,
    enemy_position: Vec2,
    health: &mut EnemyHealth,
    profile: EnemyProfile,
    damage: f32,
    hit_particles: Option<(Vec2, Color)>,
) -> bool {
    if health.is_empty() || damage <= 0.0 {
        return false;
    }

    health.apply_damage(damage);
    if let Some((position, color)) = hit_particles {
        emit_hit_particles(particle_bursts, position, color);
    }

    if health.is_empty() {
        handle_enemy_death(
            commands,
            hud,
            blood_splats,
            particle_bursts,
            experience_drops,
            enemy_entity,
            enemy_position,
            profile.xp_reward(),
        );
        return true;
    }

    false
}

fn emit_hit_particles(
    particle_bursts: &mut MessageWriter<ParticleBurst>,
    position: Vec2,
    color: Color,
) {
    particle_bursts.write(ParticleBurst::small(position, color));
}

fn handle_enemy_death(
    commands: &mut Commands,
    hud: &mut HudState,
    blood_splats: &mut MessageWriter<BloodSplatRequested>,
    particle_bursts: &mut MessageWriter<ParticleBurst>,
    experience_drops: &mut MessageWriter<ExperienceDropRequested>,
    enemy_entity: Entity,
    enemy_position: Vec2,
    xp_reward: u32,
) {
    blood_splats.write(BloodSplatRequested {
        position: enemy_position,
    });
    particle_bursts.write(ParticleBurst::medium(
        enemy_position,
        Color::srgba(0.82, 0.02, 0.02, 0.86),
    ));
    experience_drops.write(ExperienceDropRequested {
        position: enemy_position,
        amount: xp_reward,
    });
    commands.entity(enemy_entity).despawn();
    hud.score += ENEMY_SCORE_VALUE;
}

fn point_segment_distance(point: Vec2, start: Vec2, end: Vec2) -> f32 {
    let segment = end - start;
    let length_squared = segment.length_squared();
    if length_squared <= f32::EPSILON {
        return point.distance(start);
    }

    let t = ((point - start).dot(segment) / length_squared).clamp(0.0, 1.0);
    point.distance(start + segment * t)
}

pub(crate) fn rotate_vec2(value: Vec2, radians: f32) -> Vec2 {
    let (sin, cos) = radians.sin_cos();
    Vec2::new(value.x * cos - value.y * sin, value.x * sin + value.y * cos)
}

fn normalized_or(value: Vec2, fallback: Vec2) -> Vec2 {
    if value.length_squared() > f32::EPSILON {
        value.normalize()
    } else if fallback.length_squared() > f32::EPSILON {
        fallback.normalize()
    } else {
        Vec2::Y
    }
}
