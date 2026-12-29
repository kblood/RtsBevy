//! A scripted person, for runs without one: gathers, builds after a list, makes a mixed army, defends, attacks in waves, uses abilities and the
//! rule of its people. It says everything through `Command`s and knows only what its player sees. Not a good opponent, a sensible one.

use crate::{
    tally::{is_army, price},
    tricks::{order, say, tricks},
};
use sg_contract::*;

/// Ticks between two thoughts.
const BEAT: u32 = HZ / 2;
/// More workers than this don't pay.
const WORKERS: usize = 34;
/// Enemies this near to a building of ours are answered.
const HOME: i32 = 16 * ONE;
/// Value of the first wave, and how much more each following one must have.
const WAVE: u32 = 700;
const MORE: u32 = 350;
/// Tiles round the main building where houses are looked for.
const FAR: i32 = 15;

const RIG: &[&str] = &[
    "crewhall", "gluepump", "garage", "foundry", "crewhall", "yard", "slip", "nailpost", "gluepump", "airmast", "signal", "garage", "slip",
    "gluepump", "yard",
];
const BRINE: &[&str] = &[
    "broodpool",
    "ventbloom",
    "tidespire",
    "grotto",
    "moonaltar",
    "wellspring",
    "broodpool",
    "ventbloom",
    "driftnest",
    "abyss",
    "stinger",
    "grotto",
    "wellspring",
    "abyss",
];
const VIT: &[&str] =
    &["kiln", "still", "crucible", "kiln", "greatlens", "still", "atelier", "kiln", "oculus", "basilica", "still", "kiln", "greatlens"];

pub struct Person {
    pub id: PlayerId,
    waves: u32,
    /// Where the army goes, and what it was worth when it left.
    attack: Option<(Pos, u32)>,
    /// Places where nobody was found.
    empty: Vec<Pos>,
    /// A house that was ordered, until when nothing more is said about it.
    waits: u32,
}

/// What it can see of itself at the moment.
struct Mine {
    houses: Vec<(UnitId, KindId, Pos, bool)>,
    workers: Vec<UnitId>,
    idle: Vec<UnitId>,
    army: Vec<UnitId>,
    main: Pos,
}

impl Person {
    pub fn new(id: PlayerId) -> Person {
        Person { id, waves: 0, attack: None, empty: Vec::new(), waits: 0 }
    }
    /// What it says now; put it into `World::queue`.
    pub fn think(&mut self, w: &World, rules: &Rules) -> Vec<Command> {
        let mut out = Vec::new();
        if w.players.get(usize::from(self.id.0)).is_none_or(|p| p.lost || p.computer.is_some()) || w.over.is_some() {
            return out;
        }
        tricks(w, rules, self.id, &mut out);
        if !w.tick.is_multiple_of(BEAT) {
            return out;
        }
        let Some(mine) = self.look(w, rules) else { return out };
        let mut purse = (w.player(self.id).salt, w.player(self.id).glow);
        self.gather(w, rules, &mine, &mut out);
        self.build(w, rules, &mine, &mut purse, &mut out);
        self.make(w, rules, &mine, &mut purse, &mut out);
        if w.tick.is_multiple_of(secs(2)) {
            self.army(w, rules, &mine, &mut out);
        }
        out
    }
    fn look(&self, w: &World, rules: &Rules) -> Option<Mine> {
        let mut m = Mine { houses: Vec::new(), workers: Vec::new(), idle: Vec::new(), army: Vec::new(), main: Pos::default() };
        for (id, u) in w.units.iter().filter(|(_, u)| u.player == self.id && u.gone.is_none() && u.image_until.is_none()) {
            let k = rules.kind(u.kind);
            if k.size.is_some() {
                m.houses.push((id, u.kind, u.at, u.finished()));
            } else if k.worker {
                m.workers.push(id);
                if u.orders.is_empty() && u.here() {
                    m.idle.push(id);
                }
            } else if u.inside.is_none() {
                m.army.push(id);
            }
        }
        let main = m.houses.iter().find(|h| rules.kind(h.1).main).or(m.houses.first())?;
        m.main = main.2;
        Some(m)
    }

    fn gather(&self, w: &World, rules: &Rules, m: &Mine, out: &mut Vec<Command>) {
        let mains: Vec<Pos> = m.houses.iter().filter(|h| h.3 && rules.kind(h.1).main).map(|h| h.2).collect();
        let brine = w.player(self.id).people == People::Brine;
        // Snails that go to the salt never come back; one always stays to build.
        let spare = if brine { 2 } else { 0 };
        for id in m.idle.iter().skip(spare) {
            let Some(u) = w.units.get(*id) else { continue };
            let near = |f: &Field| mains.iter().map(|p| p.dist2(f.middle())).min().unwrap_or(i64::MAX);
            let salt = w.fields.iter().filter(|(_, f)| f.good == Good::Salt && f.left > 0 && (!brine || f.used_by.is_none()));
            if let Some((f, _)) = salt.min_by_key(|(f, x)| (near(x) / i64::from(ONE * ONE) / 100, x.middle().dist2(u.at), *f)) {
                out.push(order(w, self.id, vec![*id], Order::Harvest(f)));
            }
        }
        if brine {
            return;
        }
        for n in sg_harvest::need(w, rules, self.id).iter().filter(|n| n.glow < n.glow_most && n.salt >= 4) {
            let pump = w.fields.iter().find(|(_, f)| {
                let here = m.workers.iter().filter(|id| {
                    w.units.get(**id).is_some_and(|u| u.harvest.field.is_some_and(|x| w.fields.get(x).is_some_and(|x| x.at == f.at)))
                });
                f.good == Good::Glow
                    && f.left > 0
                    && f.middle().dist(n.at) < HOME
                    && f.used_by.and_then(|b| w.units.get(b)).is_some_and(|b| b.player == self.id && b.finished())
                    && (here.count() as i32) < n.glow_most.min(3)
            });
            let free = |id: &&UnitId| {
                w.units.get(**id).is_some_and(|u| {
                    let salt = |f| w.fields.get(f).is_some_and(|f| f.good == Good::Salt);
                    matches!(u.order(), Some(Order::Harvest(f)) if salt(*f)) && u.harvest.load == 0 && u.at.dist(n.at) < HOME
                })
            };
            if let (Some((f, _)), Some(id)) = (pump, m.workers.iter().find(free)) {
                out.push(order(w, self.id, vec![*id], Order::Harvest(f)));
                break;
            }
        }
    }

    fn build(&mut self, w: &World, rules: &Rules, m: &Mine, purse: &mut (i32, i32), out: &mut Vec<Command>) {
        let me = w.player(self.id);
        let (list, bed) = match me.people {
            People::Rig => (RIG, "bunkhouse"),
            People::Brine => (BRINE, "kelpbed"),
            People::Vit => (VIT, "heliostat"),
        };
        let coming = |k: KindId| {
            m.houses.iter().filter(|h| h.1 == k && !h.3).count()
                + m.workers
                    .iter()
                    .filter(|id| w.units.get(**id).is_some_and(|u| u.orders.iter().any(|o| matches!(o, Order::Build(x, _) if *x == k))))
                    .count()
        };
        let bed = rules.named(bed);
        let makers = m.houses.iter().filter(|h| h.3).count() as i32;
        let tight = me.room < 200 && me.room - me.room_used <= (makers * 2).min(16);
        let want = if tight && coming(bed) == 0 {
            Some(bed)
        } else {
            // The first of the list that isn't there yet, one after the other.
            let mut have: Vec<KindId> = m.houses.iter().map(|h| h.1).collect();
            let extra = usize::from(have.iter().filter(|k| rules.kind(**k).main).count() > 0);
            let mains = have.iter().position(|k| rules.kind(*k).main);
            if let Some(i) = mains.filter(|_| extra > 0) {
                have.swap_remove(i);
            }
            list.iter().map(|key| rules.named(key)).find(|k| match have.iter().position(|h| h == k) {
                Some(i) => {
                    have.swap_remove(i);
                    false
                }
                None => true,
            })
        };
        let Some(kind) = want else { return };
        let k = rules.kind(kind);
        // Before the first soldiers' house workers come first; the later ones wait for an army.
        let worth: u32 = m.army.iter().filter_map(|id| w.units.get(*id)).map(|u| cost(rules, u.kind)).sum();
        let built = m.houses.len() as u32;
        if kind != bed && (m.workers.len() + reefs(rules, m) < 8 || (built > 5 && worth < 60 * built && purse.0 < 500)) {
            return;
        }
        if coming(kind) > 0 && kind != bed || self.waits > w.tick || !w.has_all(self.id, &k.needs) {
            return;
        }
        if purse.0 >= k.salt && purse.1 >= k.glow {
            let place = self.place(w, rules, m, kind);
            let hand = m.workers.iter().filter(|id| {
                w.units.get(**id).is_some_and(|u| u.here() && matches!(u.order(), None | Some(Order::Harvest(_))) && u.harvest.load == 0)
            });
            if let Some(at) = place
                && let Some(id) = hand.min_by_key(|id| w.units.get(**id).map(|u| (!u.orders.is_empty(), u.at.dist2(at.middle()))))
            {
                out.push(order(w, self.id, vec![*id], Order::Build(kind, at)));
                self.waits = w.tick + secs(6);
            } else if place.is_none() {
                self.waits = w.tick + secs(10);
                return;
            }
        }
        // Put by, so that soldiers don't eat it.
        (purse.0, purse.1) = (purse.0 - k.salt, purse.1 - k.glow);
    }
    fn place(&self, w: &World, rules: &Rules, m: &Mine, kind: KindId) -> Option<Tile> {
        let k = rules.kind(kind);
        let size = k.size?;
        let may = |t: Tile| sg_base::may_build(w, rules, self.id, kind, t).is_ok();
        if k.on_vent {
            let mut vents: Vec<&Field> = w.fields.iter().map(|f| f.1).filter(|f| f.good == Good::Glow && f.left > 0).collect();
            vents.sort_by_key(|f| f.middle().dist2(m.main));
            return vents
                .into_iter()
                .filter(|f| m.houses.iter().any(|h| rules.kind(h.1).main && h.2.dist(f.middle()) < HOME))
                .map(|f| f.at)
                .find(|t| may(*t));
        }
        // One tile round it stays free, or the way out is walled up.
        let airy = |t: Tile| {
            footprint(t, (size.0 + 2, size.1 + 2))
                .all(|(x, y)| w.map.at(x, y).is_some_and(|t| !w.map[t].blocked && w.map[t].ground != Ground::Rock))
        };
        let ring = |middle: Pos, near: i32, far: i32| {
            let c = middle.tile();
            let mut all: Vec<(i32, Tile)> = (-far..=far)
                .flat_map(|y| (-far..=far).map(move |x| (x, y)))
                .filter(|(x, y)| x * x + y * y >= near * near)
                .filter_map(|(x, y)| Some((x * x + y * y, w.map.at(i32::from(c.x) + x, i32::from(c.y) + y)?)))
                .collect();
            all.sort_unstable();
            all.into_iter().map(|x| x.1)
        };
        if k.main {
            // The nearest salt that no main building of anybody stands at.
            let taken = |p: Pos| {
                m.houses.iter().any(|h| rules.kind(h.1).main && h.2.dist(p) < 12 * ONE)
                    || w.known.get(usize::from(self.id.0)).is_some_and(|n| n.remembered.iter().any(|r| r.at.dist(p) < 12 * ONE))
            };
            let mut salt: Vec<Pos> = w.fields.iter().filter(|(_, f)| f.good == Good::Salt && f.left > 0).map(|(_, f)| f.middle()).collect();
            salt.retain(|p| !taken(*p));
            let first = salt.iter().copied().min_by_key(|p| p.dist2(m.main))?;
            return ring(first, 3, 8).find(|t| may(*t));
        }
        let round = m.houses.iter().filter(|h| h.3 && (rules.kind(h.1).main || rules.kind(h.1).wets > 0)).map(|h| h.2);
        round.into_iter().find_map(|p| ring(p, 4, FAR).filter(|t| airy(*t)).find(|t| may(*t)))
    }

    fn make(&self, w: &World, rules: &Rules, m: &Mine, purse: &mut (i32, i32), out: &mut Vec<Command>) {
        let me = w.player(self.id);
        let worker = rules.worker_of(me.people);
        let gatherers = m.workers.len() + reefs(rules, m);
        // As many as the salt and the pumps can take, and some for the next base.
        let useful = sg_harvest::need(w, rules, self.id).iter().map(|n| (n.salt_most + n.glow_most) as usize).sum::<usize>() + 2;
        // Snails become reefs: without two free ones nobody builds.
        let hands = me.people == People::Brine && m.workers.len() + coming_workers(w, m, worker) < 2;
        let mut room = me.room - me.room_used;
        for (id, kind, _, _) in m.houses.iter().filter(|h| h.3) {
            let Some(u) = w.units.get(*id).filter(|u| !u.rig.packed) else { continue };
            // Knowledge: one thing at a time.
            if u.base.queue.is_empty()
                && let Some(up) = (0..rules.upgrades.len() as u16)
                    .map(UpgradeId)
                    .find(|x| rules.upgrades[usize::from(x.0)].at == *kind && sg_base::may_learn(w, rules, self.id, *x).is_ok())
            {
                let (salt, glow) = sg_base::price_of(w, rules, self.id, &Making::Upgrade(up));
                if purse.0 >= salt && purse.1 >= glow {
                    (purse.0, purse.1) = (purse.0 - salt, purse.1 - glow);
                    out.push(say(w, self.id, vec![*id], What::Learn(up)));
                    continue;
                }
            }
            if u.base.queue.len() + u.brine.eggs.len() >= if me.people == People::Brine || purse.0 > 400 { 4 } else { 2 } {
                continue;
            }
            let have = |k: KindId| m.army.iter().filter(|id| w.units.get(**id).is_some_and(|u| u.kind == k)).count() as u32;
            let choice = rules.made_by(*kind).filter(|k| rules.kind(*k).size.is_none() && sg_base::may_make(w, rules, self.id, *k).is_ok());
            // Whatever there is least of, by value: a bit of everything.
            let best = choice
                .filter(|k| *k != worker || hands || gatherers < useful.min(WORKERS))
                .min_by_key(|k| (!(hands && *k == worker), (have(*k) + 1) * cost(rules, *k), k.0));
            let Some(kind) = best else { continue };
            let k = rules.kind(kind);
            let need = k.room * i32::from(k.brood.max(1));
            // Workers are never too dear.
            let salt = if kind == worker { me.salt } else { purse.0 };
            if salt >= k.salt && purse.1.max(0) >= k.glow && room >= need {
                (purse.0, purse.1) = (purse.0 - k.salt, purse.1 - k.glow);
                room -= need;
                out.push(say(w, self.id, vec![*id], What::Make { kind, one: true }));
            }
        }
    }

    fn army(&mut self, w: &World, rules: &Rules, m: &Mine, out: &mut Vec<Command>) {
        let middle = Pos { x: i32::from(w.map.wide) * ONE / 2, y: i32::from(w.map.high) * ONE / 2 };
        let gate = m.main.toward(middle, 8 * ONE);
        let of = |id: &UnitId| w.units.get(*id);
        let worth: u32 = m.army.iter().filter_map(of).map(|u| cost(rules, u.kind)).sum();
        let idle: Vec<UnitId> =
            m.army.iter().copied().filter(|id| of(id).is_some_and(|u| u.orders.is_empty() && u.fight.target.is_none())).collect();
        // Shards at home become something better.
        if w.player(self.id).people == People::Vit && w.tick.is_multiple_of(secs(4)) {
            let home: Vec<UnitId> = idle.iter().copied().filter(|id| of(id).is_some_and(|u| u.at.dist(m.main) < HOME)).collect();
            let have = |k: KindId| m.army.iter().filter_map(of).filter(|u| u.kind == k).count() as u32;
            if let Some((kind, _)) = sg_vit::fusions(w, rules, &home).into_iter().min_by_key(|f| (have(f.0) * cost(rules, f.0), f.0)) {
                out.push(say(w, self.id, home, What::Fuse(kind)));
                return;
            }
        }
        for id in &idle {
            if of(id).is_some_and(|u| rules.kind(u.kind).crew)
                && let Some(x) = sg_rig::wreck_near(w, *id, 8 * ONE)
                && sg_rig::may_man(w, rules, *id, x).is_ok()
            {
                out.push(order(w, self.id, vec![*id], Order::Man(x)));
            }
        }
        let foes = || w.units.iter().filter(|(_, u)| w.enemies(self.id, u.player) && u.here() && w.sees(self.id, u));
        let danger = foes().find(|(_, u)| rules.kind(u.kind).size.is_none() && m.houses.iter().any(|h| h.2.dist(u.at) < HOME));
        if let Some((_, foe)) = danger {
            // Everybody, also those who are away, unless they are nearly there.
            let far = self.attack.is_some();
            let hands: Vec<UnitId> = m
                .army
                .iter()
                .copied()
                .filter(|id| of(id).is_some_and(|u| u.fight.target.is_none() && (!far || u.at.dist(m.main) < 2 * HOME)))
                .collect();
            if !hands.is_empty() {
                out.push(order(w, self.id, hands, Order::AttackMove(foe.at)));
            }
            return;
        }
        if let Some((goal, then)) = self.attack {
            if worth * 3 < then {
                self.attack = None;
                out.push(order(w, self.id, m.army.clone(), Order::Move(gate)));
                return;
            }
            let there = m.army.iter().filter(|id| of(id).is_some_and(|u| u.at.dist(goal) < 5 * ONE)).count() * 3 > m.army.len().max(1);
            let left = foes().any(|(_, u)| u.at.dist(goal) < 9 * ONE);
            if there && !left {
                self.empty.push(goal);
                self.attack = self.goal(w, rules, m).map(|g| (g, then));
            }
            if let Some((goal, _)) = self.attack.filter(|_| !idle.is_empty()) {
                out.push(order(w, self.id, idle, Order::AttackMove(goal)));
            }
            return;
        }
        if worth >= WAVE + MORE * self.waves || w.player(self.id).room_used > 160 {
            self.attack = self.goal(w, rules, m).map(|g| (g, worth));
            if let Some((goal, _)) = self.attack {
                self.waves += 1;
                out.push(order(w, self.id, m.army.clone(), Order::AttackMove(goal)));
            }
            return;
        }
        let stray: Vec<UnitId> = idle.into_iter().filter(|id| of(id).is_some_and(|u| u.at.dist(gate) > 9 * ONE)).collect();
        if !stray.is_empty() {
            out.push(order(w, self.id, stray, Order::AttackMove(gate)));
        }
    }
    /// The nearest house of an enemy that is remembered, else a place where they might live.
    fn goal(&mut self, w: &World, rules: &Rules, m: &Mine) -> Option<Pos> {
        let known = w.known.get(usize::from(self.id.0))?;
        let house =
            known.remembered.iter().filter(|r| w.enemies(self.id, r.player)).min_by_key(|r| (rules.kind(r.kind).main, r.at.dist2(m.main)));
        if let Some(r) = house {
            return Some(r.at);
        }
        let starts = w.map.starts.iter().map(|t| t.middle()).filter(|p| p.dist(m.main) > HOME);
        let salt = w.fields.iter().filter(|(_, f)| f.good == Good::Salt).map(|(_, f)| f.middle()).filter(|p| p.dist(m.main) > HOME);
        let next = starts.chain(salt).find(|p| self.empty.iter().all(|e| e.dist(*p) > 8 * ONE));
        if next.is_none() {
            // Once round the whole map: begin again.
            self.empty.clear();
        }
        next
    }
}
fn cost(rules: &Rules, kind: KindId) -> u32 {
    let (salt, glow) = price(rules, kind);
    if is_army(rules.kind(kind)) { (salt + glow).max(1) as u32 } else { 40 }
}
/// Workers that are paid for.
fn coming_workers(w: &World, m: &Mine, worker: KindId) -> usize {
    let of = |u: &Unit| {
        u.base.queue.iter().filter(|x| matches!(x, Making::Unit(k) if *k == worker)).count()
            + u.brine.eggs.iter().filter(|e| e.0 == worker).count()
    };
    m.houses.iter().filter_map(|h| w.units.get(h.0)).map(of).sum()
}
/// Reefs gather like workers.
fn reefs(rules: &Rules, m: &Mine) -> usize {
    m.houses.iter().filter(|h| rules.kind(h.1).key == "reef").count()
}
