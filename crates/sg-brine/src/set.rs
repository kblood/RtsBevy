//! `Ability::Set` of the Brine: the Bulwark pulls everything in, the Angler digs itself in and rises for one enormous bite.

use crate::beasts::{Beasts, all_of, bite, free, prey, way};
use sg_contract::*;

/// In and out again. That a closed shell takes a third of a hit is the business of `fight`.
const SHELL: [u32; 2] = [16, 12];
/// Digging takes longer: not in the middle of a fight.
const DIG: [u32; 2] = [28, 8];
/// From edge to edge: who comes so near wakes the Angler ...
const LURE: i32 = ONE * 7 / 4;
/// ... and the jaws close after so long, at most this far away. That is the moment to run.
const JAWS: u32 = 5;
const JAWS_REACH: i32 = LURE + ONE * 3 / 4;
const FIRST_BITE: i32 = 3;
/// Only who has lain still so long bites so hard; otherwise digging and biting by turns would beat every other way to fight.
const PATIENCE: u32 = secs(4);
/// Afterwards it chews.
const CHEW: u32 = 16;
/// It digs itself in again after so long without a fight.
const QUIET: u32 = secs(4);

pub fn step(w: &mut World, rules: &Rules, b: &Beasts, out: &mut Vec<Event>) {
    for (kind, times) in [(b.bulwark, SHELL), (b.angler, DIG)] {
        for id in all_of(w, kind) {
            one(w, id, times, out);
        }
    }
    for id in all_of(w, b.angler) {
        ambush(w, rules, id, out);
    }
}

fn one(w: &mut World, id: UnitId, [down, up]: [u32; 2], out: &mut Vec<Event>) {
    let now = w.tick;
    let Some(u) = w.units.get_mut(id) else { return };
    if let Some(on) = u.brine.setting {
        if u.busy_until <= now {
            u.set = on;
            u.brine.setting = None;
            u.brine.set_since = now;
            if matches!(u.order(), Some(Order::Cast(Ability::Set, _))) {
                u.done();
            }
            out.push(Event::Set { unit: id, on });
        }
        return;
    }
    if !free(u, now) {
        return;
    }
    let on = match u.order() {
        Some(Order::Cast(Ability::Set, _)) => {
            u.brine.lurks = !u.set;
            !u.set
        }
        // For its own orders `fight` asks for `Set` when one must get up; into a transport it is us who say so.
        Some(Order::Board(_)) if u.set => {
            u.brine.lurks = false;
            false
        }
        Some(_) => {
            // Sent somewhere: it doesn't dig itself in again there.
            u.brine.lurks &= u.set;
            return;
        }
        None => return,
    };
    u.go = Go::Stay;
    u.brine.setting = Some(on);
    u.busy_until = now + if on { down } else { up };
    u.play_again(Clip::Special, now);
}

fn ambush(w: &mut World, rules: &Rules, id: UnitId, out: &mut Vec<Event>) {
    let now = w.tick;
    let Some(u) = w.units.get(id) else { return };
    if let Some((whom, when)) = u.brine.bite {
        if now >= when {
            snap(w, rules, id, whom, out);
        }
        return;
    }
    if !free(u, now) || u.brine.setting.is_some() {
        return;
    }
    if !u.set {
        let quiet = u.fight.last_blow.max(u.fight.last_hurt) + QUIET < now && u.orders.is_empty() && u.fight.target.is_none();
        if u.brine.lurks && quiet {
            if let Some(u) = w.units.get_mut(id) {
                u.orders.push(Order::Cast(Ability::Set, Target::None));
            }
        }
        return;
    }
    if !(now + id.0).is_multiple_of(3) {
        return;
    }
    // The fattest one in reach, not the first.
    let near = prey(w, rules, u.player, u.at, u.radius + LURE);
    let Some((whom, at)) =
        near.iter().filter_map(|p| w.units.get(*p).map(|v| (v.hp + v.shield, *p, v.at))).max_by_key(|p| p.0).map(|p| (p.1, p.2))
    else {
        return;
    };
    let Some(u) = w.units.get_mut(id) else { return };
    u.set = false;
    u.face = way(u.at, at);
    u.aim = u.face;
    u.brine.bite = Some((whom, now + JAWS));
    u.busy_until = now + JAWS + CHEW;
    u.play_again(Clip::SetAttack, now);
    out.push(Event::Set { unit: id, on: false });
}
fn snap(w: &mut World, rules: &Rules, id: UnitId, whom: UnitId, out: &mut Vec<Event>) {
    if let Some(u) = w.units.get_mut(id) {
        u.brine.bite = None;
    }
    let (Some(u), Some(v)) = (w.units.get(id), w.units.get(whom)) else { return };
    // The one for those who lie in the ground.
    let weapons = &rules.kind(u.kind).weapons;
    let Some(weapon) = weapons.iter().find(|x| x.when == When::OnlySet).or(weapons.first()) else { return };
    let patient = w.tick >= u.brine.set_since + PATIENCE;
    let (from, to) = (u.at, v.at);
    out.push(Event::Shot { unit: id, kind: u.kind, player: u.player, shot: ShotKind::Blow, from, to, high: false, id: None });
    if v.here() && w.gap(rules, u, v) <= JAWS_REACH {
        let damage = if patient { FIRST_BITE } else { 1 } * bite(w, rules, u, weapon, v);
        out.push(Event::Hit { shot: ShotKind::Blow, at: to, high: false, splash: 0, on: Some(whom), damage, shield: v.shield > 0 });
        let by = u.player;
        w.asks.hurt.push(Hurt { who: whom, by, by_unit: Some(id), damage, pure: false });
    }
}
