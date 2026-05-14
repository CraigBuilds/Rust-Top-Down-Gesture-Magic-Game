use bevy::prelude::*;
use bevy::sprite::{Anchor, Text2dShadow};

use crate::actors::player::Player;
use crate::art::palette;
use crate::gestures::recognizers::GestureDetected;

const ANNOUNCEMENT_LIFETIME_SECS: f32 = 1.0;
const ANNOUNCEMENT_OFFSET_Y: f32 = 58.0;
const ANNOUNCEMENT_FLOAT_Y: f32 = 18.0;
const ANNOUNCEMENT_Z: f32 = 900.0;

#[derive(Component)]
#[require(Transform, Visibility, Text2d, TextFont, TextColor)]
pub(crate) struct GestureAnnouncement {
    age: f32,
}

pub(crate) fn spawn_gesture_announcements(
    mut commands: Commands,
    mut detected_gestures: MessageReader<GestureDetected>,
    player: Query<&Transform, With<Player>>,
) {
    let Ok(player_transform) = player.single() else {
        detected_gestures.clear();
        return;
    };

    for detected in detected_gestures.read() {
        let position = announcement_position(player_transform.translation, 0.0);
        let mut entity = commands.spawn(GestureAnnouncement { age: 0.0 });
        entity.insert(Text2d::new(detected.kind.label()));
        entity.insert(TextFont::from_font_size(28.0));
        entity.insert(TextColor(palette::gesture_announcement(1.0)));
        entity.insert(TextLayout::new_with_justify(Justify::Center));
        entity.insert(Anchor::CENTER);
        entity.insert(Text2dShadow {
            offset: Vec2::new(2.0, -2.0),
            color: Color::srgba(0.06, 0.05, 0.04, 0.55),
        });
        entity.insert(Transform::from_translation(position));
    }
}

pub(crate) fn fade_gesture_announcements(
    time: Res<Time>,
    mut commands: Commands,
    player: Query<&Transform, (With<Player>, Without<GestureAnnouncement>)>,
    mut announcements: Query<
        (
            Entity,
            &mut GestureAnnouncement,
            &mut Transform,
            &mut TextColor,
        ),
        Without<Player>,
    >,
) {
    let player_translation = player.single().ok().map(|transform| transform.translation);

    for (entity, mut announcement, mut transform, mut color) in &mut announcements {
        announcement.age += time.delta_secs();
        if announcement.age >= ANNOUNCEMENT_LIFETIME_SECS {
            commands.entity(entity).despawn();
            continue;
        }

        let progress = announcement.age / ANNOUNCEMENT_LIFETIME_SECS;
        let alpha = 1.0 - progress;
        color.0 = palette::gesture_announcement(alpha);

        if let Some(player_translation) = player_translation {
            transform.translation = announcement_position(player_translation, progress);
        }
    }
}

fn announcement_position(player_translation: Vec3, progress: f32) -> Vec3 {
    Vec3::new(
        player_translation.x,
        player_translation.y + ANNOUNCEMENT_OFFSET_Y + ANNOUNCEMENT_FLOAT_Y * progress,
        ANNOUNCEMENT_Z,
    )
}
