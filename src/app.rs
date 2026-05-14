use bevy::prelude::*;
#[cfg(not(target_os = "android"))]
use std::path::PathBuf;

use crate::art::palette;
use crate::combat::CombatPlugin;
use crate::effects::EffectsPlugin;
use crate::game::GamePlugin;
use crate::gestures::GesturePlugin;
use crate::hud::HudPlugin;
use crate::input::InputPlugin;
use crate::items::ItemPlugin;
use crate::quests::QuestPlugin;
use crate::world::WorldPlugin;

pub fn build_app() -> App {
    let mut app = App::new();
    app.insert_resource(ClearColor(palette::SKY)).add_plugins((
        DefaultPlugins.set(AssetPlugin {
            file_path: asset_file_path(),
            ..default()
        }),
        InputPlugin,
        WorldPlugin,
        GamePlugin,
        ItemPlugin,
        QuestPlugin,
        GesturePlugin,
        EffectsPlugin,
        CombatPlugin,
        HudPlugin,
    ));
    app
}

#[cfg(target_os = "android")]
fn asset_file_path() -> String {
    "assets".to_string()
}

#[cfg(not(target_os = "android"))]
fn asset_file_path() -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .to_string_lossy()
        .into_owned()
}
