//! What is built and in which order: room before it runs out, workers up to what the salt can feed, the goals of the plan, then more bases,
//! more halls and towers. All of it is asked anew at each thought, so what was lost is simply put up again.

use crate::{
    eyes::{Eyes, SCOUT, near},
    hand::Hand,
    land::{self, Purpose},
    make,
    plans::{self, Goal, Plan},
};
use sg_contract::*;

/// A place where building didn't work is left alone for so long.
const AVOID: u32 = secs(40);
/// Between two searches for a place for a new base, when there was none.
const AGAIN: u32 = secs(4);

/// What has to be done before one of a kind can be made.
pub enum Next {
    /// This one, now.
    Make(KindId),
    /// Something it needs is already on its way.
    Wait,
    Never,
}
/// The first thing missing on the way to `kind`.
pub fn next_for(e: &Eyes, kind: KindId, deep: u32) -> Next {
    let k = e.rules.kind(kind);
    if deep == 0 {
        return Next::Never;
    }
    let maker = if k.fused_of.is_empty() { k.made_by } else { None };
    if maker.is_none() && k.fused_of.is_empty() {
        return Next::Never;
    }
    for n in k.needs.iter().copied().chain(maker) {
        if e.done(n) == 0 {
            return if e.coming(n) > 0 { Next::Wait } else { next_for(e, n, deep - 1) };
        }
    }
    Next::Make(kind)
}

pub fn plan_of<'a>(e: &Eyes, mind: &Mind) -> &'a Plan {
    let all = plans::of(e.people);
    &all[usize::from(mind.plan) % all.len()]
}

struct Builder<'a, 'b> {
    e: &'a Eyes<'b>,
    mind: &'a mut Mind,
    hand: &'a mut Hand,
    placed: u32,
}

pub fn step(e: &Eyes, mind: &mut Mind, hand: &mut Hand) {
    mind.avoid.retain(|a| a.1 > e.now);
    // Now and then a calm one just looks at the sea.
    if e.skill == Skill::Calm && e.w.dice(Stream::Mind, 200 + u32::from(e.me.0)).chance(200) {
        return;
    }
    let foes = e.foe_power(e.home, 16);
    let pressed = foes > 0 && foes * 10 > e.own_power(e.home, 16) * 7;
    let mut b = Builder { e, mind, hand, placed: 0 };
    if e.mains.is_empty() && b.mains() == 0 {
        // Nothing else matters.
        let main = e.rules.main_of(e.people);
        b.put(main);
        if b.placed > 0 || e.w.player(e.me).salt < e.rules.kind(main).salt {
            return;
        }
    }
    b.workers();
    if pressed {
        // First somebody who can shoot, then the rest.
        make::army(e, b.mind, b.hand);
        b.towers(1);
    }
    b.room();
    let through = b.goals();
    if through || b.hand.purse.salt > 400 {
        b.expand();
    }
    let missing = make::army(e, b.mind, b.hand);
    if through || b.hand.purse.salt > 300 {
        make::study(e, b.mind, b.hand);
        b.more(missing);
    }
}

impl Builder<'_, '_> {
    /// Main buildings: standing, driving, being built or planned.
    fn mains(&self) -> i32 {
        self.e.all(self.e.rules.main_of(self.e.people))
    }
    /// Workers, and the reefs that were workers.
    fn hands(&self) -> i32 {
        let reefs = self.e.buildings().filter(|(_, u)| crate::work::sits_at(self.e, u).is_some()).count() as i32;
        self.e.all(self.e.worker()) + reefs
    }

    /// Workers up to what the bases can feed, one after the other.
    fn workers(&mut self) {
        let e = self.e;
        let worker = e.worker();
        let k = e.rules.kind(worker);
        let need = sg_harvest::need(e.w, e.rules, e.me);
        let most = match e.skill {
            Skill::Calm => 15,
            Skill::Even => 44,
            Skill::Sharp => 60,
        };
        // Those who will build: a Siphon is used up by it.
        let spare = match e.people {
            People::Rig => 2,
            People::Brine => 3,
            People::Vit => 1,
        };
        // A base that is being built will want some at once.
        let soon = 6 * e.coming(e.rules.main_of(e.people)).min(1);
        let useful: i32 = need.iter().map(|n| n.salt_most + n.glow_most).sum::<i32>() + spare + soon;
        let mut free = (useful.min(most) - self.hands()).max(i32::from(e.workers().count() == 0));
        let at_once = if e.people == People::Brine { 3 } else { 1 };
        for (id, u) in &e.mains {
            let line = u.base.queue.len() + u.brine.eggs.len();
            let ends = u.base.done * 10 > k.time * 7 && e.skill == Skill::Sharp;
            for _ in line..at_once + usize::from(ends) {
                if free <= 0 || self.hand.purse.room < k.room {
                    return;
                }
                if !self.hand.purse.can(k.salt, k.glow) {
                    // Workers come first, always.
                    self.hand.purse.take(k.salt, 0);
                    return;
                }
                self.hand.purse.take(k.salt, k.glow);
                self.hand.purse.room -= k.room;
                self.hand.say(vec![*id], What::Make { kind: worker, one: true });
                free -= 1;
            }
        }
    }

    /// Bunks, food or light before it runs out.
    fn room(&mut self) {
        let e = self.e;
        let Some(kind) = e.rules.ids().filter(|k| self.gives_only_room(*k)).min_by_key(|k| e.rules.kind(*k).salt) else { return };
        let gives = e.rules.kind(kind).gives_room;
        let main = e.rules.main_of(e.people);
        let coming = e.coming(kind) * gives + e.coming(main) * e.rules.kind(main).gives_room;
        let halls = e.buildings().filter(|(_, u)| u.finished() && make::makes_army(e, u.kind)).count() as i32;
        let margin = match e.skill {
            Skill::Calm => 3 + halls,
            Skill::Even => 4 + 2 * halls,
            Skill::Sharp => 5 + 3 * halls,
        } + if e.people == People::Brine { 2 * halls } else { 0 };
        let mut left = self.hand.purse.room + coming;
        let mut total = e.w.player(e.me).room + coming;
        while left < margin.min(24) && total < 200 {
            let before = self.placed;
            self.put(kind);
            if self.placed == before {
                return;
            }
            (left, total) = (left + gives, total + gives);
        }
    }
    fn gives_only_room(&self, k: KindId) -> bool {
        let k = self.e.rules.kind(k);
        k.people == self.e.people && k.gives_room > 0 && !k.main && k.size.is_some() && k.needs.iter().all(|n| self.e.done(*n) > 0)
    }

    /// Goes down the list; what can't be paid yet is laid by, and only what is left over goes on. True when nothing is open any more.
    fn goals(&mut self) -> bool {
        let e = self.e;
        let plan = plan_of(e, self.mind);
        let mut open = 0;
        for (i, goal) in plan.goals.iter().enumerate() {
            let passed = (i as u32) < self.mind.step;
            let met = match goal {
                Goal::Workers(n) => passed || self.hands() >= *n,
                Goal::Have(key, n) => e.named(key).is_none_or(|k| e.all(k) >= *n || (passed && e.fights(k)) || !self.sensible(k)),
                Goal::Bases(n) => self.mains() >= (*n).min(self.most_bases()),
                Goal::Study(n) => make::learnt(e) >= *n || !make::can_study(e),
            };
            if met {
                if open == 0 && i as u32 == self.mind.step {
                    self.mind.step += 1;
                }
                continue;
            }
            open += 1;
            match goal {
                // Its turn hasn't come before there are hands for it; but nobody sits on a heap of salt.
                Goal::Workers(_) if self.hand.purse.salt < 250 => return false,
                Goal::Workers(_) => {}
                Goal::Have(key, _) => {
                    if let Some(k) = e.named(key) {
                        self.pursue(k);
                    }
                }
                Goal::Bases(_) => self.settle(),
                Goal::Study(_) => make::study(e, self.mind, self.hand),
            }
            if open >= 3 || self.hand.purse.salt <= 0 {
                return false;
            }
        }
        open == 0
    }
    /// A pump without a vent, or towers of a tree that isn't there, would hold up everything.
    fn sensible(&self, k: KindId) -> bool {
        let kind = self.e.rules.kind(k);
        !(kind.on_vent && self.e.done(k) > 0 && land::vent(self.e, self.mind, k).is_none())
    }
    fn most_bases(&self) -> i32 {
        match self.e.skill {
            Skill::Calm => 2,
            Skill::Even => 4,
            Skill::Sharp => 5,
        }
    }

    /// Whatever comes first on the way to this kind.
    fn pursue(&mut self, kind: KindId) {
        let e = self.e;
        let Next::Make(kind) = next_for(e, kind, 6) else { return };
        let k = e.rules.kind(kind);
        if k.glow > self.hand.purse.glow && !k.on_vent {
            // Without a pump it would wait for ever.
            if let Some(pump) = pump_of(e)
                && e.all(pump) == 0
                && pump != kind
            {
                return self.put(pump);
            }
        }
        if k.size.is_some() {
            self.put(kind);
        } else {
            make::one(e, self.hand, kind);
        }
    }

    /// Sends somebody to build it, or lays the price by.
    fn put(&mut self, kind: KindId) {
        let e = self.e;
        let k = e.rules.kind(kind);
        if e.done(kind) == 0 && !k.needs.iter().all(|n| e.done(*n) > 0) {
            return;
        }
        // A quick one lets the worker start before the last salt is in.
        let soon = if e.skill == Skill::Sharp { k.salt / 8 } else { 0 };
        let most = if e.skill == Skill::Sharp { 2 } else { 1 };
        if !self.hand.purse.can(k.salt - soon, k.glow) || self.placed >= most {
            self.hand.purse.take(k.salt, k.glow.min(self.hand.purse.glow.max(0)));
            return;
        }
        let Some((at, near_to)) = self.place(kind) else { return };
        let Some(who) = self.builder(near_to) else { return };
        self.hand.one(who, Order::Build(kind, at));
        self.hand.purse.take(k.salt, k.glow);
        self.mind.avoid.push((at, e.now + AVOID));
        self.placed += 1;
    }
    fn builder(&self, at: Pos) -> Option<UnitId> {
        let e = self.e;
        let idle = |u: &Unit| matches!(u.order(), None | Some(Order::Harvest(_) | Order::Return | Order::Move(_)));
        let free = e.workers().filter(|(id, u)| u.here() && idle(u) && u.mind.group != SCOUT && self.hand.free(*id));
        // Whoever has a box on the back brings it home first.
        let far = |u: &Unit| u.at.dist(at) + if u.harvest.load > 0 { 4 * ONE } else { 0 } + if u.order().is_none() { 0 } else { 2 * ONE };
        free.min_by_key(|(_, u)| far(u)).map(|s| s.0)
    }
    /// The tile, and where that is.
    fn place(&self, kind: KindId) -> Option<(Tile, Pos)> {
        let (e, mind) = (self.e, &*self.mind);
        let k = e.rules.kind(kind);
        let size = k.size?;
        let with = |t: Tile| (t, middle_of(t, size));
        if k.main {
            // The first of all goes where the last people are left, the others to new salt.
            let new = land::new_home(e, mind, kind);
            return new.or_else(|| if e.mains.is_empty() { land::place(e, mind, kind, e.home, Purpose::Work) } else { None }).map(with);
        }
        if k.on_vent {
            return land::vent(e, mind, kind).map(with);
        }
        let mains: Vec<Pos> = if e.mains.is_empty() { vec![e.home] } else { e.mains.iter().map(|m| m.1.at).collect() };
        let round = |at: Pos| e.buildings().filter(|(_, u)| u.kind == kind && near(u.at, at, 12)).count();
        let bare = mains.iter().copied().min_by_key(|m| round(*m)).unwrap_or(e.home);
        let first = mains.first().copied().unwrap_or(e.home);
        let armed = !k.weapons.is_empty();
        let (at, purpose) = if armed {
            (bare, Purpose::Tower)
        } else if k.wets > 0 {
            (bare, Purpose::Spire)
        } else if k.relay {
            // One at each base, then one at the front.
            (bare, if round(bare) == 0 { Purpose::Work } else { Purpose::Tower })
        } else if k.gives_room > 0 {
            (bare, Purpose::Room)
        } else {
            (first, Purpose::Work)
        };
        if let Some(t) = land::place(e, mind, kind, at, purpose) {
            return Some(with(t));
        }
        let other = mains.iter().rev().copied().find(|m| *m != at)?;
        land::place(e, mind, kind, other, purpose).map(with)
    }

    /// Another main building beside new salt.
    fn settle(&mut self) {
        let main = self.e.rules.main_of(self.e.people);
        if self.e.coming(main) > 0 {
            return;
        }
        if self.hand.purse.can(self.e.rules.kind(main).salt, 0) {
            // The search goes over the whole map: after a vain one it waits. The price is not laid by for a place nobody has found yet.
            if self.mind.notes.first().is_some_and(|until| *until > self.e.now as i32) {
                return;
            }
            if land::new_home(self.e, self.mind, main).is_none() {
                self.mind.notes = vec![(self.e.now + AGAIN) as i32];
                return self.look_for_home();
            }
        }
        self.put(main);
    }
    /// Somebody has to see the ground before a base can stand on it.
    fn look_for_home(&mut self) {
        let e = self.e;
        if e.workers().count() < 7 || e.workers().any(|(_, u)| u.mind.group == SCOUT && near(u.at, e.home, 40)) {
            return;
        }
        let Some(to) = land::half_seen(e, self.mind).or_else(|| land::dark(e, self.mind, e.home, false)) else { return };
        let Some(who) = self.builder(to) else { return };
        self.hand.group(who, SCOUT);
        self.hand.note(who);
        self.hand.one(who, Order::Move(to));
        self.mind.avoid.push((to.tile(), e.now + AVOID * 2));
    }
    /// When the salt runs low or the bases are full.
    fn expand(&mut self) {
        let e = self.e;
        let main = e.rules.main_of(e.people);
        let mains = self.mains();
        if mains >= self.most_bases() || e.coming(main) > 0 {
            return;
        }
        let ours = e.fields().filter(|(_, f)| f.good == Good::Salt && e.mains.iter().any(|m| near(m.1.at, f.middle(), land::NEAR_MAIN)));
        let left: i32 = ours.map(|(_, f)| f.left).sum();
        let more: i32 = sg_harvest::need(e.w, e.rules, e.me).iter().map(|n| n.more()).sum();
        let after = match e.skill {
            Skill::Calm => 540,
            Skill::Even => 270,
            Skill::Sharp => 200,
        } * mains as u32;
        if left < 1200 || (more <= 3 && e.now > secs(after)) {
            self.settle();
        }
    }

    /// Salt left over after everything: another hall, more towers, more wet ground.
    fn more(&mut self, missing: Option<KindId>) {
        let e = self.e;
        if self.hand.purse.salt < 250 {
            return;
        }
        let each = match e.skill {
            Skill::Calm => 1,
            Skill::Even => 2,
            Skill::Sharp => 3,
        };
        if let Some(hall) = missing
            && e.coming(hall) == 0
            && e.all(hall) < each * self.mains().max(1)
        {
            self.pursue(hall);
        }
        // Glow is what the good things are made of.
        if let Some(pump) = pump_of(e)
            && self.hand.purse.glow < 150
            && e.coming(pump) == 0
        {
            self.pursue(pump);
        }
        if e.people == People::Brine
            && let Some(spire) = e.sort(|k| k.wets > 0 && !k.main && k.size.is_some())
            && e.all(spire) < 3 * self.mains()
            && self.hand.purse.salt > 300
        {
            self.pursue(spire);
        }
        self.towers(if e.skill == Skill::Calm { 1 } else { 2 + self.mind.waves.min(2) as i32 });
    }
    fn towers(&mut self, each: i32) {
        let e = self.e;
        if let Some(k) = e.named(plans::tower(e.people))
            && e.all(k) < each * self.mains()
            && e.coming(k) < 2
        {
            self.pursue(k);
        }
    }
}

/// The building for vents; not the Reef, which stands on salt.
pub fn pump_of(e: &Eyes) -> Option<KindId> {
    e.sort(|k| k.on_vent && k.size == Some((2, 2)))
}
