use bevy::prelude::*;

#[derive(Resource, Debug, Copy, Clone)]
pub(crate) struct MovementIntent {
    pub direction: Vec2,
}

impl Default for MovementIntent {
    fn default() -> Self {
        Self {
            direction: Vec2::ZERO,
        }
    }
}
