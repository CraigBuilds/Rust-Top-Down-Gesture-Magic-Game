use bevy::prelude::*;
use bevy::sprite::{Anchor, Text2dShadow};

use crate::actors::enemies::{Enemy, EnemyHealth, EnemyKind, EnemyProfile};
use crate::actors::player::Player;
use crate::effects::particles::ParticleBurst;
use crate::hud::HudState;
use crate::world::mode::WorldMode;

const BOSS_Z: f32 = 26.0;
const BOSS_AGGRO_RANGE: f32 = 560.0;
const BOSS_HIT_RADIUS: f32 = 32.0;
const PLAYER_HIT_RADIUS: f32 = 24.0;
const HAZARD_Z: f32 = 46.0;
const BOLT_Z: f32 = 47.0;
const TAUNT_Z: f32 = 940.0;

pub struct BossPlugin;

impl Plugin for BossPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_boss_assets).add_systems(
            Update,
            (
                update_bosses,
                update_boss_hazards.after(update_bosses),
                update_boss_bolts.after(update_bosses),
                fade_boss_taunts.after(update_bosses),
            ),
        );
    }
}

#[derive(Resource)]
pub(crate) struct BossAssets {
    body_mesh: Handle<Mesh>,
    hazard_mesh: Handle<Mesh>,
    bolt_mesh: Handle<Mesh>,
    body_material: Handle<ColorMaterial>,
    hazard_material: Handle<ColorMaterial>,
    bolt_material: Handle<ColorMaterial>,
}

#[derive(Component)]
pub(crate) struct Boss {
    state: BossState,
    timer_secs: f32,
    attack_index: u32,
    dash_direction: Vec2,
    home: Vec2,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum BossState {
    Dormant,
    Taunt,
    Slam,
    Barrage,
    DashWindup,
    Dash,
    Recover,
}

#[derive(Component)]
struct BossHazard {
    radius: f32,
    damage: u32,
    delay_secs: f32,
    age_secs: f32,
    applied: bool,
}

#[derive(Component)]
struct BossBolt {
    velocity: Vec2,
    damage: u32,
    age_secs: f32,
    lifetime_secs: f32,
}

#[derive(Component)]
struct BossTaunt {
    age_secs: f32,
    lifetime_secs: f32,
}

fn setup_boss_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.insert_resource(BossAssets {
        body_mesh: meshes.add(RegularPolygon::new(36.0, 6)),
        hazard_mesh: meshes.add(Circle::new(1.0)),
        bolt_mesh: meshes.add(Circle::new(7.0)),
        body_material: materials.add(Color::srgb(0.68, 0.10, 0.18)),
        hazard_material: materials.add(Color::srgba(1.0, 0.10, 0.06, 0.32)),
        bolt_material: materials.add(Color::srgba(1.0, 0.36, 0.12, 0.92)),
    });
}

pub(crate) fn spawn_dungeon_boss(
    commands: &mut Commands,
    assets: &BossAssets,
    position: Vec2,
) -> Entity {
    let mut boss = commands.spawn(Boss {
        state: BossState::Dormant,
        timer_secs: 0.0,
        attack_index: 0,
        dash_direction: Vec2::Y,
        home: position,
    });
    let entity = boss.id();
    boss.insert(Enemy);
    boss.insert(EnemyProfile::new(EnemyKind::EmberBrute));
    boss.insert(EnemyHealth::new(360.0));
    boss.insert(Mesh2d(assets.body_mesh.clone()));
    boss.insert(MeshMaterial2d(assets.body_material.clone()));
    boss.insert(Transform::from_xyz(position.x, position.y, BOSS_Z));
    entity
}

fn update_bosses(
    time: Res<Time>,
    mode: Res<WorldMode>,
    assets: Option<Res<BossAssets>>,
    mut commands: Commands,
    player: Query<&Transform, (With<Player>, Without<Boss>)>,
    mut bosses: Query<(&mut Boss, &mut Transform), Without<Player>>,
    mut particle_bursts: MessageWriter<ParticleBurst>,
) {
    if !mode.is_dungeon() {
        return;
    }

    let (Some(assets), Ok(player)) = (assets, player.single()) else {
        return;
    };
    let player_position = player.translation.truncate();

    for (mut boss, mut transform) in &mut bosses {
        let boss_position = transform.translation.truncate();
        boss.timer_secs -= time.delta_secs();

        match boss.state {
            BossState::Dormant => {
                if boss_position.distance(player_position) <= BOSS_AGGRO_RANGE {
                    start_taunt(&mut commands, boss_position, "WATCH THE CROWN.");
                    boss.state = BossState::Taunt;
                    boss.timer_secs = 0.95;
                }
            }
            BossState::Taunt => {
                drift_home(&mut transform, boss.home, time.delta_secs(), 40.0);
                if boss.timer_secs <= 0.0 {
                    begin_next_attack(
                        &mut boss,
                        &mut commands,
                        &assets,
                        boss_position,
                        player_position,
                    );
                }
            }
            BossState::Slam => {
                if boss.timer_secs <= 0.0 {
                    boss.state = BossState::Recover;
                    boss.timer_secs = 1.0;
                }
            }
            BossState::Barrage => {
                if boss.timer_secs <= 0.0 {
                    spawn_barrage(&mut commands, &assets, boss_position, player_position);
                    particle_bursts.write(ParticleBurst::medium(
                        boss_position,
                        Color::srgba(1.0, 0.36, 0.12, 0.92),
                    ));
                    boss.state = BossState::Recover;
                    boss.timer_secs = 1.1;
                }
            }
            BossState::DashWindup => {
                if boss.timer_secs <= 0.0 {
                    boss.state = BossState::Dash;
                    boss.timer_secs = 0.48;
                }
            }
            BossState::Dash => {
                transform.translation.x += boss.dash_direction.x * 420.0 * time.delta_secs();
                transform.translation.y += boss.dash_direction.y * 420.0 * time.delta_secs();
                if boss.timer_secs <= 0.0 {
                    boss.state = BossState::Recover;
                    boss.timer_secs = 1.15;
                }
            }
            BossState::Recover => {
                let orbit = Vec2::from_angle(time.elapsed_secs() * 1.4) * 72.0;
                drift_home(&mut transform, boss.home + orbit, time.delta_secs(), 95.0);
                if boss.timer_secs <= 0.0 {
                    let taunt = match boss.attack_index % 3 {
                        0 => "THE FLOOR SPEAKS FIRST.",
                        1 => "COUNT THE SPARKS.",
                        _ => "A STRAIGHT LINE HURTS.",
                    };
                    start_taunt(&mut commands, transform.translation.truncate(), taunt);
                    boss.state = BossState::Taunt;
                    boss.timer_secs = 0.92;
                }
            }
        }
    }
}

fn begin_next_attack(
    boss: &mut Boss,
    commands: &mut Commands,
    assets: &BossAssets,
    boss_position: Vec2,
    player_position: Vec2,
) {
    match boss.attack_index % 3 {
        0 => {
            spawn_hazard(commands, assets, boss_position, 148.0, 20, 0.82);
            boss.state = BossState::Slam;
            boss.timer_secs = 0.92;
        }
        1 => {
            boss.state = BossState::Barrage;
            boss.timer_secs = 0.34;
        }
        _ => {
            boss.dash_direction = (player_position - boss_position).normalize_or_zero();
            if boss.dash_direction.length_squared() <= f32::EPSILON {
                boss.dash_direction = Vec2::Y;
            }
            spawn_hazard(
                commands,
                assets,
                boss_position + boss.dash_direction * 120.0,
                54.0,
                12,
                0.52,
            );
            boss.state = BossState::DashWindup;
            boss.timer_secs = 0.62;
        }
    }
    boss.attack_index += 1;
}

fn update_boss_hazards(
    time: Res<Time>,
    mode: Res<WorldMode>,
    mut commands: Commands,
    mut hud: ResMut<HudState>,
    player: Query<&Transform, With<Player>>,
    mut hazards: Query<(
        Entity,
        &mut BossHazard,
        &Transform,
        &mut MeshMaterial2d<ColorMaterial>,
    )>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    if !mode.is_dungeon() {
        for (entity, _, _, _) in &mut hazards {
            commands.entity(entity).despawn();
        }
        return;
    }

    let Ok(player) = player.single() else {
        return;
    };
    let player_position = player.translation.truncate();

    for (entity, mut hazard, transform, material) in &mut hazards {
        hazard.age_secs += time.delta_secs();
        let progress = (hazard.age_secs / hazard.delay_secs.max(f32::EPSILON)).clamp(0.0, 1.0);
        if let Some(material) = materials.get_mut(&material.0) {
            material.color = Color::srgba(1.0, 0.08, 0.04, 0.18 + progress * 0.32);
        }

        if hazard.age_secs < hazard.delay_secs || hazard.applied {
            continue;
        }

        hazard.applied = true;
        if player_position.distance(transform.translation.truncate())
            <= hazard.radius + PLAYER_HIT_RADIUS
        {
            hud.health.current = hud.health.current.saturating_sub(hazard.damage);
        }
        commands.entity(entity).despawn();
    }
}

fn update_boss_bolts(
    time: Res<Time>,
    mode: Res<WorldMode>,
    mut commands: Commands,
    mut hud: ResMut<HudState>,
    player: Query<&Transform, With<Player>>,
    mut bolts: Query<(Entity, &mut BossBolt, &mut Transform), Without<Player>>,
) {
    if !mode.is_dungeon() {
        for (entity, _, _) in &mut bolts {
            commands.entity(entity).despawn();
        }
        return;
    }

    let Ok(player) = player.single() else {
        return;
    };
    let player_position = player.translation.truncate();

    for (entity, mut bolt, mut transform) in &mut bolts {
        bolt.age_secs += time.delta_secs();
        if bolt.age_secs >= bolt.lifetime_secs {
            commands.entity(entity).despawn();
            continue;
        }

        transform.translation.x += bolt.velocity.x * time.delta_secs();
        transform.translation.y += bolt.velocity.y * time.delta_secs();
        if transform.translation.truncate().distance(player_position) <= BOSS_HIT_RADIUS {
            hud.health.current = hud.health.current.saturating_sub(bolt.damage);
            commands.entity(entity).despawn();
        }
    }
}

fn fade_boss_taunts(
    time: Res<Time>,
    mode: Res<WorldMode>,
    mut commands: Commands,
    mut taunts: Query<(Entity, &mut BossTaunt, &mut Transform, &mut TextColor)>,
) {
    if !mode.is_dungeon() {
        for (entity, _, _, _) in &mut taunts {
            commands.entity(entity).despawn();
        }
        return;
    }

    for (entity, mut taunt, mut transform, mut color) in &mut taunts {
        taunt.age_secs += time.delta_secs();
        if taunt.age_secs >= taunt.lifetime_secs {
            commands.entity(entity).despawn();
            continue;
        }

        let progress = taunt.age_secs / taunt.lifetime_secs;
        transform.translation.y += 14.0 * time.delta_secs();
        color.0 = Color::srgba(1.0, 0.82, 0.52, 1.0 - progress);
    }
}

fn spawn_hazard(
    commands: &mut Commands,
    assets: &BossAssets,
    position: Vec2,
    radius: f32,
    damage: u32,
    delay_secs: f32,
) {
    let mut hazard = commands.spawn(BossHazard {
        radius,
        damage,
        delay_secs,
        age_secs: 0.0,
        applied: false,
    });
    hazard.insert(Mesh2d(assets.hazard_mesh.clone()));
    hazard.insert(MeshMaterial2d(assets.hazard_material.clone()));
    hazard.insert(Transform {
        translation: Vec3::new(position.x, position.y, HAZARD_Z),
        scale: Vec3::splat(radius),
        ..default()
    });
}

fn spawn_barrage(
    commands: &mut Commands,
    assets: &BossAssets,
    origin: Vec2,
    player_position: Vec2,
) {
    let base = (player_position - origin).normalize_or_zero();
    let base = if base.length_squared() <= f32::EPSILON {
        Vec2::Y
    } else {
        base
    };
    for offset in [-0.25, 0.0, 0.25] {
        let direction = rotate_vec2(base, offset);
        let mut bolt = commands.spawn(BossBolt {
            velocity: direction * 360.0,
            damage: 9,
            age_secs: 0.0,
            lifetime_secs: 2.4,
        });
        bolt.insert(Mesh2d(assets.bolt_mesh.clone()));
        bolt.insert(MeshMaterial2d(assets.bolt_material.clone()));
        bolt.insert(Transform::from_xyz(origin.x, origin.y, BOLT_Z));
    }
}

fn start_taunt(commands: &mut Commands, position: Vec2, text: &'static str) {
    let mut taunt = commands.spawn(BossTaunt {
        age_secs: 0.0,
        lifetime_secs: 1.05,
    });
    taunt.insert(Text2d::new(text));
    taunt.insert(TextFont::from_font_size(22.0));
    taunt.insert(TextColor(Color::srgba(1.0, 0.82, 0.52, 1.0)));
    taunt.insert(TextLayout::new_with_justify(Justify::Center));
    taunt.insert(Anchor::CENTER);
    taunt.insert(Text2dShadow {
        offset: Vec2::new(2.0, -2.0),
        color: Color::srgba(0.0, 0.0, 0.0, 0.72),
    });
    taunt.insert(Transform::from_xyz(position.x, position.y + 72.0, TAUNT_Z));
}

fn drift_home(transform: &mut Transform, target: Vec2, delta_secs: f32, speed: f32) {
    let position = transform.translation.truncate();
    let to_target = target - position;
    if to_target.length_squared() <= 1.0 {
        return;
    }

    let step = to_target.normalize() * speed * delta_secs;
    transform.translation.x += step.x.min(to_target.x.abs()).copysign(step.x);
    transform.translation.y += step.y.min(to_target.y.abs()).copysign(step.y);
}

fn rotate_vec2(value: Vec2, radians: f32) -> Vec2 {
    let (sin, cos) = radians.sin_cos();
    Vec2::new(value.x * cos - value.y * sin, value.x * sin + value.y * cos)
}
