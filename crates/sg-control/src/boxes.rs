//! The box one draws round units: flat, on the glass, below the panels.

use crate::{Input, mouse::Hand};
use bevy::prelude::*;
use sg_view::{Pointer, Screen};

/// 0 is the inside, 1 to 4 are the edges.
#[derive(Component)]
pub(crate) struct Side(u8);

const LINE: f32 = 2.0;

pub(crate) fn prepare(mut commands: Commands) {
    for nr in 0..5 {
        let colour = if nr == 0 { Color::srgba(0.55, 1.0, 0.6, 0.1) } else { Color::srgba(0.62, 1.0, 0.66, 0.9) };
        commands.spawn((Side(nr), Sprite::from_color(colour, Vec2::ONE), Transform::from_xyz(0.0, 0.0, 8.0), Visibility::Hidden));
    }
}

pub(crate) fn boxes(
    screen: Res<Screen>,
    pointer: Res<Pointer>,
    hand: Res<Hand>,
    input: Input,
    mut sides: Query<(&Side, &mut Sprite, &mut Transform, &mut Visibility)>,
) {
    let corners = pointer.from.zip(input.mouse.0).filter(|_| hand.boxing());
    for (side, mut sprite, mut at, mut seen) in &mut sides {
        let Some((a, b)) = corners else {
            seen.set_if_neq(Visibility::Hidden);
            continue;
        };
        // From dots that begin at the top left to those that begin in the middle.
        let half = screen.size.as_vec2() * 0.5;
        let a = a.clamp(Vec2::splat(-LINE), screen.size.as_vec2() + LINE);
        let (low, high) = (a.min(b), a.max(b));
        let (mid, size) = ((low + high) * 0.5, high - low);
        let (mid, size) = match side.0 {
            0 => (mid, size),
            1 => (Vec2::new(mid.x, low.y), Vec2::new(size.x + LINE, LINE)),
            2 => (Vec2::new(mid.x, high.y), Vec2::new(size.x + LINE, LINE)),
            3 => (Vec2::new(low.x, mid.y), Vec2::new(LINE, size.y)),
            _ => (Vec2::new(high.x, mid.y), Vec2::new(LINE, size.y)),
        };
        sprite.custom_size = Some(size);
        (at.translation.x, at.translation.y) = (mid.x - half.x, half.y - mid.y);
        seen.set_if_neq(Visibility::Inherited);
    }
}
