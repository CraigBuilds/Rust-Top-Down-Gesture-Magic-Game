use bevy::input_focus::InputFocus;
use bevy::prelude::*;

mod state;
mod ui;

pub(crate) use state::{HudActionRequested, HudMenuAction, HudState};

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InputFocus>()
            .init_resource::<HudState>()
            .add_message::<HudActionRequested>()
            .add_systems(Startup, ui::spawn_hud)
            .add_systems(
                Update,
                (
                    ui::sync_hud_state,
                    ui::handle_hud_buttons,
                    ui::log_hud_action_requests,
                ),
            );
    }
}
