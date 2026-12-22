//! Healing on wet ground, energy, and growth: whoever lives long and fights moults.

use sg_contract::*;

/// Percent of the full health a second on wet ground, at low and at high tide.
const HEAL: [i32; 2] = [1, 2];
/// A building closes its wounds only when nobody has hit it for so long.
const BUILDING_RESTS: u32 = secs(6);
/// Tenths of energy a second.
const ENERGY: i32 = 7;

/// `BrinePart::grown` for Grown and for Elder.
pub const AGES: [u32; 2] = [secs(180), secs(450)];
/// An Elder must have earned this much in fights: about two kills, or its own health lost once over.
pub const DEEDS: u32 = secs(60);
/// A kill counts like half a minute of life.
pub const KILL: u32 = secs(30);
/// Losing its whole health once (and living) counts like a minute.
const SCARS: u32 = secs(60);
const MOULT: u32 = secs(2);
/// It moults when so long nobody was hit ...
const CALM: u32 = secs(3);

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let now = w.tick;
    // One twentieth of all each tick; moults end on time.
    let turn: Vec<UnitId> = w
        .units
        .iter()
        .filter(|(id, u)| u.here() && ((now + id.0).is_multiple_of(HZ) || u.brine.moult.is_some_and(|t| t <= now)))
        .filter(|(_, u)| rules.kind(u.kind).people == People::Brine && u.finished() && u.image_until.is_none())
        .map(|r| r.0)
        .collect();
    for id in turn {
        let Some(u) = w.units.get(id) else { continue };
        if u.brine.moult.is_some_and(|t| t <= now) {
            new_skin(w, rules, id, out);
        }
        if (now + id.0).is_multiple_of(HZ) {
            second(w, rules, id);
        }
    }
}

fn second(w: &mut World, rules: &Rules, id: UnitId) {
    let now = w.tick;
    let Some(u) = w.units.get(id) else { return };
    let k = rules.kind(u.kind);
    let (wet, most, building) = (w.is_wet(u.at), rules.most_hp(u), k.size.is_some());
    // Those in the air are over the water, not in it.
    if wet && !k.flies && u.hp < most && (!building || now >= u.fight.last_hurt + BUILDING_RESTS) {
        let percent = i64::from(HEAL[usize::from(w.tide.high)]);
        // Fractions come in time: 40 health get 2 points in 5 s.
        let so_far = |second: u32| (i64::from(second) * i64::from(most) * percent / 100) as i32;
        let nth = (now + id.0) / HZ;
        let much = so_far(nth) - so_far(nth.saturating_sub(1));
        if much > 0 {
            w.asks.heal.push((id, much));
        }
    }
    let Some(u) = w.units.get_mut(id) else { return };
    if k.energy > 0 && u.finished() {
        u.energy = (u.energy + ENERGY).min(k.energy * 10);
    }
    if building || k.worker {
        return;
    }
    let b = &mut u.brine;
    let kills = u.fight.kills.saturating_sub(b.kills_seen);
    let lost = if b.hp_seen > 0 { (b.hp_seen - u.hp).max(0) as u32 } else { 0 };
    let deeds = kills * KILL + SCARS * lost / most.max(1) as u32;
    b.deeds += deeds;
    b.grown += deeds + HZ * if wet { 2 } else { 1 };
    // Born grown: by an upgrade or at the start of a map.
    if u.age > 0 {
        b.grown = b.grown.max(AGES[usize::from(u.age.min(2)) - 1]);
    }
    (b.kills_seen, b.hp_seen) = (u.fight.kills, u.hp);
    if ready(u, most, now) {
        u.brine.moult = Some(now + MOULT);
        u.busy_until = now + MOULT;
        u.play_again(Clip::Special, now);
    }
}
/// Old enough, and is this a moment for it? In peace; or, with its back to the wall, as a last resort in the middle of a fight.
fn ready(u: &Unit, most: i32, now: u32) -> bool {
    let age = usize::from(u.age);
    let b = &u.brine;
    if age >= AGES.len() || b.grown < AGES[age] || (age == 1 && b.deeds < DEEDS) {
        return false;
    }
    let free = b.moult.is_none() && b.setting.is_none() && b.bite.is_none() && b.leaping.is_none() && b.grab.is_none();
    // Who runs away or is called home isn't stopped on the way; who lies in ambush isn't given away.
    if !free || u.busy_until > now || u.set || matches!(u.order(), Some(Order::Move(_) | Order::Board(_) | Order::Cast(..))) {
        return false;
    }
    let last = u.fight.last_hurt.max(u.fight.last_blow);
    let calm = last == 0 || now >= last + CALM;
    calm || u.hp * 3 < most
}
fn new_skin(w: &mut World, rules: &Rules, id: UnitId, out: &mut Vec<Event>) {
    let Some(u) = w.units.get_mut(id) else { return };
    u.brine.moult = None;
    u.age = (u.age + 1).min(2);
    out.push(Event::Moulted { unit: id, age: u.age, at: u.at });
    let most = rules.most_hp(u);
    u.brine.hp_seen = 0;
    w.asks.heal.push((id, most));
}
