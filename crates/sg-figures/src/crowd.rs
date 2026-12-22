//! Elbow room. In the rules everybody is a small round thing, so that armies get through narrow places; the models are wider than that, and a
//! troop would stand inside itself. So those on the screen draw a little apart from each other, only in the picture.

use crate::{
    actor::passed,
    follow::toward,
    stage::{Figure, Who},
};
use bevy::prelude::*;
use sg_view::{
    Game, Mode, between,
    c::{Go, PlayerId, Pos},
    height, pos_at,
};

/// Farther than this, in metres, nobody stands from where the rules have him.
const FAR: f32 = 1.3;
/// A step of the ground that nobody is pushed over.
const EDGE: f32 = 0.8;

/// Half the width of a model as it is seen, in metres; and how much smaller than in its file it is drawn, for the bulky ones.
pub fn room(key: &str, radius: f32) -> (f32, f32) {
    match key {
        "mule" => (0.95, 1.0),
        "rivet" | "torcher" | "lookout" | "bosun" => (0.52, 1.0),
        "skipjack" => (1.05, 1.0),
        "dozer" => (1.7, 0.86),
        "hoist" => (1.5, 0.88),
        "piledriver" => (1.8, 0.86),
        "boxcar" => (2.05, 0.82),
        "kettle" => (1.6, 0.82),
        "gull" => (1.4, 1.0),
        "dredger" => (2.1, 0.92),
        "landship" => (2.8, 0.92),
        "siphon" | "snapper" | "amaranth" => (0.7, 1.0),
        "nipper" | "gleaner" | "flint" | "glint" => (0.62, 1.0),
        "urchin" | "volt" | "courser" | "viridian" => (0.8, 1.0),
        "bulwark" | "nautilus" => (1.4, 0.92),
        "angler" | "sunlance" => (1.0, 1.0),
        "inkweaver" | "puffer" | "lantern" | "bastion" => (1.2, 1.0),
        "manta" => (2.2, 0.86),
        "leviathan" => (3.2, 0.95),
        "gloss" | "kaleido" => (0.95, 1.0),
        "pyre" => (1.3, 0.92),
        "flare" => (1.45, 0.95),
        "aurora" => (2.0, 0.95),
        "facet" => (0.5, 1.0),
        "rosewindow" => (2.4, 1.0),
        _ => (radius, 1.0),
    }
}

pub struct One {
    who: Entity,
    pos: Pos,
    /// Where it is drawn now: x and z.
    at: Vec2,
    room: f32,
    flies: bool,
    player: PlayerId,
    push: Vec2,
    many: f32,
}

pub fn spread(
    time: Res<Time>,
    mode: Res<Mode>,
    game: Res<Game>,
    mut figures: Query<(Entity, &mut Figure)>,
    mut all: Local<Vec<One>>,
) {
    let dt = passed(&time, *mode, &game);
    if dt <= 0.0 {
        return;
    }
    all.clear();
    for (who, mut f) in &mut figures {
        let Some(Who::Unit(id)) = f.who else { continue };
        if f.building {
            continue;
        }
        let Some(u) = game.sim.units.get(id).filter(|u| game.shows(u)) else { continue };
        // Those who are thrown fly straight, and those who fuse want to be close.
        if matches!(u.go, Go::Flung(..)) || u.vit.melt.is_some() {
            f.aside *= 1.0 - toward(6.0, dt);
            continue;
        }
        let at = between(u.was, u.at, game.part);
        let at = Vec2::new(at.x, at.z) + f.aside;
        all.push(One { who, pos: u.at, at, room: f.room * f.size, flies: f.flies, player: u.player, push: Vec2::ZERO, many: 0.0 });
    }
    all.sort_unstable_by(|a, b| a.at.x.total_cmp(&b.at.x));
    let widest = all.iter().fold(0.0f32, |most, one| most.max(one.room));
    for i in 0..all.len() {
        let (left, right) = all.split_at_mut(i + 1);
        let Some(a) = left.last_mut() else { continue };
        for b in right {
            let off = b.at - a.at;
            if off.x > a.room + widest {
                break;
            }
            let keep = (a.room + b.room) * 0.92;
            let far = off.length();
            if a.flies != b.flies || far >= keep {
                continue;
            }
            let way = if far > 0.01 { off / far } else { Vec2::from_angle(i as f32 * 2.4) };
            // Enemies stay near enough for their blows to reach.
            let deep = (keep - far) * if a.player == b.player { 1.0 } else { 0.25 };
            let share = b.room / (a.room + b.room);
            a.push -= way * deep * share;
            b.push += way * deep * (1.0 - share);
            a.many += 1.0;
            b.many += 1.0;
        }
    }
    for one in all.iter() {
        let Ok((_, mut f)) = figures.get_mut(one.who) else { continue };
        let home = f.aside * (1.0 - toward(0.7, dt));
        let new = home + one.push / one.many.sqrt().max(1.0) * toward(5.0, dt);
        let new = new.clamp_length_max((f.room * f.size * 0.7).min(FAR));
        let own = one.at - f.aside;
        let floor = |p: Vec2| height(&game.sim.map, pos_at(Vec3::new(p.x, 0.0, p.y)));
        let edge = !f.flies && one.many > 0.0 && (floor(own + new) - height(&game.sim.map, one.pos)).abs() > EDGE;
        f.aside = if edge { f.aside * (1.0 - toward(6.0, dt)) } else { new };
    }
}
