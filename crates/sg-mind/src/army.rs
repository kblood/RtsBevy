//! The army as a whole: it waits before the base, comes home when somebody attacks, goes out in waves when it is stronger than what it has
//! seen, gathers once more before it strikes, and turns back when it loses.

use crate::{
    eyes::{ATTACK, Eyes, HOME, SCOUT, Seen, at_ease, bound_for, centre, near},
    hand::Hand,
    land::{Ways, dark},
};
use sg_contract::*;

/// So many steps before the base the army waits, and so many before its goal it gathers.
const POST: u16 = 11;
const CAMP: u16 = 17;
/// Longest wait at the camp for those who are slow.
const PATIENCE: u32 = secs(14);
/// Enemies so near to a building are an attack on it, in tiles.
const ALARM: i32 = 12;

/// How a player of this skill goes to war.
/// No wave of a calm one before this.
const CALM_UNTIL: u32 = secs(330);

struct Temper {
    /// Worth of the first wave, and how much more each next one.
    first: i32,
    more: i32,
    /// Percent of the army it has seen that its own must have.
    than_seen: i32,
    /// Share of the army that goes, in percent.
    share: i32,
    /// Turns back when it has less than so many percent of those against it.
    nerve: i32,
    /// Between two waves.
    rest: u32,
}
fn temper(s: Skill) -> Temper {
    match s {
        Skill::Calm => Temper { first: 450, more: 200, than_seen: 0, share: 45, nerve: 60, rest: secs(180) },
        Skill::Even => Temper { first: 750, more: 350, than_seen: 110, share: 90, nerve: 55, rest: secs(75) },
        Skill::Sharp => Temper { first: 650, more: 450, than_seen: 125, share: 100, nerve: 75, rest: secs(40) },
    }
}

pub fn step(e: &Eyes, mind: &mut Mind, hand: &mut Hand) {
    find_post(e, mind);
    for (id, u) in e.fighters() {
        if u.mind.group == 0 {
            hand.group(id, HOME);
        }
    }
    let threat = threat(e);
    if let Some((at, danger)) = threat {
        defend(e, mind, hand, at, danger);
    }
    if let Some(goal) = mind.attacking {
        lead(e, mind, hand, goal);
    } else if threat.is_none() {
        wait(e, mind, hand);
        if ready(e, mind) {
            set_out(e, mind, hand);
        }
    }
}

/// Before the base that lies nearest to the enemy, on the way he will come.
fn find_post(e: &Eyes, mind: &mut Mind) {
    let mark = 1 + e.mains.len() as u32 * 1000 + e.now / secs(120);
    if mind.post.is_some() && mind.post_for == mark {
        return;
    }
    mind.post_for = mark;
    let foe = e.foe_home();
    let ways = Ways::from(&e.w.map, foe, u16::MAX - 1);
    let bases = e.mains.iter().map(|m| m.1.at);
    let front = bases.min_by_key(|b| b.dist2(foe)).unwrap_or(e.home);
    let map = &e.w.map;
    let start = ways.on_the_way(map, front, 0).and_then(|_| {
        let round = front.tile();
        let tiles = (-4..=4).flat_map(|y| (-4..=4).map(move |x| (x, y)));
        tiles.filter_map(|(x, y)| map.at(i32::from(round.x) + x, i32::from(round.y) + y)).filter_map(|t| ways.far(map, t)).min()
    });
    let post = start.and_then(|far| ways.on_the_way(map, front, far.saturating_sub(POST)));
    mind.post = Some(post.unwrap_or_else(|| front.toward(foe, i32::from(POST) * ONE * 2 / 3)));
}
fn post(e: &Eyes, mind: &Mind) -> Pos {
    mind.post.unwrap_or(e.home)
}

/// Where somebody attacks, and how strong they are there.
fn threat(e: &Eyes) -> Option<(Pos, i32)> {
    let armed = e.foes.iter().filter(|(_, u)| e.power(u) > 0 && e.kind(u).size.is_none());
    let near_us = |at: Pos| e.buildings().any(|(_, b)| near(b.at, at, ALARM));
    let mut worst: Option<(Pos, i32)> = None;
    for (_, u) in armed.filter(|(_, u)| near_us(u.at)) {
        if worst.is_some_and(|w| near(w.0, u.at, 5)) {
            continue;
        }
        let power = e.foe_power(u.at, 8);
        if worst.is_none_or(|w| w.1 < power) {
            worst = Some((u.at, power));
        }
    }
    worst
}

fn defend(e: &Eyes, mind: &mut Mind, hand: &mut Hand, at: Pos, danger: i32) {
    let home: Vec<Seen> = e.fighters().filter(|(_, u)| !matches!(u.mind.group, ATTACK | SCOUT)).collect();
    let mut power: i32 = home.iter().map(|(_, u)| e.power(u)).sum();
    // The attack is called back when home alone can't hold it, unless it is just about to win over there.
    if let Some(goal) = mind.attacking
        && power * 10 < danger * 8
        && danger > 150
    {
        let away = centre(e.group(ATTACK).map(|s| s.1)).unwrap_or(goal);
        if !(mind.charge && near(away, goal, 12)) || danger > 700 {
            retreat(e, mind, hand, secs(20));
            power += e.group(ATTACK).map(|(_, u)| e.power(u)).sum::<i32>();
        }
    }
    let towers: i32 = e.buildings().filter(|(_, u)| near(u.at, at, 9)).map(|(_, u)| e.power(u)).sum();
    // Much too strong: stand together at the main building instead of running into it one by one.
    let nerve = if e.skill == Skill::Calm { 0 } else { 45 };
    let base = e.mains.iter().map(|m| m.1.at).min_by_key(|m| m.dist2(at)).unwrap_or(e.home);
    let hold = (power + towers) * 100 < danger * nerve && !near(at, base, 9);
    let to = if hold { base } else { at };
    // Against two raiders one doesn't send forty.
    let mut enough = if e.skill == Skill::Calm { i32::MAX } else { danger * 3 + 200 };
    let mut go = Vec::new();
    let mut near_first = home;
    near_first.sort_by_key(|(_, u)| u.at.dist2(at));
    for (id, u) in near_first {
        if enough <= 0 {
            break;
        }
        if !at_ease(u) {
            continue;
        }
        enough -= e.power(u);
        let busy = u.fight.target.is_some() && near(u.at, at, 10);
        if !busy && !bound_for(u, to, 5) && hand.free(id) {
            go.push(id);
        }
    }
    hand.order(go, Order::AttackMove(to));
}

/// At the post, with nothing to do.
fn wait(e: &Eyes, mind: &Mind, hand: &mut Hand) {
    let at = post(e, mind);
    let mut go = Vec::new();
    let springs: Vec<Pos> = e.buildings().filter(|(_, u)| e.kind(u).wets > 0 && u.finished()).map(|(_, u)| u.at).collect();
    for (id, u) in e.fighters().filter(|(_, u)| u.mind.group <= HOME) {
        // The Brine get well on wet ground: first there, then back to the others.
        if e.people == People::Brine && u.hp * 100 < e.rules.most_hp(u) * 75 && at_ease(u) && u.fight.target.is_none() {
            let wet = e.w.map.get(u.at.tile()).is_some_and(|c| c.wet);
            if !wet
                && hand.free(id)
                && let Some(s) = springs.iter().min_by_key(|s| s.dist2(u.at))
                && !bound_for(u, *s, 6)
            {
                hand.one(id, Order::Move(s.toward(at, 3 * ONE)));
            }
            continue;
        }
        if at_ease(u) && u.fight.target.is_none() && !bound_for(u, at, 8) && hand.free(id) {
            go.push(id);
        }
    }
    hand.order(go, Order::AttackMove(at));
}

/// Is it time for a wave?
fn ready(e: &Eyes, mind: &Mind) -> bool {
    // Against a calm one a beginner has time to find the buttons.
    if e.now < mind.next || e.skill == Skill::Calm && e.now < CALM_UNTIL {
        return false;
    }
    let t = temper(e.skill);
    let army: i32 = e.group(HOME).map(|(_, u)| e.power(u)).sum();
    let seen = e.seen_army(mind);
    let me = e.w.player(e.me);
    let full = me.room_used >= 165;
    // Courage grows with waiting: two careful players would stand there for ever.
    let waited = ((e.now - mind.next) / secs(30)) as i32 * 8;
    let strong = army >= t.first + t.more * mind.waves.min(8) as i32 - waited * t.first / 100;
    let brave = army * 100 >= seen * (t.than_seen - waited).max(60);
    let now = strong && brave || (full && army * 2 > seen) || (e.skill == Skill::Calm && army > t.first);
    now && army > 200 && tide_fits(e, mind)
}
/// The Brine come with the sea: they set out so that it is high when they arrive.
fn tide_fits(e: &Eyes, mind: &Mind) -> bool {
    if e.people != People::Brine || e.skill == Skill::Calm {
        return true;
    }
    let way = post(e, mind).dist(e.foe_home());
    let slow = e.group(HOME).map(|(_, u)| e.kind(u).speed).filter(|s| *s > 0).min().unwrap_or(1).max(1);
    // Ways are never straight.
    let takes = (way * 5 / 4 / slow) as u32;
    let cycle = LOW_TIDE + HIGH_TIDE;
    let till = e.to_high_tide() + if e.high_tide() { e.w.tide.turns.saturating_sub(e.now) + LOW_TIDE } else { 0 };
    // Any flood will do when the way is longer than one tide.
    let early = (till % cycle).abs_diff(takes % cycle);
    early < secs(5) || early > cycle - secs(5)
}

/// The next thing to destroy, for an army that stands at `from`.
fn prey(e: &Eyes, mind: &Mind, from: Pos) -> Option<Pos> {
    let guards = |at: Pos| {
        let army: i32 = mind.seen.iter().filter(|s| e.fights(s.kind) && near(s.at, at, 10)).map(|s| e.worth(s.kind)).sum();
        army + e.guard_power(at, 8)
    };
    let score = |(at, kind): &(Pos, KindId)| {
        let k = e.rules.kind(*kind);
        let good = if k.main { 14 } else { 0 } + if k.weapons.is_empty() { 0 } else { -4 };
        let guard = if e.skill == Skill::Sharp { guards(*at) / 40 } else { 0 };
        at.dist(from) / ONE + guard - good
    };
    let tried = |at: Pos| mind.avoid.iter().any(|a| a.0 == at.tile() && a.1 > e.now);
    let known = e.foe_buildings().into_iter().min_by_key(|b| (tried(b.0), score(b), b.0.x, b.0.y)).map(|b| b.0);
    // Nothing known: first where he may have begun, then into the dark, then round and round.
    known.or_else(|| {
        let starts = e.w.map.starts.iter().filter(|t| !near(t.middle(), e.home, 10) && !e.knows(**t)).map(|t| t.middle());
        starts.min_by_key(|p| p.dist2(from))
    })
    .or_else(|| dark(e, mind, from, false))
    .or_else(|| {
        let map = &e.w.map;
        let mut dice = e.w.dice(Stream::Mind, 300 + u32::from(e.me.0));
        let spots = (0..20).filter_map(|_| map.at(dice.below(map.wide.into()) as i32, dice.below(map.high.into()) as i32));
        spots.filter(|t| map.walkable(*t) && !e.sees(*t)).map(|t| t.middle()).max_by_key(|p| p.dist2(from))
    })
}

fn set_out(e: &Eyes, mind: &mut Mind, hand: &mut Hand) {
    let at = post(e, mind);
    let Some(goal) = prey(e, mind, at) else { return };
    let t = temper(e.skill);
    let mut all: Vec<Seen> = e.group(HOME).filter(|(_, u)| at_ease(u)).collect();
    all.sort_by_key(|(_, u)| u.at.dist2(at));
    let sum: i32 = all.iter().map(|(_, u)| e.power(u)).sum();
    // A calm one sends waves a beginner can count, however rich it has become.
    let most = if e.skill == Skill::Calm { 350 + 150 * mind.waves.min(12) as i32 } else { i32::MAX };
    let force = (sum * t.share / 100).min(most);
    let mut left = force;
    let mut go = Vec::new();
    for (id, u) in all {
        if left <= 0 {
            break;
        }
        left -= e.power(u);
        hand.group(id, ATTACK);
        go.push(id);
    }
    if go.is_empty() {
        return;
    }
    mind.force = force;
    aim(e, mind, at, goal);
    (mind.since, mind.charge) = (e.now, false);
    hand.order(go, Order::AttackMove(mind.camp.unwrap_or(goal)));
}
/// Sets the goal, and the camp before it.
fn aim(e: &Eyes, mind: &mut Mind, from: Pos, goal: Pos) {
    let ways = Ways::from(&e.w.map, goal, u16::MAX - 1);
    mind.camp = ways.on_the_way(&e.w.map, from, CAMP);
    mind.attacking = Some(goal);
    mind.gather_until = 0;
}

fn retreat(e: &Eyes, mind: &mut Mind, hand: &mut Hand, rest: u32) {
    let at = post(e, mind);
    let mut go = Vec::new();
    for (id, u) in e.group(ATTACK) {
        hand.group(id, HOME);
        if !u.set && u.vit.fusing.is_none() {
            go.push(id);
        }
    }
    hand.order(go, Order::Move(at));
    (mind.attacking, mind.camp, mind.charge) = (None, None, false);
    mind.waves += 1;
    mind.next = e.now + rest;
    mind.fled = e.now;
}

fn lead(e: &Eyes, mind: &mut Mind, hand: &mut Hand, goal: Pos) {
    let t = temper(e.skill);
    let men: Vec<Seen> = e.group(ATTACK).collect();
    let power: i32 = men.iter().map(|(_, u)| e.power(u)).sum();
    if men.is_empty() || power * 6 < mind.force {
        return retreat(e, mind, hand, t.rest);
    }
    let middle = centre(men.iter().map(|s| s.1)).unwrap_or(goal);
    // Judged where most are, not in the middle between two halves.
    let at = men.iter().map(|s| s.1.at).min_by_key(|p| p.dist2(middle)).unwrap_or(middle);
    let ours: i32 = men.iter().filter(|(_, u)| near(u.at, at, 11)).map(|(_, u)| e.power(u)).sum();
    let theirs = e.foe_power(at, 11) + e.guard_power(at, 7);
    let mut nerve = t.nerve;
    if e.people == People::Brine && e.skill != Skill::Calm {
        // With the sea at their side they stay longer; when it goes, so do they.
        nerve += if e.high_tide() { -15 } else { 15 };
    }
    // With all bunks full a loss is soon made good.
    if e.w.player(e.me).room_used > 150 {
        nerve -= 20;
    }
    if theirs > 150 && ours * 100 < theirs * nerve {
        return retreat(e, mind, hand, t.rest);
    }
    let camp = mind.camp.unwrap_or(goal);
    if !mind.charge {
        let there = men.iter().filter(|(_, u)| near(u.at, camp, 8)).count();
        let first = there * 4 >= men.len();
        if first && mind.gather_until == 0 {
            mind.gather_until = e.now + PATIENCE;
        }
        let waited = (mind.gather_until > 0 && e.now > mind.gather_until) || e.now > mind.since + secs(100);
        let met = theirs > ours / 4;
        if there * 10 >= men.len() * 8 || waited || met {
            mind.charge = true;
        }
    } else if near(at, goal, 6) || men.iter().any(|(_, u)| near(u.at, goal, 3)) {
        // Nothing left here? On to the next.
        let stands = e.foe_buildings().iter().any(|b| near(b.0, goal, 3));
        if !stands || e.now > mind.since + secs(240) {
            mind.avoid.push((goal.tile(), e.now + secs(90)));
            match prey(e, mind, at) {
                Some(next) => {
                    mind.attacking = Some(next);
                    // A long way: gather again.
                    if !near(next, at, 26) {
                        aim(e, mind, at, next);
                        mind.charge = false;
                    }
                    mind.since = e.now;
                }
                None => return retreat(e, mind, hand, t.rest),
            }
        }
    }
    let to = if mind.charge { mind.attacking.unwrap_or(goal) } else { mind.camp.unwrap_or(goal) };
    let go: Vec<UnitId> = men
        .iter()
        .filter(|(id, u)| at_ease(u) && u.fight.target.is_none() && !bound_for(u, to, 9) && hand.free(*id))
        .map(|s| s.0)
        .collect();
    hand.order(go, Order::AttackMove(to));
    reinforce(e, mind, hand, to);
}

/// While it goes well, those who were made since then follow in a group.
fn reinforce(e: &Eyes, mind: &Mind, hand: &mut Hand, to: Pos) {
    if e.skill == Skill::Calm || !mind.charge {
        return;
    }
    let new: Vec<Seen> = e.group(HOME).filter(|(id, u)| at_ease(u) && hand.free(*id)).collect();
    let power: i32 = new.iter().map(|(_, u)| e.power(u)).sum();
    if power < 350.max(mind.force / 4) {
        return;
    }
    for (id, _) in &new {
        hand.group(*id, ATTACK);
    }
    hand.order(new.into_iter().map(|s| s.0).collect(), Order::AttackMove(to));
}

/// How it stands where the attack is: own power there and that of the others.
pub fn balance(e: &Eyes, at: Pos) -> (i32, i32) {
    (e.own_power(at, 11), e.foe_power(at, 11) + e.guard_power(at, 7))
}
/// The middle of the attackers.
pub fn front(e: &Eyes) -> Option<Pos> {
    let men: Vec<&Unit> = e.group(ATTACK).map(|s| s.1).collect();
    let middle = centre(men.iter().copied())?;
    men.iter().map(|u| u.at).min_by_key(|p| p.dist2(middle))
}
