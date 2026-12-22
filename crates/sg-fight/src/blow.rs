//! From windup to strike.

use crate::{
    aim, drive,
    land::{self, arcs},
    settle::Strike,
    think,
};
use sg_contract::*;

/// Who has moved so much farther away while the arm was swung gets off.
const SLACK_BLADE: i32 = 3 * ONE / 4;
const SLACK_SHOT: i32 = 2 * ONE;

fn hurried(u: &Unit, tick: u32, ticks: u32) -> u32 {
    if u.has(Affliction::Overtime, tick) { ticks.div_ceil(2) } else { ticks }
}

/// Starts a blow when a weapon is ready and somebody is in reach.
pub fn begin(w: &mut World, rules: &Rules, id: UnitId) {
    let tick = w.tick;
    let Some(u) = w.units.get(id) else { return };
    if u.fight.blow.is_some() || !aim::able(w, u) {
        return;
    }
    let Some(from) = aim::stand(w, rules, u) else { return };
    let mut arms = aim::arms(w, rules, u, false);
    arms.retain(|a| a.own && u.fight.ready.get(a.nr).is_none_or(|t| *t <= tick));
    if arms.is_empty() {
        return;
    }
    let mut found: Option<(usize, UnitId, Option<Pos>)> = None;
    if let (Some(Order::AttackGround(p)), None) = (u.order(), u.inside) {
        let far = (u.at.dist(*p) - u.radius).max(0);
        found = arms.iter().filter(|a| a.fits(false) && a.spans(far)).max_by_key(|a| a.weapon.damage).map(|a| (a.nr, UnitId(0), Some(*p)));
    } else if let Some((t, b)) = u.fight.target.and_then(|t| w.units.get(t).map(|b| (t, b))) {
        let (high, far) = (aim::high(rules, b), gap(rules, from, b));
        let body = rules.kind(b.kind).body;
        let armour = rules.armour_of(b, w.player(b.player));
        let worth = |x: &Weapon| (x.damage + x.bonus.filter(|y| y.0 == body).map_or(0, |y| y.1) - armour).max(1);
        found = arms.iter().filter(|a| a.fits(high) && a.spans(far)).max_by_key(|a| worth(a.weapon)).map(|a| (a.nr, t, None));
        // The other barrels look for somebody of their own.
        if found.is_none() && rules.kind(u.kind).weapons.len() > 1 && (tick + id.0).is_multiple_of(think::LOOK) {
            let range = arms.iter().map(|a| a.reach).max().unwrap_or(0);
            let wish = aim::Wish { range, reached: true, leash: None, not: Some(t) };
            found = aim::find(w, rules, id, u, &arms, wish).and_then(|t| {
                let b = w.units.get(t)?;
                let (high, far) = (aim::high(rules, b), gap(rules, from, b));
                arms.iter().find(|a| a.fits(high) && a.spans(far)).map(|a| (a.nr, t, None))
            });
        }
    }
    let Some((nr, target, place)) = found else { return };
    let Some(weapon) = rules.kind(u.kind).weapons.get(nr) else { return };
    let clip = if u.set && rules.kind(u.kind).abilities.contains(&Ability::Set) { Clip::SetAttack } else { weapon.clip };
    let Some(u) = w.units.get_mut(id) else { return };
    let (windup, pause) = (hurried(u, tick, weapon.windup), hurried(u, tick, weapon.pause).max(1));
    if u.fight.ready.len() <= nr {
        u.fight.ready.resize(nr + 1, 0);
    }
    u.fight.ready[nr] = tick + pause;
    u.fight.blow = Some((nr as u8, tick + windup, target));
    u.fight.blow_at = place;
    u.go = Go::Stay;
    u.play_again(clip, tick);
}

/// Strikes when it is time. Whoever has gone meanwhile leaves the arm free for the next one.
pub fn go_on(w: &mut World, rules: &Rules, id: UnitId, hits: &mut Vec<Strike>, out: &mut Vec<Event>) {
    let tick = w.tick;
    let Some(u) = w.units.get(id) else { return };
    let Some((nr, at, target)) = u.fight.blow else { return };
    let place = u.fight.blow_at;
    let goal = w.units.get(target).filter(|b| b.here());
    let stand = aim::stand(w, rules, u);
    let (Some(stand), Some(weapon), true) = (stand, rules.kind(u.kind).weapons.get(usize::from(nr)), aim::able(w, u)) else {
        return stop(w, id);
    };
    if goal.is_none() && place.is_none() {
        return stop(w, id);
    }
    if tick < at {
        return;
    }
    let arcs = arcs(weapon.shot);
    let reach = rules.reach_of(u, w.player(u.player), weapon);
    let (mut to, mut high, mut missed) = (place.unwrap_or(stand.at), false, false);
    if let (Some(b), None) = (goal, place) {
        high = aim::high(rules, b);
        // At its near edge, or what bursts at a building would do nothing to those in front of it.
        to = if rules.kind(b.kind).size.is_some() || weapon.speed == 0 { b.at.toward(stand.at, b.radius / 2) } else { b.at };
        missed = gap(rules, stand, b) > reach + if reach < ONE { SLACK_BLADE } else { SLACK_SHOT };
    }
    let (middle, wide) = (stand.at, stand.radius);
    let from = middle.toward(to, wide);
    if weapon.line {
        let (dx, dy) = (i64::from(to.x - stand.at.x), i64::from(to.y - stand.at.y));
        let (far, len) = (i64::from(stand.at.dist(to)).max(1), i64::from(reach + stand.radius));
        to = Pos { x: stand.at.x + (dx * len / far) as i32, y: stand.at.y + (dy * len / far) as i32 };
    }
    // False images only look dangerous.
    let damage = if u.image_until.is_some() { 0 } else { rules.damage_of(u, w.player(u.player), weapon) };
    let shot = Shot {
        shot: weapon.shot,
        player: u.player,
        from_unit: id,
        kind: u.kind,
        from,
        at: from,
        was: from,
        to,
        target: goal.filter(|_| place.is_none() && !arcs).map(|_| target),
        high,
        speed: weapon.speed,
        damage,
        bonus: weapon.bonus.map(|(body, more)| (body, more * damage / weapon.damage.max(1))),
        splash: weapon.splash,
        jumps: weapon.jumps,
        afflicts: weapon.afflicts.filter(|_| damage > 0),
    };
    let flies = weapon.speed > 0 && !weapon.line && !missed;
    let nr_of = flies.then(|| w.shots.add(shot.clone()));
    out.push(Event::Shot { unit: id, kind: shot.kind, player: shot.player, shot: shot.shot, from, to, high, id: nr_of });
    if weapon.line {
        land::line(w, rules, &shot, hits);
    } else if !flies && !missed {
        let mut shot = shot;
        // A censer swung on its chain goes all the way round whoever swings it.
        if weapon.shot == ShotKind::Fire && reach < ONE {
            (shot.to, shot.splash) = (middle, weapon.splash + wide);
        }
        land::land(w, rules, &shot, goal.filter(|_| place.is_none()).map(|_| target), hits, out);
    }
    if let Some(u) = w.units.get_mut(id) {
        (u.fight.blow, u.fight.blow_at, u.fight.last_blow) = (None, None, tick);
        // A blow into the air costs only half the time.
        if missed && let Some(ready) = u.fight.ready.get_mut(usize::from(nr)) {
            *ready = (*ready).min(tick + weapon.pause / 2);
        }
    }
}
fn stop(w: &mut World, id: UnitId) {
    let tick = w.tick;
    if let Some(u) = w.units.get_mut(id) {
        drive::cancel(u, tick);
    }
}
