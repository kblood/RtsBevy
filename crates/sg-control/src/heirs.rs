//! Keeps the lists of the chosen and the groups true: the dead leave, and whoever became something else (fused, shattered, climbed out
//! of a wreck or into one) hands its place on to what it became.

use crate::{Live, choose};
use bevy::prelude::*;
use sg_contract::{HZ, KindId, ONE, Pos, UnitId};
use sg_view::{Chosen, Game};

/// How far from where one vanished its heir may appear.
const NEAR: i32 = 5 * ONE / 2;

/// Everybody in a list, as they were in the last frame.
#[derive(Default)]
pub(crate) struct Before(Vec<(UnitId, KindId, Pos)>);

pub(crate) fn settle(game: Res<Game>, live: Res<Live>, mut chosen: ResMut<Chosen>, mut before: Local<Before>) {
    if live.new {
        before.0.clear();
    }
    let units = &game.sim.units;
    let gone: Vec<(UnitId, KindId, Pos)> = before.0.iter().copied().filter(|b| units.get(b.0).is_none()).collect();
    for (id, kind, at) in &gone {
        let heir = heir(&game, *kind, *at);
        let all = &mut *chosen;
        for list in all.groups.iter_mut().chain([&mut all.units]) {
            if let Some(place) = list.iter().position(|x| x == id) {
                match heir.filter(|h| !list.contains(h)) {
                    Some(h) => list[place] = h,
                    None => {
                        list.remove(place);
                    }
                }
            }
        }
    }
    // What another crate put in may be dead already; cargo and strangers in the fog are not chosen any more.
    let stays = |id: &UnitId| units.get(*id).is_some_and(|u| if u.player == game.me { choose::mine(&game, u) } else { game.shows(u) });
    if !chosen.units.iter().all(stays) {
        chosen.units.retain(stays);
    }
    for nr in 0..chosen.groups.len() {
        if !chosen.groups[nr].iter().all(|id| units.get(*id).is_some()) {
            chosen.groups[nr].retain(|id| units.get(*id).is_some());
        }
    }
    let has = |lead: KindId| chosen.units.iter().any(|id| units.get(*id).is_some_and(|u| u.kind == lead));
    if !chosen.lead.is_some_and(has) {
        let lead = choose::kinds(&game, &chosen.units).first().copied();
        if chosen.lead != lead {
            chosen.lead = lead;
        }
    }

    before.0.clear();
    for id in chosen.units.iter().chain(chosen.groups.iter().flatten()) {
        if let Some(u) = units.get(*id).filter(|u| u.player == game.me) {
            before.0.push((*id, u.kind, u.at));
        }
    }
}

/// Who came into the world just now, near there, and is made of the one who vanished?
fn heir(game: &Game, was: KindId, at: Pos) -> Option<UnitId> {
    let (rules, tick) = (&game.rules, game.sim.tick);
    let old = rules.kind(was);
    let young = game.sim.units.iter().filter(|(_, u)| u.player == game.me && u.here() && u.born + HZ / 4 >= tick && u.at.dist(at) < NEAR);
    let kin = young.filter(|(_, u)| {
        let new = rules.kind(u.kind);
        let glass = new.fused_of.contains(&was) || old.fused_of.contains(&u.kind);
        let machine = new.size.is_none() && old.size.is_none() && (old.machine && new.crew || old.crew && new.machine);
        glass || machine
    });
    kin.min_by_key(|(_, u)| u.at.dist2(at)).map(|r| r.0)
}
