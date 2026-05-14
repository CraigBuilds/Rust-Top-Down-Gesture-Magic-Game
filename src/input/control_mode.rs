use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::actors::player::Player;
use crate::art::palette;
use crate::game::camera::{MainCamera, screen_to_world};
use crate::hud::{HudActionRequested, HudMenuAction};

const AIM_CUE_RADIUS: f32 = 48.0;
const AIM_CUE_Z: f32 = 35.0;

#[derive(Resource, Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) struct PlayerControlMode {
    mode: ControlMode,
}

impl Default for PlayerControlMode {
    fn default() -> Self {
        Self {
            mode: ControlMode::Move,
        }
    }
}

impl PlayerControlMode {
    pub(crate) fn mode(self) -> ControlMode {
        self.mode
    }

    pub(crate) fn is_aiming(self) -> bool {
        self.mode == ControlMode::Aim
    }

    fn toggle(&mut self) {
        self.mode = match self.mode {
            ControlMode::Move => ControlMode::Aim,
            ControlMode::Aim => ControlMode::Move,
        };
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) enum ControlMode {
    Move,
    Aim,
}

#[derive(Resource, Debug, Copy, Clone)]
pub(crate) struct AimPointer {
    pub world_position: Option<Vec2>,
    pub direction: Vec2,
    pub pressed: bool,
}

impl Default for AimPointer {
    fn default() -> Self {
        Self {
            world_position: None,
            direction: Vec2::X,
            pressed: false,
        }
    }
}

#[derive(Component)]
#[require(Transform, Visibility, Mesh2d, MeshMaterial2d<ColorMaterial>)]
pub(crate) struct AimModeCue;

pub(crate) fn spawn_aim_mode_cue(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let mut cue = commands.spawn(AimModeCue);
    cue.insert(Mesh2d(meshes.add(Circle::new(AIM_CUE_RADIUS))));
    cue.insert(MeshMaterial2d(materials.add(palette::AIM_MODE)));
    cue.insert(Visibility::Hidden);
    cue.insert(Transform::from_xyz(0.0, 0.0, AIM_CUE_Z));
}

pub(crate) fn toggle_control_mode(
    mut hud_actions: MessageReader<HudActionRequested>,
    mut control_mode: ResMut<PlayerControlMode>,
) {
    for action in hud_actions.read() {
        if action.action == HudMenuAction::AimMode {
            control_mode.toggle();
            info!("Player control mode: {:?}", control_mode.mode());
        }
    }
}

pub(crate) fn update_aim_pointer(
    touches: Res<Touches>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    camera: Query<(&Transform, &Projection), With<MainCamera>>,
    player: Query<&Transform, (With<Player>, Without<MainCamera>)>,
    control_mode: Res<PlayerControlMode>,
    mut aim_pointer: ResMut<AimPointer>,
) {
    if !control_mode.is_aiming() {
        aim_pointer.world_position = None;
        aim_pointer.pressed = false;
        return;
    }

    let (Ok(window), Ok((camera, projection)), Ok(player)) =
        (windows.single(), camera.single(), player.single())
    else {
        aim_pointer.world_position = None;
        aim_pointer.pressed = false;
        return;
    };

    let touch_position = touches.iter().next().map(|touch| touch.position());
    let mouse_position = window.cursor_position();
    let Some(screen_position) = touch_position.or(mouse_position) else {
        aim_pointer.world_position = None;
        aim_pointer.pressed = false;
        return;
    };

    let Some(world_position) = screen_to_world(screen_position, window, camera, projection) else {
        aim_pointer.world_position = None;
        aim_pointer.pressed = false;
        return;
    };
    let direction = world_position - player.translation.truncate();
    aim_pointer.world_position = Some(world_position);
    aim_pointer.direction = if direction.length_squared() <= f32::EPSILON {
        aim_pointer.direction
    } else {
        direction.normalize()
    };
    aim_pointer.pressed = mouse_buttons.pressed(MouseButton::Left) || touch_position.is_some();
}

pub(crate) fn sync_aim_mode_cue(
    control_mode: Res<PlayerControlMode>,
    player: Query<&Transform, (With<Player>, Without<AimModeCue>)>,
    mut cue: Query<(&mut Transform, &mut Visibility), (With<AimModeCue>, Without<Player>)>,
) {
    let (Ok(player), Ok((mut cue_transform, mut visibility))) = (player.single(), cue.single_mut())
    else {
        return;
    };

    if control_mode.is_aiming() {
        *visibility = Visibility::Visible;
        cue_transform.translation.x = player.translation.x;
        cue_transform.translation.y = player.translation.y;
    } else {
        *visibility = Visibility::Hidden;
    }
}
