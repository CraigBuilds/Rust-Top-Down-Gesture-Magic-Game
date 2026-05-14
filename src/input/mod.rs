use bevy::prelude::*;

pub mod control_mode;
pub mod movement;
pub mod virtual_joystick;

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<movement::MovementIntent>()
            .init_resource::<virtual_joystick::VirtualJoystick>()
            .init_resource::<control_mode::PlayerControlMode>()
            .init_resource::<control_mode::AimPointer>()
            .add_systems(
                Startup,
                (
                    virtual_joystick::spawn_virtual_joystick,
                    control_mode::spawn_aim_mode_cue,
                ),
            )
            .add_systems(
                Update,
                (
                    control_mode::toggle_control_mode
                        .in_set(InputSet::ReadControls)
                        .after(crate::gestures::GestureSet::Recognize),
                    control_mode::update_aim_pointer
                        .in_set(InputSet::ReadControls)
                        .after(control_mode::toggle_control_mode),
                    virtual_joystick::update_virtual_joystick
                        .in_set(InputSet::ReadControls)
                        .after(control_mode::toggle_control_mode),
                    control_mode::sync_aim_mode_cue
                        .in_set(InputSet::SyncVisuals)
                        .after(crate::game::camera::CameraSet::Follow),
                    virtual_joystick::position_joystick_visuals
                        .in_set(InputSet::SyncVisuals)
                        .after(crate::game::camera::CameraSet::Follow),
                ),
            );
    }
}

#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone)]
pub(crate) enum InputSet {
    ReadControls,
    SyncVisuals,
}
