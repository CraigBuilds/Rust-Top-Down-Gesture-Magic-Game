use bevy::prelude::*;

#[derive(Resource, Debug, Copy, Clone, PartialEq)]
pub(crate) enum WorldMode {
    Overworld,
    Dungeon { id: IVec2, return_position: Vec2 },
}

impl Default for WorldMode {
    fn default() -> Self {
        Self::Overworld
    }
}

impl WorldMode {
    pub(crate) const fn is_overworld(self) -> bool {
        matches!(self, Self::Overworld)
    }

    pub(crate) const fn is_dungeon(self) -> bool {
        matches!(self, Self::Dungeon { .. })
    }
}
