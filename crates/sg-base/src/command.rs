//! What players ask of their buildings.

use crate::{
    ask,
    make::{begin, cancel, lays},
    refuse,
};
use sg_contract::*;

pub(crate) fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let now = std::mem::take(&mut w.now);
    for c in &now {
        if w.players.get(usize::from(c.by.0)).is_none_or(|p| p.lost) {
            continue;
        }
        match &c.what {
            What::Make { kind, one } => {
                // The first thing that is missing in general, then at each building.
                let is = rules.kinds.get(usize::from(kind.0)).filter(|k| k.size.is_none() && k.made_by.is_some()).and_then(|k| k.made_by);
                match (is, ask::may_make(w, rules, c.by, *kind)) {
                    (Some(at), Ok(())) => make(w, rules, out, c, at, Making::Unit(*kind), *one),
                    (_, Err(why)) => refuse(w, out, c.by, why),
                    _ => refuse(w, out, c.by, Refusal::Target),
                }
            }
            What::Learn(up) => match ask::may_learn(w, rules, c.by, *up) {
                Ok(()) => make(w, rules, out, c, rules.upgrades[usize::from(up.0)].at, Making::Upgrade(*up), true),
                Err(why) => refuse(w, out, c.by, why),
            },
            What::Unmake { place } => {
                w.own(c).into_iter().any(|id| cancel(w, rules, id, usize::from(*place)));
            }
            What::Rally(to) => {
                let to = &on_map(&w.map, *to);
                for id in buildings(w, rules, c) {
                    let itself = *to == Target::None || *to == Target::Unit(id);
                    if let Some(u) = w.units.get_mut(id) {
                        (u.base.rally, u.base.rally_field) = (if itself { None } else { Some(*to) }, None);
                    }
                }
            }
            What::RallyField(field) if w.fields.get(*field).is_some() => {
                for id in buildings(w, rules, c) {
                    if let Some(u) = w.units.get_mut(id) {
                        (u.base.rally, u.base.rally_field) = (None, Some(*field));
                    }
                }
            }
            What::TearDown => {
                for id in buildings(w, rules, c) {
                    tear_down(w, rules, out, id);
                }
            }
            _ => {}
        }
    }
    w.now = now;
}
/// Numbers from far outside would run over in every distance.
fn on_map(map: &Map, to: Target) -> Target {
    let most = |n: u8| (i32::from(n) * ONE - ONE / 2).max(ONE / 2);
    match to {
        Target::Place(p) => Target::Place(Pos { x: p.x.clamp(ONE / 2, most(map.wide)), y: p.y.clamp(ONE / 2, most(map.high)) }),
        to => to,
    }
}
fn buildings(w: &World, rules: &Rules, c: &Command) -> Vec<UnitId> {
    let mut ids = w.own(c);
    ids.retain(|id| w.units.get(*id).is_some_and(|u| rules.kind(u.kind).size.is_some()));
    ids
}

fn make(w: &mut World, rules: &Rules, out: &mut Vec<Event>, c: &Command, at: KindId, what: Making, one: bool) {
    let mut all = w.own(c);
    all.retain(|id| w.units.get(*id).is_some_and(|u| u.kind == at && u.finished() && !u.rig.packed && u.rig.folding.is_none()));
    if one {
        let long =
            |id: &UnitId| w.units.get(*id).map_or(0, |u| if lays(rules, u, &what) { u.brine.eggs.len() } else { u.base.queue.len() });
        all = all.iter().copied().min_by_key(long).into_iter().collect();
    }
    let mut why = Err(Refusal::Needs);
    let mut made = false;
    for id in all {
        let did = begin(w, rules, id, what.clone());
        made |= did.is_ok();
        why = did;
    }
    if let (false, Err(why)) = (made, why) {
        refuse(w, out, c.by, why);
    }
}

/// All of the queue is paid back, and three quarters of a site; a finished building is worth nothing any more. A Siphon crawls out of its site.
fn tear_down(w: &mut World, rules: &Rules, out: &mut Vec<Event>, id: UnitId) {
    while cancel(w, rules, id, 0) {}
    let Some(u) = w.units.get_mut(id) else { return };
    let k = rules.kind(u.kind);
    let (by, at, kind) = (u.player, u.at, u.kind);
    u.gone = Some(Gone::Used);
    if u.base.site.is_some() {
        let p = w.player_mut(by);
        p.salt += k.salt * 3 / 4;
        p.glow += k.glow * 3 / 4;
        if k.people == People::Brine {
            w.ask_unit(NewUnit::of(rules.worker_of(People::Brine), by, at));
        }
    }
    out.push(Event::TornDown { kind, player: by, at });
}
