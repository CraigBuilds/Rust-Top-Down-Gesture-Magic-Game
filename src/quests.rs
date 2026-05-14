use bevy::prelude::*;

use crate::hud::HudState;
use crate::items::CollectibleKind;

#[derive(Resource, Debug, Clone)]
pub(crate) struct QuestLog {
    gather_relics: QuestRecord,
}

impl Default for QuestLog {
    fn default() -> Self {
        Self {
            gather_relics: QuestRecord {
                title: "Echoes Under Stone",
                required: 3,
                progress: 0,
                active: false,
                completed: false,
            },
        }
    }
}

impl QuestLog {
    pub(crate) fn start_gather_relics(&mut self) -> QuestStartResult {
        if self.gather_relics.completed {
            QuestStartResult::AlreadyCompleted
        } else if self.gather_relics.active {
            QuestStartResult::AlreadyActive
        } else {
            self.gather_relics.active = true;
            QuestStartResult::Started
        }
    }

    pub(crate) fn record_collectible(&mut self, kind: CollectibleKind) {
        if kind != CollectibleKind::RelicShard
            || !self.gather_relics.active
            || self.gather_relics.completed
        {
            return;
        }

        self.gather_relics.progress =
            (self.gather_relics.progress + 1).min(self.gather_relics.required);
        if self.gather_relics.progress >= self.gather_relics.required {
            self.gather_relics.completed = true;
        }
    }

    pub(crate) fn sync_hud(&self, hud: &mut HudState) {
        hud.quest_line = if self.gather_relics.completed {
            format!("Quest complete: {}", self.gather_relics.title)
        } else if self.gather_relics.active {
            format!(
                "{} {}/{}",
                self.gather_relics.title, self.gather_relics.progress, self.gather_relics.required
            )
        } else {
            "No active quest".to_string()
        };
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) enum QuestStartResult {
    Started,
    AlreadyActive,
    AlreadyCompleted,
}

#[derive(Resource, Debug, Clone)]
pub(crate) struct DialogueState {
    pub(crate) line: String,
    timer_secs: f32,
}

impl Default for DialogueState {
    fn default() -> Self {
        Self {
            line: String::new(),
            timer_secs: 0.0,
        }
    }
}

impl DialogueState {
    pub(crate) fn say(&mut self, line: impl Into<String>) {
        self.line = line.into();
        self.timer_secs = 5.0;
    }
}

#[derive(Debug, Clone)]
struct QuestRecord {
    title: &'static str,
    required: u32,
    progress: u32,
    active: bool,
    completed: bool,
}

pub struct QuestPlugin;

impl Plugin for QuestPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<QuestLog>()
            .init_resource::<DialogueState>()
            .add_systems(Update, sync_quest_hud);
    }
}

fn sync_quest_hud(
    time: Res<Time>,
    log: ResMut<QuestLog>,
    mut dialogue: ResMut<DialogueState>,
    mut hud: ResMut<HudState>,
) {
    log.sync_hud(&mut hud);

    if dialogue.timer_secs > 0.0 {
        dialogue.timer_secs = (dialogue.timer_secs - time.delta_secs()).max(0.0);
    }

    hud.dialogue_line = if dialogue.timer_secs > 0.0 {
        dialogue.line.clone()
    } else {
        String::new()
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relic_quest_completes_after_required_items() {
        let mut log = QuestLog::default();

        assert_eq!(log.start_gather_relics(), QuestStartResult::Started);
        log.record_collectible(CollectibleKind::RelicShard);
        log.record_collectible(CollectibleKind::RelicShard);
        log.record_collectible(CollectibleKind::RelicShard);

        let mut hud = HudState::default();
        log.sync_hud(&mut hud);
        assert!(hud.quest_line.contains("complete"));
    }
}
