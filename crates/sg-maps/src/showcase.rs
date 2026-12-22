//! Everything there is, finished and at peace, in rows for looking at: buildings behind, units before them, a wide lane to the next people.

use crate::{
    home::{self, building, unit},
    paint::{self, Paint, Painter, Turns},
};
use sg_contract::*;

const WIDE: u8 = 64;
const HIGH: u8 = 58;
/// The line on which all rows are centred: a camera that goes along it sees everything.
const LINE: i32 = 32;
/// First tile row of the first people's buildings, from people to people, and from there to the middle of the units.
const FIRST: i32 = 7;
const NEXT: i32 = 14;
const BUILDINGS: i32 = 4;
const UNITS: i32 = 7;
/// Tiles between two buildings; parts between two units.
const GAP: i32 = 2;
const APART: i32 = 9 * ONE / 4;

pub fn make(seats: &[Seat], setup: &Setup, rules: &Rules) -> World {
    let mut p = Painter::new(WIDE, HIGH, Turns::None, 5);
    p.rim(1, Paint::Rock);
    // The shore in front of the last row shows the tide.
    p.band(&[(4, 54), (60, 54)], 3, Paint::Basin);
    p.rect((0, 56), (63, 57), Paint::Deep);
    let (mut w, _) = p.finish();
    w.map.cells.iter_mut().for_each(|c| c.decor = if c.ground == Ground::Land { 0 } else { c.decor });
    home::seat(&mut w, setup, seats, rules);
    for (nr, people) in People::ALL.into_iter().enumerate() {
        let by = PlayerId(nr as u8);
        let top = FIRST + NEXT * nr as i32;
        w.player_mut(by).people = people;
        (w.player_mut(by).salt, w.player_mut(by).glow) = (5000, 3000);
        let of = |building: bool| rules.ids().filter(move |k| rules.kind(*k).people == people && rules.kind(*k).size.is_some() == building);
        let sizes: Vec<(KindId, (u8, u8))> = of(true).filter_map(|k| Some((k, rules.kind(k).size?))).collect();
        let total: i32 = sizes.iter().map(|(_, s)| i32::from(s.0) + GAP).sum::<i32>() - GAP;
        let mut x = LINE - total / 2;
        for (kind, (wide, high)) in sizes {
            // All stand on the same front line.
            let at = Tile::new((x + i32::from(wide) / 2) as u8, (top + BUILDINGS - i32::from(high) + i32::from(high) / 2) as u8);
            x += i32::from(wide) + GAP;
            let k = rules.kind(kind);
            // A reef sits beside salt, the others on a vent.
            if k.on_vent && k.key != "reef" {
                paint::field(&mut w, Good::Glow, (at.x.into(), at.y.into()), paint::VENT);
            }
            if k.main {
                w.map.starts.push(at);
            }
            if k.key == "reef" {
                let salt = paint::field(&mut w, Good::Salt, (at.x.into(), i32::from(at.y) - 1), paint::CRYSTAL);
                let reef = building(&mut w, rules, by, kind, at);
                if let Some(f) = salt.and_then(|f| w.fields.get_mut(f)) {
                    f.used_by = Some(reef);
                }
                if let Some(u) = w.units.get_mut(reef) {
                    (u.harvest.field, u.harvest.good) = (salt, Some(Good::Salt));
                }
            } else {
                building(&mut w, rules, by, kind, at);
            }
        }
        let wide = |k: KindId| 2 * rules.kind(k).radius + APART;
        let mut x = LINE * ONE - (of(false).map(wide).sum::<i32>() - APART) / 2;
        for kind in of(false) {
            let r = rules.kind(kind).radius;
            let at = Pos { x: x + r, y: (top + UNITS) * ONE };
            x += wide(kind);
            let id = unit(&mut w, rules, by, kind, at, Pos { x: at.x, y: at.y + ONE });
            // Nobody goes to work or for a walk.
            if let Some(u) = w.units.get_mut(id) {
                u.orders.push(Order::Hold);
            }
        }
    }
    paint::keep_free(&mut w);
    w
}
