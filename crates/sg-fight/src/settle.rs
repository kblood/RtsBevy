//! What hits, afflictions, mending and time do to health and shields; and how those who are hit answer.

use crate::aim;
use sg_contract::*;

/// Afflictions work and shields grow in steps of so many ticks, spread by id.
const STEP: u32 = 10;
/// Health per step.
const BURN: i32 = 2;
const POISON: i32 = 2;
const OVERTIME: i32 = 1;
/// Ticks for one point: 5 a second.
const MEND: u32 = 4;
/// Without a hit for so long, shields come back: whole in 10 s.
const CALM: u32 = secs(5);
const SHIELD_STEPS: i32 = 20;
/// One alarm for each place and time.
const ALARM_REST: u32 = secs(10);
const ALARM_FAR: i32 = 12 * ONE;
/// Idle friends so near come to help; asked for once in so many ticks.
const SHOUT: i32 = 5 * ONE;
const SHOUT_REST: u32 = secs(2);
/// Workers run so far, and not again before.
const FLEE: i32 = 3 * ONE;
const FLEE_REST: u32 = secs(8);
/// The shovel of a Dozer pushes small folk so far with each blow, at so many parts a tick.
const PUSH: i32 = ONE / 2;
const PUSH_PACE: i32 = speed(500);

pub struct Strike {
    pub who: UnitId,
    pub by: PlayerId,
    pub by_unit: UnitId,
    pub shot: ShotKind,
    pub damage: i32,
    pub bonus: Option<(Body, i32)>,
    /// From where it came.
    pub from: Pos,
    /// For the picture: how large the burst is of which this is the middle.
    pub splash: i32,
    pub afflicts: Option<(Affliction, u32)>,
    /// Only stood near.
    pub near: bool,
}
struct Wound {
    who: UnitId,
    by: PlayerId,
    by_unit: Option<UnitId>,
    damage: i32,
}

pub fn settle(w: &mut World, rules: &Rules, hits: Vec<Strike>, out: &mut Vec<Event>) {
    for s in hits {
        strike(w, rules, s, out);
    }
    for h in std::mem::take(&mut w.asks.hurt) {
        let Some(u) = w.units.get(h.who) else { continue };
        let armour = if h.pure { 0 } else { rules.armour_of(u, w.player(u.player)) };
        if h.damage > 0 && usize::from(h.by.0) < w.players.len() {
            wound(w, rules, Wound { who: h.who, by: h.by, by_unit: h.by_unit, damage: (h.damage - armour).max(1) }, out);
        }
    }
    time(w, rules, out);
    for (id, much) in std::mem::take(&mut w.asks.heal) {
        if let Some(u) = w.units.get_mut(id) {
            heal(rules, u, much);
        }
    }
    for (id, a) in std::mem::take(&mut w.asks.ail) {
        if let Some(u) = w.units.get_mut(id) {
            ail(rules, u, a);
        }
    }
}

fn heal(rules: &Rules, u: &mut Unit, much: i32) {
    let most = rules.most_hp(u);
    if u.gone.is_none() && u.hp < most {
        u.hp = (u.hp + much.max(0)).min(most);
    }
}
fn ail(rules: &Rules, u: &mut Unit, a: Ailment) {
    use Affliction::*;
    // Walls don't stumble, sleep or fall ill.
    if u.gone.is_some() || (rules.kind(u.kind).size.is_some() && matches!(a.what, Slowed | Held | Stunned | Poisoned)) {
        return;
    }
    match u.ails.iter_mut().find(|x| x.what == a.what) {
        Some(x) if x.until < a.until => *x = a,
        Some(_) => {}
        None => u.ails.push(a),
    }
}

/// What the special skins of some let through; `None`: nothing at all.
fn guard(rules: &Rules, u: &Unit, s: &Strike, tick: u32) -> Option<i32> {
    let blow = s.shot == ShotKind::Blow;
    if !blow && u.has(Affliction::Domed, tick) {
        return None;
    }
    // In thirds.
    let key = rules.kind(u.kind).key;
    if key == "bulwark" && u.set {
        return Some(1);
    }
    if key == "dozer" && !blow && !s.near && !crate::land::arcs(s.shot) && in_front(u, s.from) {
        return Some(2);
    }
    Some(3)
}
/// Within 45 degrees to each side of where it looks.
fn in_front(u: &Unit, from: Pos) -> bool {
    let (fx, fy) = (i64::from(u.face.x), i64::from(u.face.y));
    let (dx, dy) = (i64::from(from.x - u.at.x), i64::from(from.y - u.at.y));
    let dot = fx * dx + fy * dy;
    dot > 0 && 2 * dot * dot >= (fx * fx + fy * fy) * (dx * dx + dy * dy)
}

fn strike(w: &mut World, rules: &Rules, s: Strike, out: &mut Vec<Event>) {
    let tick = w.tick;
    let Some(u) = w.units.get(s.who).filter(|u| u.here()) else { return };
    let k = rules.kind(u.kind);
    let (at, high) = (u.at, k.flies);
    let mut damage = s.damage + s.bonus.filter(|b| b.0 == k.body).map_or(0, |b| b.1);
    let thirds = guard(rules, u, &s, tick);
    if s.damage > 0
        && let Some(thirds) = thirds
    {
        damage = (damage - rules.armour_of(u, w.player(u.player))).max(1);
        damage = ((damage * thirds + 2) / 3).max(1);
    } else {
        damage = 0;
    }
    let mut shield = thirds.is_none();
    if damage > 0 {
        shield = wound(w, rules, Wound { who: s.who, by: s.by, by_unit: Some(s.by_unit), damage }, out);
        if let (Some((what, ticks)), Some(u)) = (s.afflicts, w.units.get_mut(s.who)) {
            ail(rules, u, Ailment { what, until: tick + ticks, by: s.by });
        }
        if s.shot == ShotKind::Blow && w.units.get(s.by_unit).is_some_and(|d| rules.kind(d.kind).key == "dozer") {
            push(w, rules, s.who, s.from);
        }
    }
    out.push(Event::Hit { shot: s.shot, at, high, splash: s.splash, on: Some(s.who), damage, shield });
}

/// Away from there, if there is room on the same ground. Not the heavy, nor those who have dug in or hang on a hook.
fn push(w: &mut World, rules: &Rules, id: UnitId, from: Pos) {
    let Some(u) = w.units.get(id).filter(|u| u.here() && !u.set && u.rig.drag.is_none()) else { return };
    let k = rules.kind(u.kind);
    let far = from.dist(u.at);
    if k.body != Body::Soft || k.size.is_some() || k.flies || far == 0 {
        return;
    }
    let to = Pos { x: u.at.x + (u.at.x - from.x) * PUSH / far, y: u.at.y + (u.at.y - from.y) * PUSH / far };
    let open = w
        .map
        .at(to.x.div_euclid(ONE), to.y.div_euclid(ONE))
        .is_some_and(|t| w.map.open_to(t, k.moves) && (t == u.at.tile() || w.map.joined_for(u.at.tile(), t, k.moves)));
    if open && let Some(u) = w.units.get_mut(id) {
        u.go = Go::Flung(to, PUSH_PACE);
    }
}

/// Shield first, then health. True when the shield has taken all.
fn wound(w: &mut World, rules: &Rules, x: Wound, out: &mut Vec<Event>) -> bool {
    let tick = w.tick;
    let Some(u) = w.units.get(x.who).filter(|u| u.gone.is_none()) else { return false };
    let hostile = w.enemies(x.by, u.player);
    if hostile && (u.fight.last_hurt == 0 || tick - u.fight.last_hurt > ALARM_REST) {
        alarm(w, rules, x.who, out);
    }
    let Some(u) = w.units.get_mut(x.who) else { return false };
    let quiet = u.fight.last_hurt == 0 || tick - u.fight.last_hurt > SHOUT_REST;
    let damage = if u.image_until.is_some() { 2 * x.damage } else { x.damage };
    let held = damage.min(u.shield);
    u.shield -= held;
    u.hp -= damage - held;
    u.fight.last_hurt = tick;
    u.fight.last_hurt_by = Some(x.by);
    if u.hp > 0 {
        if hostile && let Some(by) = x.by_unit {
            answer(w, rules, x.who, by, quiet);
        }
        return held == damage;
    }
    u.hp = 0;
    if u.image_until.is_some() {
        // Bursts like a bubble: no wreck, no shards, no glory.
        u.gone = Some(Gone::Used);
        return false;
    }
    u.gone = Some(Gone::Killed(x.by));
    out.push(Event::Fell { unit: x.who, kind: u.kind, player: u.player, by: x.by, at: u.at, face: u.face, age: u.age });
    if hostile && let Some(killer) = x.by_unit.and_then(|k| w.units.get_mut(k)) {
        killer.fight.kills += 1;
    }
    false
}

/// Only when nobody of its player has been hit near it for a while.
fn alarm(w: &World, rules: &Rules, id: UnitId, out: &mut Vec<Event>) {
    let Some(u) = w.units.get(id) else { return };
    let near = w.around(u.at, ALARM_FAR);
    let mut own = near.iter().filter_map(|o| w.units.get(*o)).filter(|o| o.player == u.player);
    if own.clone().any(|o| o.fight.last_hurt != 0 && w.tick - o.fight.last_hurt <= ALARM_REST) {
        return;
    }
    let k = rules.kind(u.kind);
    let base = k.size.is_some() || k.worker || own.any(|o| rules.kind(o.kind).main);
    out.push(Event::Alarm { player: u.player, at: u.at, base });
}

/// Idle ones turn on who has hit them or a friend beside them; those who can't fight run a little.
fn answer(w: &mut World, rules: &Rules, id: UnitId, by: UnitId, quiet: bool) {
    let tick = w.tick;
    let (Some(u), Some(foe)) = (w.units.get(id), w.units.get(by)) else { return };
    let from = match foe.inside.and_then(|c| w.units.get(c)) {
        Some(carrier) => carrier.at,
        None => foe.at,
    };
    let k = rules.kind(u.kind);
    let (player, place) = (u.player, u.at);
    if u.fight.target.is_some() && !quiet {
        return;
    }
    if (k.worker || (k.weapons.is_empty() && !k.open_hatches)) && k.size.is_none() {
        flee(w, rules, id, from);
        return;
    }
    if !quiet && u.orders.is_empty() && u.fight.hint.is_none() && u.fight.target.is_none() && !w.sees(player, foe) {
        if let Some(u) = w.units.get_mut(id) {
            u.fight.hint = Some((from, tick + secs(4)));
        }
        return;
    }
    if !quiet {
        return;
    }
    let seen = foe.here() && w.sees(player, foe);
    let high = aim::high(rules, foe);
    let mut helpers = w.around(place, SHOUT);
    helpers.retain(|h| {
        w.units.get(*h).is_some_and(|h| {
            h.player == player
                && h.orders.is_empty()
                && h.fight.target.is_none()
                && !rules.kind(h.kind).worker
                && aim::armed(w, rules, h, high)
        })
    });
    for h in helpers {
        if let Some(u) = w.units.get_mut(h) {
            if seen {
                u.fight.target = Some(by);
            } else if h == id {
                u.fight.hint = Some((from, tick + secs(4)));
            }
        }
    }
}

/// Away from there for a moment, then on with the work. Only from work that can wait, and not from what a person has just ordered.
fn flee(w: &mut World, rules: &Rules, id: UnitId, from: Pos) {
    let tick = w.tick;
    let Some(u) = w.units.get(id) else { return };
    let k = rules.kind(u.kind);
    let may = matches!(u.order(), None | Some(Order::Harvest(_) | Order::Return | Order::Scrap(_)));
    if !may || u.inside.is_some() || u.set || k.speed == 0 || (u.fight.fled != 0 && tick - u.fight.fled < FLEE_REST) {
        return;
    }
    const WAYS: [(i32, i32); 8] = [(10, 0), (7, 7), (0, 10), (-7, 7), (-10, 0), (-7, -7), (0, -10), (7, -7)];
    let open = |p: Pos| w.map.at(p.x.div_euclid(ONE), p.y.div_euclid(ONE)).is_some_and(|t| w.map.open_to(t, k.moves));
    let to = WAYS
        .iter()
        .filter_map(|(x, y)| {
            let part = |n: i32| Pos { x: u.at.x + x * FLEE / 10 * n / 3, y: u.at.y + y * FLEE / 10 * n / 3 };
            (1..=3).all(|n| open(part(n))).then(|| part(3))
        })
        .max_by_key(|p| p.dist2(from));
    let back = u.at;
    let Some(to) = to.filter(|p| p.dist2(from) > back.dist2(from)) else { return };
    let Some(u) = w.units.get_mut(id) else { return };
    u.fight.fled = tick;
    if u.orders.is_empty() {
        u.orders.push(Order::Move(back));
    }
    u.orders.insert(0, Order::Move(to));
}

/// Fire, poison, mending; shields.
fn time(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let tick = w.tick;
    let ward: Vec<bool> = w.players.iter().map(|p| p.people == People::Vit && p.focus == Focus::Ward).collect();
    let mut wounds = Vec::new();
    for (id, u) in w.units.iter_mut() {
        if u.gone.is_some() {
            continue;
        }
        let beat = (tick + id.0).is_multiple_of(STEP);
        if !u.ails.is_empty() {
            if (tick + id.0).is_multiple_of(MEND) && u.has(Affliction::Mending, tick) {
                heal(rules, u, 1);
            }
            for a in u.ails.iter().filter(|a| beat && a.until > tick) {
                match a.what {
                    Affliction::Burning => wounds.push(Wound { who: id, by: a.by, by_unit: None, damage: BURN }),
                    Affliction::Poisoned => wounds.push(Wound { who: id, by: a.by, by_unit: None, damage: POISON }),
                    _ => {}
                }
            }
            // Haste wears them down, but a friend's flag has never killed anybody.
            if beat && u.has(Affliction::Overtime, tick) {
                u.hp = (u.hp - OVERTIME).max(1.min(u.hp));
            }
        }
        let most = rules.kind(u.kind).shield;
        if beat && u.shield < most && u.finished() {
            let warded = ward.get(usize::from(u.player.0)).copied().unwrap_or(false);
            if warded || u.fight.last_hurt == 0 || tick - u.fight.last_hurt >= CALM {
                let more = (most / SHIELD_STEPS).max(1) * if warded { 3 } else { 1 };
                u.shield = (u.shield + more).min(most);
            }
        }
    }
    for x in wounds {
        wound(w, rules, x, out);
    }
}
