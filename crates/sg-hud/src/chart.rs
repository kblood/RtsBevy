//! The small map as it lies on its panel: the map of `sg-sight` in the right size, what the camera sees, and rings round alarms.

use crate::log::Log;
use bevy::prelude::*;
use sg_canvas::{Canvas, Ink, Picture, Plot};
use sg_contract::Pos;
use sg_view::{Game, Rig, TILE, pos_at};

/// The angle of the height of the picture, as `sg-view` sets it.
const FOV: f32 = 0.75;

/// Dots of a map of so many tiles.
fn size(wide: u8, high: u8) -> (i32, i32) {
    let (w, h, side) = (i32::from(wide).max(1), i32::from(high).max(1), Plot::<()>::SIDE);
    let most = w.max(h);
    ((w * side / most).max(1), (h * side / most).max(1))
}

/// `aspect`: width of the window by its height.
pub(crate) fn draw(game: &Game, log: &Log, rig: &Rig, aspect: f32, now: f32) -> Picture {
    let (w, h, dots) = sg_sight::minimap(&game.sim, &game.rules, game.me, game.all_seeing);
    let (wide, high) = size(game.map().wide, game.map().high);
    let mut c = Canvas::new(wide as usize, high as usize);
    // Several tiles in one dot: the most colourful one counts, so that no unit is lost.
    let bright = |d: &[u8; 4]| i32::from(d[0].max(d[1]).max(d[2])) - i32::from(d[0].min(d[1]).min(d[2]));
    let span = |i: i32, n: i32, tiles: usize| {
        let from = i as usize * tiles / n as usize;
        from..((i as usize + 1) * tiles / n as usize).max(from + 1)
    };
    for y in 0..high {
        for x in 0..wide {
            let there = span(y, high, h).flat_map(|ty| span(x, wide, w).filter_map(move |tx| (tx < w).then_some(ty * w + tx)));
            if let Some(ink) = there.filter_map(|i| dots.get(i)).max_by_key(|d| bright(d)) {
                c.dot(x, y, *ink);
            }
        }
    }
    let spot = |p: Vec2| (p.x / TILE * wide as f32 / w.max(1) as f32, p.y / TILE * high as f32 / h.max(1) as f32);
    // Rings close in on what is urgent.
    for i in log.items.iter().filter(|i| i.urgent && !i.read && now - i.born < 8.0) {
        if let Some(at) = i.at {
            let (x, y) = spot(sg_view::place(at).xz());
            let r = 3.0 + 9.0 * (1.0 - (now * 1.4).fract());
            ring(&mut c, x, y, r, [255, 70, 50, 255]);
        }
    }
    // Where the lesson or the chapter wants somebody.
    let goals = game.tale.as_ref().map(|t| t.goals()).unwrap_or_default();
    for (at, near) in goals.iter().filter(|g| !g.done).filter_map(|g| g.place) {
        let (x, y) = spot(sg_view::place(at).xz());
        let r = near as f32 / sg_contract::ONE as f32 * wide as f32 / w.max(1) as f32;
        ring(&mut c, x, y, r.max(3.0), [255, 220, 110, 255]);
    }
    let corners = sees(rig, aspect).map(spot);
    for (i, from) in corners.iter().enumerate() {
        c.line(*from, corners[(i + 1) % 4], 1, [255, 246, 220, 255], |_, _| true);
    }
    Picture { wide: c.width, high: c.height, dots: c.dots }
}
fn ring(c: &mut Canvas, x: f32, y: f32, r: f32, ink: Ink) {
    for k in 0..40 {
        let a = k as f32 * std::f32::consts::TAU / 40.0;
        c.dot((x + a.cos() * r) as i32, (y + a.sin() * r) as i32, ink);
    }
}
/// Where the four corners of the picture lie on the ground.
fn sees(rig: &Rig, aspect: f32) -> [Vec2; 4] {
    let back = Quat::from_rotation_y(rig.yaw) * Vec3::new(0.0, rig.pitch.sin(), rig.pitch.cos());
    let eye = rig.focus + back * rig.far;
    let turn = Transform::from_translation(eye).looking_at(rig.focus, Vec3::Y).rotation;
    let k = (FOV * 0.5).tan();
    [(-1.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)].map(|(x, y)| {
        let along = turn * Vec3::new(x * k * aspect, y * k, -1.0);
        // Nearly level: not as far as the horizon.
        let far = ((rig.focus.y - eye.y) / along.y.min(-0.05)).clamp(0.0, 400.0);
        (eye + along * far).xz()
    })
}

/// The place under a dot of the panel, kept on the map.
pub(crate) fn there(game: &Game, dot: IVec2) -> Pos {
    let (w, h) = (game.map().wide, game.map().high);
    let (wide, high) = size(w, h);
    let (map, side) = (Plot::<()>::MAP, Plot::<()>::SIDE);
    let p = dot - IVec2::new(map.x + (side - wide) / 2, map.y + (side - high) / 2);
    let one = |v: i32, dots: i32, tiles: u8| (v.clamp(0, dots - 1) as f32 + 0.5) * f32::from(tiles) * TILE / dots as f32;
    pos_at(Vec3::new(one(p.x, wide, w), 0.0, one(p.y, high, h)))
}
