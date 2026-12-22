//! Everybody who can stand in somebody's way, taken out of the world for one tick.

use crate::atlas::{Atlas, class_of};
use crate::ground::{Footing, HARD};
use sg_contract::*;

/// In what mood it is towards others who want its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    /// Set up, holding its place, building: nobody moves it.
    Fixed,
    /// Fighting or at work: moves hardly.
    Busy,
    /// Steps aside for friends.
    Idle,
    Moving,
    /// In the air by force, or on its way out of a wall: touches nobody.
    Ghost,
}

#[derive(Clone, Debug)]
pub struct Body {
    pub id: UnitId,
    pub player: PlayerId,
    pub team: u8,
    pub from: Pos,
    pub at: Pos,
    pub face: Pos,
    pub radius: i32,
    pub hard: i32,
    pub air: bool,
    pub moves: Moves,
    pub class: u8,
    pub mood: Mood,
    /// Parts it can go in this tick.
    pub pace: i32,
    pub go: Go,
    /// Its order is content with "as near as one gets, beside the others".
    pub easy: bool,
    /// Goes for an enemy.
    pub hunts: bool,
    /// Attacks with others: keeps with them.
    pub march: bool,
    /// Workers on their rounds walk through their own people.
    pub rounds: bool,
    /// Wants to walk; how far at most.
    pub wants: bool,
    pub most: i32,
    pub walk: WalkPart,
}
impl Body {
    pub fn footing<'a>(&self, atlas: &'a Atlas) -> Option<Footing<'a>> {
        Footing::of(atlas, self.moves, self.class, self.hard)
    }
    pub fn arrive(&mut self, goal: Pos) {
        self.walk.there = true;
        self.walk.stuck = 0;
        self.walk.place = Some(goal);
        self.walk.stood = self.at;
        self.wants = false;
        if self.mood == Mood::Moving {
            self.mood = Mood::Idle;
        }
    }
}

/// Buildings don't walk, but packed wagons do.
pub fn is_house(rules: &Rules, u: &Unit) -> bool {
    rules.kind(u.kind).size.is_some() && !u.rig.packed
}

/// Parts a tick for this unit here and now, with ailments, upgrades, tide and wet ground; 0 when it can't walk.
pub fn pace_of(w: &World, rules: &Rules, u: &Unit) -> i32 {
    let k = rules.kind(u.kind);
    let now = w.tick;
    let folding = u.rig.folding.is_some_and(|t| t > now);
    if is_house(rules, u) || u.set || u.busy_until > now || folding || !u.finished() {
        return 0;
    }
    if u.has(Affliction::Held, now) || u.has(Affliction::Stunned, now) {
        return 0;
    }
    // A wagon for which the rules give no speed goes at a walk.
    let mut pace = if k.speed == 0 && k.size.is_some() { speed(110) } else { k.speed };
    let of = w.players.get(usize::from(u.player.0));
    let mut percent = 100;
    for (i, up) in rules.upgrades.iter().enumerate() {
        if let Gain::Speed { kind, percent: more } = up.gain
            && kind == u.kind
        {
            percent += more * of.map_or(0, |p| i32::from(p.level(UpgradeId(i as u16))));
        }
    }
    if !k.flies
        && let Some(c) = w.map.get(u.at.tile())
    {
        let flood = w.tide.high && c.ground == Ground::Basin;
        let own = k.people == People::Brine;
        if own && (c.wet || (flood && k.moves == Moves::Swims)) {
            percent += 20;
        } else if flood && !own {
            pace = pace * 60 / 100;
        }
    }
    pace = pace * percent / 100;
    if u.has(Affliction::Slowed, now) {
        pace /= 2;
    }
    if u.has(Affliction::Overtime, now) {
        pace *= 2;
    }
    pace.clamp(0, ONE - 64)
}

pub fn bodies(w: &World, rules: &Rules, atlas: &mut Atlas) -> Vec<Body> {
    let now = w.tick;
    let team = |p: PlayerId| w.players.get(usize::from(p.0)).map_or(0, |p| p.team);
    let mut all = Vec::with_capacity(w.units.len());
    for (id, u) in w.units.iter() {
        if !u.here() || is_house(rules, u) {
            continue;
        }
        let k = rules.kind(u.kind);
        let class = if k.flies { 0 } else { class_of(u.radius) };
        if !k.flies {
            atlas.need(k.moves, class);
        }
        let order = u.order();
        let easy =
            matches!(order, None | Some(Order::Move(_) | Order::AttackMove(_) | Order::Patrol(..) | Order::Follow(_) | Order::Unload(_)));
        let rounds = k.worker && matches!(order, Some(Order::Harvest(_) | Order::Return | Order::Scrap(_)));
        let works = u.harvest.working || (!easy && !matches!(order, Some(Order::Hold | Order::Attack(_) | Order::Board(_))));
        let pace = pace_of(w, rules, u);
        let mood = match u.go {
            Go::Flung(..) => Mood::Ghost,
            // Buried: whoever bumped into it would know.
            _ if u.set && k.hides => Mood::Ghost,
            _ if u.set || u.busy_until > now || u.rig.folding.is_some() || matches!(order, Some(Order::Hold)) => Mood::Fixed,
            Go::To(..) | Go::Near(..) if pace > 0 => Mood::Moving,
            // A transport waits for those who want in.
            _ if works || k.holds > 0 || u.fight.blow.is_some() || (u.fight.last_blow > 0 && now < u.fight.last_blow + 2 * HZ) => {
                Mood::Busy
            }
            _ => Mood::Idle,
        };
        all.push(Body {
            id,
            player: u.player,
            team: team(u.player),
            from: u.at,
            at: u.at,
            face: u.face,
            radius: u.radius.max(ONE / 16),
            hard: u.radius.clamp(ONE / 16, HARD),
            air: k.flies,
            moves: k.moves,
            class,
            mood,
            pace,
            go: u.go,
            easy,
            hunts: matches!(u.go, Go::Near(t, _) if w.units.get(t).is_some_and(|t| team(t.player) != team(u.player))),
            march: matches!(order, Some(Order::AttackMove(_) | Order::Patrol(..))),
            rounds,
            wants: false,
            most: 0,
            walk: u.walk.clone(),
        });
    }
    all
}
