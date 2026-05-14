use bevy::prelude::*;

use crate::actors::enemies::components::{
    ENEMY_RADIUS, EnemyKind, HEALTH_BAR_HEIGHT, HEALTH_BAR_WIDTH,
};
use crate::art::palette;
use crate::world::generation::EnemyNestKind;

#[derive(Resource)]
pub(super) struct EnemyAssets {
    gloomling_mesh: Handle<Mesh>,
    skitter_mesh: Handle<Mesh>,
    brute_mesh: Handle<Mesh>,
    wisp_mesh: Handle<Mesh>,
    pub(super) eye_mesh: Handle<Mesh>,
    pub(super) projectile_mesh: Handle<Mesh>,
    pub(super) nest_mesh: Handle<Mesh>,
    pub(super) health_bar_track_mesh: Handle<Mesh>,
    pub(super) health_bar_fill_mesh: Handle<Mesh>,
    gloomling_material: Handle<ColorMaterial>,
    skitter_material: Handle<ColorMaterial>,
    brute_material: Handle<ColorMaterial>,
    wisp_material: Handle<ColorMaterial>,
    pub(super) eye_material: Handle<ColorMaterial>,
    pub(super) projectile_material: Handle<ColorMaterial>,
    forest_nest_material: Handle<ColorMaterial>,
    ruin_nest_material: Handle<ColorMaterial>,
    wetland_nest_material: Handle<ColorMaterial>,
    hill_nest_material: Handle<ColorMaterial>,
    pub(super) health_bar_track_material: Handle<ColorMaterial>,
    pub(super) health_bar_fill_material: Handle<ColorMaterial>,
}

impl EnemyAssets {
    pub(super) fn body_mesh(&self, kind: EnemyKind) -> Handle<Mesh> {
        match kind {
            EnemyKind::Gloomling => self.gloomling_mesh.clone(),
            EnemyKind::Skitter => self.skitter_mesh.clone(),
            EnemyKind::EmberBrute => self.brute_mesh.clone(),
            EnemyKind::MireWisp => self.wisp_mesh.clone(),
        }
    }

    pub(super) fn body_material(&self, kind: EnemyKind) -> Handle<ColorMaterial> {
        match kind {
            EnemyKind::Gloomling => self.gloomling_material.clone(),
            EnemyKind::Skitter => self.skitter_material.clone(),
            EnemyKind::EmberBrute => self.brute_material.clone(),
            EnemyKind::MireWisp => self.wisp_material.clone(),
        }
    }

    pub(super) fn nest_material(&self, kind: EnemyNestKind) -> Handle<ColorMaterial> {
        match kind {
            EnemyNestKind::Forest => self.forest_nest_material.clone(),
            EnemyNestKind::Ruin => self.ruin_nest_material.clone(),
            EnemyNestKind::Wetland => self.wetland_nest_material.clone(),
            EnemyNestKind::Hill => self.hill_nest_material.clone(),
        }
    }
}

pub(super) fn setup_enemy_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.insert_resource(EnemyAssets {
        gloomling_mesh: meshes.add(Circle::new(ENEMY_RADIUS)),
        skitter_mesh: meshes.add(RegularPolygon::new(15.0, 3)),
        brute_mesh: meshes.add(RegularPolygon::new(25.0, 7)),
        wisp_mesh: meshes.add(Circle::new(16.0)),
        eye_mesh: meshes.add(Circle::new(4.0)),
        projectile_mesh: meshes.add(Circle::new(5.0)),
        nest_mesh: meshes.add(RegularPolygon::new(38.0, 6)),
        health_bar_track_mesh: meshes.add(Rectangle::new(HEALTH_BAR_WIDTH, HEALTH_BAR_HEIGHT)),
        health_bar_fill_mesh: meshes.add(Rectangle::new(
            HEALTH_BAR_WIDTH - 4.0,
            HEALTH_BAR_HEIGHT - 2.0,
        )),
        gloomling_material: materials.add(palette::ENEMY),
        skitter_material: materials.add(palette::ENEMY_SKITTER),
        brute_material: materials.add(palette::ENEMY_BRUTE),
        wisp_material: materials.add(palette::ENEMY_WISP),
        eye_material: materials.add(palette::ENEMY_EYE),
        projectile_material: materials.add(palette::ENEMY_PROJECTILE),
        forest_nest_material: materials.add(palette::ENEMY_NEST),
        ruin_nest_material: materials.add(Color::srgb(0.42, 0.33, 0.40)),
        wetland_nest_material: materials.add(Color::srgb(0.20, 0.36, 0.34)),
        hill_nest_material: materials.add(Color::srgb(0.45, 0.39, 0.34)),
        health_bar_track_material: materials.add(Color::srgba(0.03, 0.02, 0.02, 0.78)),
        health_bar_fill_material: materials.add(Color::srgb(0.96, 0.12, 0.18)),
    });
}
