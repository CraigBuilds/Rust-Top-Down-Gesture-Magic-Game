use bevy::prelude::*;

const BLOOD_SPLAT_Z: f32 = 6.0;
const BLOOD_SPLAT_BASE_SIZE: f32 = 92.0;

#[derive(Resource)]
pub(super) struct BloodSplatAssets {
    image: Handle<Image>,
}

#[derive(Message, Debug, Copy, Clone)]
pub(crate) struct BloodSplatRequested {
    pub position: Vec2,
}

#[derive(Component)]
#[require(Transform, Visibility, Sprite)]
pub(super) struct BloodSplat;

pub(super) fn setup_blood_splat_assets(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(BloodSplatAssets {
        image: asset_server.load("blood-splatter.png"),
    });
}

pub(super) fn spawn_blood_splats(
    mut commands: Commands,
    assets: Option<Res<BloodSplatAssets>>,
    mut requests: MessageReader<BloodSplatRequested>,
) {
    let Some(assets) = assets else {
        requests.clear();
        return;
    };

    for request in requests.read() {
        let hash = splat_hash(request.position);
        let size = BLOOD_SPLAT_BASE_SIZE * (0.82 + (hash & 0xff) as f32 / 255.0 * 0.34);
        let rotation = ((hash >> 8) & 0xff) as f32 / 255.0 * std::f32::consts::TAU;

        let mut splat = commands.spawn(BloodSplat);
        splat.insert(Sprite {
            image: assets.image.clone(),
            color: Color::srgba(0.72, 0.02, 0.02, 0.78),
            custom_size: Some(Vec2::splat(size)),
            ..default()
        });
        splat.insert(Transform {
            translation: Vec3::new(request.position.x, request.position.y, BLOOD_SPLAT_Z),
            rotation: Quat::from_rotation_z(rotation),
            ..default()
        });
    }
}

fn splat_hash(position: Vec2) -> u32 {
    let mut hash = position.x.to_bits().wrapping_mul(0x9E37_79B9);
    hash ^= position.y.to_bits().rotate_left(13);
    hash ^= hash >> 16;
    hash = hash.wrapping_mul(0x85EB_CA6B);
    hash ^ (hash >> 13)
}
