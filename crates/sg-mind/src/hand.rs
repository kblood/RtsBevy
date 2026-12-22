//! What a thought wants done. It becomes `Command`s for the next tick; nothing else in the world is touched but the own notes on units.

use sg_contract::*;

/// What may still be spent in this thought.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Purse {
    pub salt: i32,
    pub glow: i32,
    pub room: i32,
}
impl Purse {
    pub fn can(&self, salt: i32, glow: i32) -> bool {
        // What costs no Glow doesn't care that the Glow is promised to something else.
        self.salt >= salt && (glow <= 0 || self.glow >= glow)
    }
    /// Also for laying something by: may go below nothing.
    pub fn take(&mut self, salt: i32, glow: i32) {
        self.salt -= salt;
        self.glow -= glow;
    }
}

#[derive(Default)]
pub struct Hand {
    pub purse: Purse,
    said: Vec<(Vec<UnitId>, What)>,
    taken: Vec<UnitId>,
    groups: Vec<(UnitId, u8)>,
    casts: Vec<UnitId>,
}
impl Hand {
    /// Has this one been told nothing yet in this thought?
    pub fn free(&self, id: UnitId) -> bool {
        !self.taken.contains(&id)
    }
    /// They have been told something that isn't an order.
    pub fn keep(&mut self, units: &[UnitId]) {
        self.taken.extend(units);
    }
    pub fn say(&mut self, units: Vec<UnitId>, what: What) {
        self.said.push((units, what));
    }
    pub fn order(&mut self, units: Vec<UnitId>, order: Order) {
        if units.is_empty() {
            return;
        }
        self.taken.extend(&units);
        self.say(units, What::Order { order, queue: false });
    }
    pub fn one(&mut self, unit: UnitId, order: Order) {
        self.order(vec![unit], order);
    }
    /// After what it has to do.
    pub fn then(&mut self, units: Vec<UnitId>, order: Order) {
        if !units.is_empty() {
            self.say(units, What::Order { order, queue: true });
        }
    }
    pub fn cast(&mut self, unit: UnitId, ability: Ability, target: Target) {
        self.casts.push(unit);
        self.one(unit, Order::Cast(ability, target));
    }
    pub fn note(&mut self, unit: UnitId) {
        self.casts.push(unit);
    }
    pub fn group(&mut self, unit: UnitId, group: u8) {
        self.groups.push((unit, group));
    }
    pub fn speak(self, w: &mut World, me: PlayerId) {
        let tick = w.tick;
        for (units, what) in self.said {
            w.queue.push(Command { tick: tick + 1, by: me, units, what });
        }
        for (id, group) in self.groups {
            if let Some(u) = w.units.get_mut(id)
                && u.mind.group != group
            {
                (u.mind.group, u.mind.since) = (group, tick);
            }
        }
        for id in self.casts {
            if let Some(u) = w.units.get_mut(id) {
                u.mind.cast = tick;
            }
        }
    }
}
