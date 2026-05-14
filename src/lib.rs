mod actors;
mod app;
mod art;
mod combat;
mod effects;
mod game;
mod gestures;
mod hud;
mod input;
mod items;
mod quests;
mod world;

pub fn run() {
    app::build_app().run();
}

#[cfg(target_os = "android")]
#[bevy::prelude::bevy_main]
pub fn main() {
    run();
}
