//! When a scripted person uses which ability: simple, but at the right moment. Also for duels, where nobody else would.

use crate::tally::price;
use sg_contract::*;

/// Everybody thinks once in so many ticks, each in his own.
const BEAT: u32 = 10;
/// How far one looks round for trouble.
const LOOK: i32 = 13 * ONE;

pub fn say(w: &World, by: PlayerId, units: Vec<UnitId>, what: What) -> Command {
    Command { tick: w.tick + 1, by, units, what }
}
pub fn order(w: &World, by: PlayerId, units: Vec<UnitId>, order: Order) -> Command {
    say(w, by, units, What::Order { order, queue: false })
}

struct Seen<'w> {
    id: UnitId,
    u: &'w Unit,
    gap: i32,
    flies: bool,
    house: bool,
    price: i32,
}

pub fn tricks(w: &World, rules: &Rules, by: PlayerId, out: &mut Vec<Command>) {
    let mut fighting = 0;
    let mut altar = None;
    for (id, u) in w.units.iter() {
        if u.player != by || !u.here() || !u.finished() || u.image_until.is_some() {
            continue;
        }
        let k = rules.kind(u.kind);
        fighting += u32::from(u.fight.last_blow + secs(2) > w.tick && !k.worker && w.tick > secs(2));
        if k.abilities.contains(&Ability::CallTide) && ready(w, rules, u, Ability::CallTide) {
            altar = Some(id);
        }
        let casts = k.size.is_none() && k.abilities.iter().any(|a| *a != Ability::MirrorStep);
        if !casts || !(w.tick + id.0).is_multiple_of(BEAT) || u.busy_until > w.tick || matches!(u.order(), Some(Order::Cast(..))) {
            continue;
        }
        let (mut foes, mut friends) = (Vec::new(), Vec::new());
        for other in w.around(u.at, LOOK) {
            let Some(x) = w.units.get(other).filter(|x| other != id && x.here()) else { continue };
            let k = rules.kind(x.kind);
            let (salt, glow) = price(rules, x.kind);
            let seen = Seen { id: other, u: x, gap: w.gap(rules, u, x), flies: k.flies, house: k.size.is_some(), price: salt + glow };
            if w.enemies(by, x.player) {
                if w.sees(by, x) {
                    foes.push(seen);
                }
            } else {
                friends.push(seen);
            }
        }
        for a in &k.abilities {
            if ready(w, rules, u, *a)
                && let Some(target) = moment(w, rules, u, *a, &foes, &friends)
            {
                out.push(order(w, by, vec![id], Order::Cast(*a, target)));
                break;
            }
        }
    }
    // High water when it counts, not a moment before it would come by itself.
    if let Some(altar) = altar.filter(|_| fighting >= 5 && !w.tide.high && w.tide.turns > w.tick + secs(15)) {
        out.push(order(w, by, vec![altar], Order::Cast(Ability::CallTide, Target::None)));
    }
    let me = w.player(by);
    if me.people == People::Vit && me.focus_next.is_none() && w.tick.is_multiple_of(secs(2)) {
        let want = if fighting >= 3 { Focus::Edge } else { Focus::Kiln };
        // Back to the oven only when it has been quiet for a while.
        let quiet = w.units.iter().all(|(_, u)| u.player != by || u.fight.last_blow + secs(8) < w.tick);
        if want != me.focus && (want == Focus::Edge || quiet) {
            out.push(say(w, by, Vec::new(), What::Focus(want)));
        }
    }
}

fn ready(w: &World, rules: &Rules, u: &Unit, a: Ability) -> bool {
    let rested = u.rig.rest_until <= w.tick && u.brine.rests(a, w.tick) == 0 && u.vit.step_ready <= w.tick;
    rested && rules.ability(a).is_none_or(|r| u.energy >= r.energy * 10)
}

/// Is this the moment, and for whom?
fn moment(w: &World, rules: &Rules, u: &Unit, a: Ability, foes: &[Seen], friends: &[Seen]) -> Option<Target> {
    let k = rules.kind(u.kind);
    let reach = rules.ability(a).map_or(0, |r| r.reach);
    let army = || foes.iter().filter(|f| !f.house);
    let near = |far: i32| army().filter(|f| f.gap <= far).count();
    let dearest = |least: i32, most: i32| {
        let all = army().filter(|f| f.gap >= least && f.gap <= most && !f.flies);
        all.filter(|f| rules.kind(f.u.kind).body != Body::Huge).max_by_key(|f| (f.price, std::cmp::Reverse(f.id)))
    };
    let turn = |want: bool| (want != u.set).then_some(Target::None);
    match a {
        Ability::Set => {
            let gun = k
                .weapons
                .iter()
                .filter(|g| g.when == When::OnlySet)
                .map(|g| (g.least, rules.reach_of(u, w.player(u.player), g)))
                .max_by_key(|g| g.1);
            if k.weapons.iter().all(|g| g.when == When::OnlySet) {
                // A gun that must stand: as soon as something is in reach that isn't already too near.
                let (least, most) = gun?;
                return if u.set {
                    None
                } else {
                    foes.iter().any(|f| !f.flies && f.gap > least + ONE && f.gap < most).then_some(Target::None)
                };
            }
            if k.hides {
                // In ambush only when all is quiet and nobody has sent it anywhere.
                return if u.set || !u.orders.is_empty() || near(LOOK) > 0 { None } else { Some(Target::None) };
            }
            let quiet = near(5 * ONE) == 0;
            let crowd = friends.iter().filter(|f| !f.house && f.gap < 2 * ONE).count();
            // A shell for whoever is in the thick of it; a dome when there is somebody to shield.
            let want =
                if k.people == People::Vit { crowd >= 2 && near(6 * ONE) >= 2 } else { near(ONE) >= 2 && 3 * u.hp < 2 * rules.most_hp(u) };
            if u.set { if quiet { turn(false) } else { None } } else { turn(want) }
        }
        Ability::Hook => dearest(2 * ONE, reach - ONE / 2).map(|f| Target::Unit(f.id)),
        Ability::Grab => dearest(0, reach + ONE).filter(|f| f.price >= 75).map(|f| Target::Unit(f.id)),
        Ability::Swallow => dearest(0, reach + ONE).filter(|f| f.price >= 100).map(|f| Target::Unit(f.id)),
        Ability::Overtime => {
            (near(6 * ONE) >= 2 && friends.iter().filter(|f| !f.house && f.gap < 3 * ONE).count() >= 3).then_some(Target::None)
        }
        Ability::Ink => (near(reach) >= 3)
            .then(|| army().filter(|f| f.gap <= reach).max_by_key(|f| (f.gap, f.id)))
            .flatten()
            .map(|f| Target::Place(f.u.at)),
        Ability::Puff => (army().filter(|f| f.gap < ONE).count() >= 2).then_some(Target::None),
        Ability::Blink => {
            let prey = army()
                .filter(|f| !f.flies && f.gap > 2 * ONE && f.gap < reach)
                .max_by_key(|f| (rules.kind(f.u.kind).body == Body::Soft, f.price, f.id))?;
            Some(Target::Place(prey.u.at.toward(u.at, prey.u.radius + u.radius)))
        }
        Ability::Images if near(8 * ONE) > 0 => friends
            .iter()
            .filter(|f| !f.house && f.gap < reach && f.u.image_until.is_none())
            .max_by_key(|f| (f.price, f.id))
            .map(|f| Target::Unit(f.id)),
        Ability::Sweep => army().filter(|f| f.gap < reach - ONE).max_by_key(|f| (f.price, f.id)).map(|f| Target::Place(f.u.at)),
        _ => None,
    }
}
