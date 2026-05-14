use bevy::prelude::*;

#[derive(Resource, Debug, Clone)]
pub(crate) struct HudState {
    pub health: HudHealth,
    pub mana: HudMana,
    pub score: u32,
    pub experience: u32,
    pub relic_shards: u32,
    pub quest_line: String,
    pub dialogue_line: String,
}

impl Default for HudState {
    fn default() -> Self {
        Self {
            health: HudHealth {
                current: 100,
                max: 100,
            },
            mana: HudMana {
                current: 100.0,
                max: 100.0,
            },
            score: 0,
            experience: 0,
            relic_shards: 0,
            quest_line: "No active quest".to_string(),
            dialogue_line: String::new(),
        }
    }
}

impl HudState {
    pub(crate) fn set_mana(&mut self, current: f32, max: f32) {
        self.mana = HudMana {
            current: current.clamp(0.0, max.max(0.0)),
            max: max.max(0.0),
        };
    }
}

#[derive(Debug, Copy, Clone)]
pub(crate) struct HudHealth {
    pub current: u32,
    pub max: u32,
}

impl HudHealth {
    pub fn ratio(self) -> f32 {
        if self.max == 0 {
            return 0.0;
        }

        self.current as f32 / self.max as f32
    }
}

#[derive(Debug, Copy, Clone)]
pub(crate) struct HudMana {
    pub current: f32,
    pub max: f32,
}

impl HudMana {
    pub fn ratio(self) -> f32 {
        if self.max <= f32::EPSILON {
            return 0.0;
        }

        self.current / self.max
    }
}

#[derive(Message, Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) struct HudActionRequested {
    pub action: HudMenuAction,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) enum HudMenuAction {
    MainMenu,
    Map,
    Inventory,
    AimMode,
    SpellBook,
}

impl HudMenuAction {
    pub const fn label(self) -> &'static str {
        match self {
            Self::MainMenu => "Menu",
            Self::Map => "Map",
            Self::Inventory => "Bag",
            Self::AimMode => "Aim",
            Self::SpellBook => "Spells",
        }
    }
}
