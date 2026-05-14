use bevy::input_focus::InputFocus;
use bevy::prelude::*;

use super::{HudActionRequested, HudMenuAction, HudState};
use crate::gestures::recognizers::{format_primitive_sequence, spell_book_entries};

const HUD_PANEL: Color = Color::srgba(0.08, 0.10, 0.12, 0.72);
const HUD_PANEL_BORDER: Color = Color::srgba(1.0, 1.0, 1.0, 0.18);
const HUD_TEXT: Color = Color::srgb(0.96, 0.98, 0.92);
const HEALTH_FILL: Color = Color::srgb(0.95, 0.18, 0.22);
const HEALTH_TRACK: Color = Color::srgba(0.02, 0.03, 0.04, 0.55);
const MANA_FILL: Color = Color::srgb(0.24, 0.58, 1.0);
const MANA_TRACK: Color = Color::srgba(0.02, 0.03, 0.05, 0.58);
const BUTTON_NORMAL: Color = Color::srgba(0.12, 0.16, 0.18, 0.82);
const BUTTON_HOVERED: Color = Color::srgba(0.18, 0.24, 0.27, 0.90);
const BUTTON_PRESSED: Color = Color::srgba(0.30, 0.56, 0.44, 0.95);
const BUTTON_BORDER: Color = Color::srgba(1.0, 1.0, 1.0, 0.24);
const BUTTON_BORDER_ACTIVE: Color = Color::srgba(1.0, 0.96, 0.72, 0.78);

#[derive(Component)]
#[require(Node, BackgroundColor, GlobalZIndex)]
pub(super) struct HudRoot;

#[derive(Component)]
#[require(Node, BackgroundColor)]
pub(super) struct HudTopBar;

#[derive(Component)]
#[require(Node, BackgroundColor)]
pub(super) struct HudStatsCluster;

#[derive(Component)]
#[require(Node, BackgroundColor, BorderColor)]
pub(super) struct HudStatPanel;

#[derive(Component)]
#[require(Node, BackgroundColor)]
pub(super) struct HudHealthBarTrack;

#[derive(Component)]
#[require(Node, BackgroundColor)]
pub(super) struct HudHealthFill;

#[derive(Component)]
#[require(Text, TextFont, TextColor)]
pub(super) struct HudHealthText;

#[derive(Component)]
#[require(Node, BackgroundColor)]
pub(super) struct HudManaBarTrack;

#[derive(Component)]
#[require(Node, BackgroundColor)]
pub(super) struct HudManaFill;

#[derive(Component)]
#[require(Text, TextFont, TextColor)]
pub(super) struct HudManaText;

#[derive(Component)]
#[require(Text, TextFont, TextColor)]
pub(super) struct HudScoreText;

#[derive(Component)]
#[require(Text, TextFont, TextColor)]
pub(super) struct HudExperienceText;

#[derive(Component)]
#[require(Text, TextFont, TextColor)]
pub(super) struct HudRelicText;

#[derive(Component)]
#[require(Text, TextFont, TextColor)]
pub(super) struct HudQuestText;

#[derive(Component)]
#[require(Text, TextFont, TextColor)]
pub(super) struct HudDialogueText;

#[derive(Component)]
#[require(Node, BackgroundColor)]
pub(super) struct HudMenuButtonRow;

#[derive(Component)]
#[require(Button, Node, BackgroundColor, BorderColor)]
pub(super) struct HudMenuButton {
    action: HudMenuAction,
}

#[derive(Component)]
#[require(Text, TextFont, TextColor)]
pub(super) struct HudStaticText;

#[derive(Component)]
#[require(Node, BackgroundColor, BorderColor, Visibility)]
pub(super) struct HudSpellBookPanel;

#[derive(Component)]
#[require(Text, TextFont, TextColor)]
pub(super) struct HudSpellBookText;

pub(super) fn spawn_hud(mut commands: Commands, hud: Res<HudState>) {
    let mut root = commands.spawn(HudRoot);
    root.insert(Node {
        position_type: PositionType::Absolute,
        width: pct(100.0),
        height: pct(100.0),
        ..default()
    });
    root.insert(BackgroundColor(Color::NONE));
    root.insert(GlobalZIndex(100));
    root.with_children(|root| {
        spawn_top_bar(root, &hud);
        spawn_spell_book_panel(root);
    });
}

pub(super) fn sync_hud_state(
    hud: Res<HudState>,
    mut texts: Query<(
        &mut Text,
        Option<&HudHealthText>,
        Option<&HudManaText>,
        Option<&HudScoreText>,
        Option<&HudExperienceText>,
        Option<&HudRelicText>,
        Option<&HudQuestText>,
        Option<&HudDialogueText>,
    )>,
    mut fill_nodes: Query<(&mut Node, Option<&HudHealthFill>, Option<&HudManaFill>)>,
) {
    if !hud.is_changed() {
        return;
    }

    for (mut text, health, mana, score, experience, relic, quest, dialogue) in &mut texts {
        if health.is_some() {
            **text = format!("Health {}/{}", hud.health.current, hud.health.max);
        } else if mana.is_some() {
            **text = format!(
                "Mana {:.0}/{:.0}",
                hud.mana.current.ceil(),
                hud.mana.max.ceil()
            );
        } else if score.is_some() {
            **text = format!("Score {}", hud.score);
        } else if experience.is_some() {
            **text = format!("XP {}", hud.experience);
        } else if relic.is_some() {
            **text = format!("Relics {}", hud.relic_shards);
        } else if quest.is_some() {
            **text = hud.quest_line.clone();
        } else if dialogue.is_some() {
            **text = hud.dialogue_line.clone();
        }
    }

    for (mut node, health_fill, mana_fill) in &mut fill_nodes {
        if health_fill.is_some() {
            node.width = pct(hud.health.ratio().clamp(0.0, 1.0) * 100.0);
        } else if mana_fill.is_some() {
            node.width = pct(hud.mana.ratio().clamp(0.0, 1.0) * 100.0);
        }
    }
}

pub(super) fn handle_hud_buttons(
    mut input_focus: ResMut<InputFocus>,
    mut actions: MessageWriter<HudActionRequested>,
    mut spell_book_panels: Query<&mut Visibility, With<HudSpellBookPanel>>,
    mut buttons: Query<
        (
            Entity,
            &Interaction,
            &HudMenuButton,
            &mut BackgroundColor,
            &mut BorderColor,
            &mut Button,
        ),
        Changed<Interaction>,
    >,
) {
    for (entity, interaction, button, mut background, mut border, mut accessibility_button) in
        &mut buttons
    {
        match *interaction {
            Interaction::Pressed => {
                input_focus.set(entity);
                *background = BackgroundColor(BUTTON_PRESSED);
                *border = BorderColor::all(BUTTON_BORDER_ACTIVE);
                actions.write(HudActionRequested {
                    action: button.action,
                });
                if button.action == HudMenuAction::SpellBook {
                    toggle_spell_book_panel(&mut spell_book_panels);
                }
                accessibility_button.set_changed();
            }
            Interaction::Hovered => {
                input_focus.set(entity);
                *background = BackgroundColor(BUTTON_HOVERED);
                *border = BorderColor::all(BUTTON_BORDER_ACTIVE);
                accessibility_button.set_changed();
            }
            Interaction::None => {
                input_focus.clear();
                *background = BackgroundColor(BUTTON_NORMAL);
                *border = BorderColor::all(BUTTON_BORDER);
            }
        }
    }
}

pub(super) fn log_hud_action_requests(mut actions: MessageReader<HudActionRequested>) {
    for action in actions.read() {
        info!("HUD action requested: {:?}", action.action);
    }
}

fn toggle_spell_book_panel(panels: &mut Query<&mut Visibility, With<HudSpellBookPanel>>) {
    for mut visibility in panels.iter_mut() {
        *visibility = match *visibility {
            Visibility::Hidden => Visibility::Visible,
            _ => Visibility::Hidden,
        };
    }
}

fn spawn_top_bar(parent: &mut ChildSpawnerCommands, hud: &HudState) {
    let mut top_bar = parent.spawn(HudTopBar);
    top_bar.insert(Node {
        position_type: PositionType::Absolute,
        top: px(10.0),
        left: px(8.0),
        right: px(8.0),
        flex_direction: FlexDirection::Row,
        flex_wrap: FlexWrap::Wrap,
        align_items: AlignItems::Start,
        align_content: AlignContent::Start,
        justify_content: JustifyContent::FlexStart,
        row_gap: px(8.0),
        column_gap: px(8.0),
        ..default()
    });
    top_bar.insert(BackgroundColor(Color::NONE));
    top_bar.with_children(|top_bar| {
        spawn_stats_cluster(top_bar, hud);
        spawn_quest_panel(top_bar, hud);
        spawn_button_row(top_bar);
    });
}

fn spawn_stats_cluster(parent: &mut ChildSpawnerCommands, hud: &HudState) {
    let mut cluster = parent.spawn(HudStatsCluster);
    cluster.insert(Node {
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Start,
        column_gap: px(8.0),
        flex_shrink: 0.0,
        ..default()
    });
    cluster.insert(BackgroundColor(Color::NONE));
    cluster.with_children(|cluster| {
        spawn_health_panel(cluster, hud);
        spawn_mana_panel(cluster, hud);
        spawn_score_panel(cluster, hud);
    });
}

fn spawn_health_panel(parent: &mut ChildSpawnerCommands, hud: &HudState) {
    let mut panel = parent.spawn(HudStatPanel);
    panel.insert(panel_node(190.0, 58.0));
    panel.insert(BackgroundColor(HUD_PANEL));
    panel.insert(BorderColor::all(HUD_PANEL_BORDER));
    panel.with_children(|panel| {
        let mut label = panel.spawn(HudHealthText);
        label.insert(Text::new(format!(
            "Health {}/{}",
            hud.health.current, hud.health.max
        )));
        label.insert(TextFont::from_font_size(16.0));
        label.insert(TextColor(HUD_TEXT));
        label.insert(TextShadow::default());

        let mut track = panel.spawn(HudHealthBarTrack);
        track.insert(Node {
            width: pct(100.0),
            height: px(8.0),
            border_radius: BorderRadius::all(px(4.0)),
            ..default()
        });
        track.insert(BackgroundColor(HEALTH_TRACK));
        track.with_children(|track| {
            let mut fill = track.spawn(HudHealthFill);
            fill.insert(Node {
                width: pct(hud.health.ratio().clamp(0.0, 1.0) * 100.0),
                height: pct(100.0),
                border_radius: BorderRadius::all(px(4.0)),
                ..default()
            });
            fill.insert(BackgroundColor(HEALTH_FILL));
        });
    });
}

fn spawn_mana_panel(parent: &mut ChildSpawnerCommands, hud: &HudState) {
    let mut panel = parent.spawn(HudStatPanel);
    panel.insert(panel_node(170.0, 58.0));
    panel.insert(BackgroundColor(HUD_PANEL));
    panel.insert(BorderColor::all(HUD_PANEL_BORDER));
    panel.with_children(|panel| {
        let mut label = panel.spawn(HudManaText);
        label.insert(Text::new(format!(
            "Mana {:.0}/{:.0}",
            hud.mana.current.ceil(),
            hud.mana.max.ceil()
        )));
        label.insert(TextFont::from_font_size(16.0));
        label.insert(TextColor(HUD_TEXT));
        label.insert(TextShadow::default());

        let mut track = panel.spawn(HudManaBarTrack);
        track.insert(Node {
            width: pct(100.0),
            height: px(8.0),
            border_radius: BorderRadius::all(px(4.0)),
            ..default()
        });
        track.insert(BackgroundColor(MANA_TRACK));
        track.with_children(|track| {
            let mut fill = track.spawn(HudManaFill);
            fill.insert(Node {
                width: pct(hud.mana.ratio().clamp(0.0, 1.0) * 100.0),
                height: pct(100.0),
                border_radius: BorderRadius::all(px(4.0)),
                ..default()
            });
            fill.insert(BackgroundColor(MANA_FILL));
        });
    });
}

fn spawn_score_panel(parent: &mut ChildSpawnerCommands, hud: &HudState) {
    let mut panel = parent.spawn(HudStatPanel);
    panel.insert(Node {
        width: px(118.0),
        height: px(58.0),
        padding: UiRect::all(px(8.0)),
        border: UiRect::all(px(2.0)),
        border_radius: BorderRadius::all(px(8.0)),
        flex_direction: FlexDirection::Column,
        row_gap: px(1.0),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    });
    panel.insert(BackgroundColor(HUD_PANEL));
    panel.insert(BorderColor::all(HUD_PANEL_BORDER));
    panel.with_children(|panel| {
        let mut label = panel.spawn(HudScoreText);
        label.insert(Text::new(format!("Score {}", hud.score)));
        label.insert(TextFont::from_font_size(15.0));
        label.insert(TextColor(HUD_TEXT));
        label.insert(TextShadow::default());

        let mut label = panel.spawn(HudExperienceText);
        label.insert(Text::new(format!("XP {}", hud.experience)));
        label.insert(TextFont::from_font_size(13.0));
        label.insert(TextColor(HUD_TEXT));
        label.insert(TextShadow::default());

        let mut label = panel.spawn(HudRelicText);
        label.insert(Text::new(format!("Relics {}", hud.relic_shards)));
        label.insert(TextFont::from_font_size(13.0));
        label.insert(TextColor(HUD_TEXT));
        label.insert(TextShadow::default());
    });
}

fn spawn_quest_panel(parent: &mut ChildSpawnerCommands, hud: &HudState) {
    let mut panel = parent.spawn(HudStatPanel);
    panel.insert(Node {
        width: px(188.0),
        min_width: px(176.0),
        max_width: pct(100.0),
        height: px(58.0),
        padding: UiRect::all(px(8.0)),
        border: UiRect::all(px(2.0)),
        border_radius: BorderRadius::all(px(8.0)),
        flex_direction: FlexDirection::Column,
        row_gap: px(2.0),
        flex_grow: 1.0,
        flex_shrink: 1.0,
        justify_content: JustifyContent::Center,
        ..default()
    });
    panel.insert(BackgroundColor(HUD_PANEL));
    panel.insert(BorderColor::all(HUD_PANEL_BORDER));
    panel.with_children(|panel| {
        let mut quest = panel.spawn(HudQuestText);
        quest.insert(Text::new(hud.quest_line.clone()));
        quest.insert(TextFont::from_font_size(13.0));
        quest.insert(TextColor(HUD_TEXT));
        quest.insert(TextShadow::default());

        let mut dialogue = panel.spawn(HudDialogueText);
        dialogue.insert(Text::new(hud.dialogue_line.clone()));
        dialogue.insert(TextFont::from_font_size(12.0));
        dialogue.insert(TextColor(Color::srgb(0.88, 0.96, 1.0)));
        dialogue.insert(TextShadow::default());
    });
}

fn spawn_button_row(parent: &mut ChildSpawnerCommands) {
    let mut row = parent.spawn(HudMenuButtonRow);
    row.insert(Node {
        flex_direction: FlexDirection::Row,
        column_gap: px(6.0),
        flex_shrink: 0.0,
        ..default()
    });
    row.insert(BackgroundColor(Color::NONE));
    row.with_children(|row| {
        for action in [
            HudMenuAction::MainMenu,
            HudMenuAction::Map,
            HudMenuAction::Inventory,
            HudMenuAction::AimMode,
            HudMenuAction::SpellBook,
        ] {
            spawn_menu_button(row, action);
        }
    });
}

fn spawn_menu_button(parent: &mut ChildSpawnerCommands, action: HudMenuAction) {
    let mut button = parent.spawn(HudMenuButton { action });
    button.insert(Node {
        width: px(54.0),
        height: px(44.0),
        border: UiRect::all(px(2.0)),
        border_radius: BorderRadius::all(px(8.0)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    });
    button.insert(BackgroundColor(BUTTON_NORMAL));
    button.insert(BorderColor::all(BUTTON_BORDER));
    button.with_children(|button| {
        let mut label = button.spawn(HudStaticText);
        label.insert(Text::new(action.label()));
        label.insert(TextFont::from_font_size(13.0));
        label.insert(TextColor(HUD_TEXT));
    });
}

fn spawn_spell_book_panel(parent: &mut ChildSpawnerCommands) {
    let mut panel = parent.spawn(HudSpellBookPanel);
    panel.insert(Node {
        position_type: PositionType::Absolute,
        top: px(76.0),
        right: px(10.0),
        width: px(342.0),
        max_width: pct(94.0),
        padding: UiRect::all(px(10.0)),
        border: UiRect::all(px(2.0)),
        border_radius: BorderRadius::all(px(8.0)),
        flex_direction: FlexDirection::Column,
        row_gap: px(6.0),
        ..default()
    });
    panel.insert(BackgroundColor(Color::srgba(0.06, 0.08, 0.09, 0.92)));
    panel.insert(BorderColor::all(HUD_PANEL_BORDER));
    panel.insert(Visibility::Hidden);
    panel.with_children(|panel| {
        let mut title = panel.spawn(HudSpellBookText);
        title.insert(Text::new("Spell Book"));
        title.insert(TextFont::from_font_size(18.0));
        title.insert(TextColor(HUD_TEXT));
        title.insert(TextShadow::default());

        for entry in spell_book_entries() {
            let combo = format_primitive_sequence(entry.sequence);
            let mut row = panel.spawn(HudSpellBookText);
            row.insert(Text::new(format!("{}: {}", entry.kind.label(), combo)));
            row.insert(TextFont::from_font_size(13.0));
            row.insert(TextColor(Color::srgb(0.88, 0.96, 1.0)));
            row.insert(TextShadow::default());
        }
    });
}

fn panel_node(width: f32, height: f32) -> Node {
    Node {
        width: px(width),
        height: px(height),
        padding: UiRect::all(px(8.0)),
        border: UiRect::all(px(2.0)),
        border_radius: BorderRadius::all(px(8.0)),
        flex_direction: FlexDirection::Column,
        row_gap: px(6.0),
        justify_content: JustifyContent::Center,
        ..default()
    }
}

fn px(value: f32) -> Val {
    Val::Px(value)
}

fn pct(value: f32) -> Val {
    Val::Percent(value)
}
