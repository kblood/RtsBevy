//! Fills [`Pointer`]: what the mouse is on.

use crate::{
    Input,
    beam::{Beam, Lens},
    mouse::Hand,
};
use bevy::prelude::*;
use sg_contract::{Field, FieldId, Good, KindId, Pos, Unit, UnitId, WreckId, footprint};
use sg_view::{Game, Mode, Pointer, TILE, height, metres, place, spot};

/// So many dots from its middle a small one can still be hit.
const NEAREST: f32 = 13.0;

/// What does not belong into the shared [`Pointer`].
#[derive(Resource, Default)]
pub(crate) struct Under {
    /// A building of the enemy that is not in sight now, but remembered.
    pub remembered: Option<(UnitId, Pos)>,
}

/// How tall one is, in metres; the sheet knows it, else a guess by its width.
pub(crate) fn tall(game: &Game, kind: KindId) -> f32 {
    let k = game.rules.kind(kind);
    let guess = if let Some((w, h)) = k.size { f32::from(w.min(h)) * TILE * 0.8 } else { metres(k.radius) * 2.4 };
    game.sheet(kind).map_or(guess, |s| s.height).clamp(0.6, 9.0)
}
/// Where it stands in the picture.
pub(crate) fn feet(game: &Game, u: &Unit) -> Vec3 {
    spot(game.map(), &game.rules, u, game.part)
}

pub(crate) fn point(
    game: Res<Game>,
    mode: Res<Mode>,
    input: Input,
    lens: Res<Lens>,
    hand: Res<Hand>,
    mut pointer: ResMut<Pointer>,
    mut under: ResMut<Under>,
) {
    *pointer = Pointer { on_panel: pointer.on_panel, from: pointer.from, ..default() };
    under.remembered = None;
    if *mode == Mode::Title || pointer.on_panel && !hand.boxing() {
        return;
    }
    let Some(beam) = input.mouse.0.and_then(|dot| lens.beam(dot)) else { return };
    let Some(at) = beam.ground(game.map()) else { return };
    pointer.ground = Some(at);
    pointer.tile = game.inside(at);
    if hand.boxing() {
        return;
    }
    // Whoever stands behind a cliff is not meant; but feet may be a little under the edge.
    let far = at.distance(beam.from) + 2.0;
    pointer.unit = unit(&game, &lens, &beam, far, |_, _| true);
    if pointer.unit.is_none() {
        under.remembered = remembered(&game, &beam);
        pointer.wreck = wreck(&game, &lens, &beam, far);
        if pointer.wreck.is_none() {
            pointer.field = field(&game, &beam, at);
        }
    }
}

/// The one the beam passes nearest to, measured by its size on the screen. Buildings are hit by their walls, and whoever stands before
/// them comes first.
pub(crate) fn unit(game: &Game, lens: &Lens, beam: &Beam, far: f32, fits: impl Fn(UnitId, &Unit) -> bool) -> Option<UnitId> {
    let mut best: (f32, f32, Option<UnitId>) = (1.0, 0.0, None);
    let mut house: (f32, Option<UnitId>) = (f32::MAX, None);
    for (id, u) in game.sim.units.iter() {
        if !game.shows(u) || !fits(id, u) {
            continue;
        }
        let k = game.rules.kind(u.kind);
        if let Some(size) = k.size {
            if let Some(t) = walls(game, beam, u.at, size, u.kind)
                && t < house.0
            {
                house = (t, Some(id));
            }
            continue;
        }
        let feet = feet(game, u);
        // Roughly: most are nowhere near.
        let rough = (feet - beam.from).cross(beam.along).length_squared();
        if rough > 100.0 {
            continue;
        }
        let (miss, along) = beam.passes(feet, tall(game, u.kind) * 0.85);
        let wide = (metres(k.radius) + lens.metres(along) * 4.0).max(lens.metres(along) * NEAREST);
        let share = miss / wide;
        if share < best.0 && (k.flies || along < far) {
            best = (share, along, Some(id));
        }
    }
    match (best.2, house.1) {
        // Behind the house: the house is what one sees.
        (Some(_), Some(h)) if best.1 > house.0 + 6.0 => Some(h),
        (Some(id), _) => Some(id),
        (None, h) => h,
    }
}
fn walls(game: &Game, beam: &Beam, at: Pos, (w, h): (u8, u8), kind: KindId) -> Option<f32> {
    let half = Vec3::new(f32::from(w), 0.0, f32::from(h)) * TILE * 0.5 - Vec3::new(0.15, 0.0, 0.15);
    let mut foot = place(at);
    foot.y = height(game.map(), at);
    // Tall thin tops are no easier to hit than what is below them.
    let up = tall(game, kind).min(f32::from(w.max(h)) * TILE);
    // Roofs and masts are slimmer than walls: whoever works behind the house can still be clicked beside them.
    let body = beam.enters(foot - half, foot + half + Vec3::Y * up * 0.5);
    let top = beam.enters(foot - half * 0.6, foot + half * 0.6 + Vec3::Y * up);
    match (body, top) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}
fn remembered(game: &Game, beam: &Beam) -> Option<(UnitId, Pos)> {
    let known = game.sim.known.get(usize::from(game.me.0)).filter(|_| !game.all_seeing)?;
    let hit = known.remembered.iter().filter_map(|r| {
        let size = game.rules.kinds.get(usize::from(r.kind.0))?.size?;
        Some((walls(game, beam, r.at, size, r.kind)?, r))
    });
    hit.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, r)| (r.unit, r.at))
}
fn wreck(game: &Game, lens: &Lens, beam: &Beam, far: f32) -> Option<WreckId> {
    let mut best = (1.0, None);
    for (id, w) in game.sim.wrecks.iter() {
        if game.known(w.at.tile()) == 0 {
            continue;
        }
        let mut foot = place(w.at);
        foot.y = height(game.map(), w.at);
        let (miss, along) = beam.passes(foot, 0.7);
        let share = miss / (metres(game.rules.kind(w.kind).radius).max(lens.metres(along) * NEAREST) + 0.2);
        if share < best.0 && along < far {
            best = (share, Some(id));
        }
    }
    best.1
}
/// Crystals stand up and are hit from the side, too; vents lie flat.
fn field(game: &Game, beam: &Beam, ground: Vec3) -> Option<FieldId> {
    let tile = game.inside(ground);
    let mut best = (f32::MAX, None);
    for (id, f) in game.sim.fields.iter() {
        if f.left <= 0 || game.known(f.at) == 0 {
            continue;
        }
        let on = tile.is_some_and(|t| covers(f, (i32::from(t.x), i32::from(t.y))));
        let miss = if on {
            0.0
        } else if f.good == Good::Salt {
            let mut foot = place(f.middle());
            foot.y = height(game.map(), f.middle());
            if foot.distance_squared(ground) > 36.0 {
                continue;
            }
            beam.passes(foot, 1.3).0
        } else {
            continue;
        };
        if miss < 0.9 && miss < best.0 {
            best = (miss, Some(id));
        }
    }
    best.1
}
fn covers(f: &Field, tile: (i32, i32)) -> bool {
    footprint(f.at, f.size()).any(|t| t == tile)
}
