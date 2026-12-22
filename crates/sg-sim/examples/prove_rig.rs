//! Does the running simulation keep what docs/ROSTER.md promises about the Rigfolk? One small world for each promise, all through `sg_sim::step`.
//! `cargo run -p sg-sim --example prove_rig [word]`: one line each; fails when one is broken.

use sg_contract::*;
use std::process::ExitCode;

const ME: PlayerId = PlayerId(0);
const FOE: PlayerId = PlayerId(1);
type Proof = Result<String, String>;

struct Lab {
    w: World,
    rules: Rules,
    log: Vec<(u32, Event)>,
}
fn tile(x: i32, y: i32) -> Pos {
    Pos { x: x * ONE / 10, y: y * ONE / 10 }
}
impl Lab {
    /// Flat ground, one house for each in a far corner, so that nobody is out.
    fn new() -> Lab {
        let rules = sg_rules::rules();
        let none = Vec::new();
        let mut w = sg_sim::duel::field(&rules, [&none, &none], 7, 0);
        w.level = "lab".into();
        for p in &mut w.players {
            (p.salt, p.glow) = (9000, 9000);
        }
        let mut lab = Lab { w, rules, log: Vec::new() };
        lab.house("bunkhouse", ME, 2, 2);
        lab.house("bunkhouse", FOE, 61, 41);
        lab
    }
    fn kind(&self, key: &str) -> KindId {
        self.rules.named(key)
    }
    /// In tenths of a tile.
    fn put(&mut self, key: &str, by: PlayerId, x: i32, y: i32) -> UnitId {
        let kind = self.kind(key);
        self.w.put(&self.rules, NewUnit { face: Pos { x: ONE, y: 0 }, ..NewUnit::of(kind, by, tile(x, y)) })
    }
    fn house(&mut self, key: &str, by: PlayerId, x: u8, y: u8) -> UnitId {
        let kind = self.kind(key);
        let size = self.rules.kind(kind).size.unwrap_or((1, 1));
        self.w.put(&self.rules, NewUnit::of(kind, by, middle_of(Tile::new(x, y), size)))
    }
    fn say(&mut self, by: PlayerId, units: &[UnitId], what: What) {
        let tick = self.w.tick + 1;
        self.w.queue.push(Command { tick, by, units: units.to_vec(), what });
    }
    fn order(&mut self, by: PlayerId, units: &[UnitId], order: Order) {
        self.say(by, units, What::Order { order, queue: false });
    }
    fn run(&mut self, tenths: u32) {
        self.until(tenths, |_| false);
    }
    /// How many tenths of a second until it is so.
    fn until(&mut self, tenths: u32, so: impl Fn(&Lab) -> bool) -> Option<u32> {
        let from = self.w.tick;
        while self.w.tick < from + tenths * HZ / 10 {
            for e in sg_sim::step(&mut self.w, &self.rules) {
                self.log.push((self.w.tick, e));
            }
            if so(self) {
                return Some((self.w.tick - from) * 10 / HZ);
            }
        }
        None
    }
    fn u(&self, id: UnitId) -> Option<&Unit> {
        self.w.units.get(id)
    }
    fn hp(&self, id: UnitId) -> i32 {
        self.u(id).map_or(0, |u| u.hp)
    }
    fn at(&self, id: UnitId) -> Pos {
        self.u(id).map(|u| u.at).unwrap_or_default()
    }
    fn much(&self, key: &str, by: PlayerId) -> usize {
        let kind = self.kind(key);
        self.w.units.iter().filter(|(_, u)| u.kind == kind && u.player == by && u.finished()).count()
    }
    fn heard(&self, so: impl Fn(&Event) -> bool) -> usize {
        self.log.iter().filter(|e| so(&e.1)).count()
    }
    fn hits_on(&self, id: UnitId) -> Vec<i32> {
        self.log
            .iter()
            .filter_map(|e| if let Event::Hit { on: Some(x), damage, .. } = &e.1 { (*x == id).then_some(*damage) } else { None })
            .collect()
    }
    /// Falls at the next tick by the hand of the other.
    fn fell(&mut self, id: UnitId) {
        let by = if self.u(id).is_some_and(|u| u.player == ME) { FOE } else { ME };
        self.w.asks.hurt.push(Hurt { who: id, by, by_unit: None, damage: 99_999, pure: true });
        self.run(1);
    }
    /// Stands there and does nothing.
    fn still(&mut self, id: UnitId) {
        if let Some(u) = self.w.units.get_mut(id) {
            u.fight.ready.iter_mut().for_each(|r| *r = u32::MAX);
            u.orders = vec![Order::Hold];
        }
    }
    fn salt(&mut self, x: u8, y: u8, left: i32) -> FieldId {
        let at = Tile::new(x, y);
        self.w.block(at.middle(), (1, 1), true);
        self.w.fields.add(Field { good: Good::Salt, at, left, full: left, used_by: None })
    }
    fn vent(&mut self, x: u8, y: u8) -> FieldId {
        self.w.fields.add(Field { good: Good::Glow, at: Tile::new(x, y), left: 5000, full: 5000, used_by: None })
    }
}
fn check(so: bool, told: String) -> Proof {
    if so { Ok(told) } else { Err(told) }
}

// ---------------------------------------------------------------- buildings

/// A Mule builds each of them where it is told to, and each makes what the roster says.
fn all_built(_: &str) -> Proof {
    let mut l = Lab::new();
    let mule = l.put("mule", ME, 100, 200);
    l.house("yard", ME, 8, 8);
    l.vent(20, 34);
    let mut told = Vec::new();
    let list = ["bunkhouse", "crewhall", "garage", "gluepump", "nailpost", "foundry", "slip", "airmast", "signal", "yard"];
    let places = [(14, 14), (20, 14), (26, 14), (20, 34), (14, 24), (20, 24), (27, 24), (34, 14), (34, 24), (42, 20)];
    let before = l.much("bunkhouse", ME);
    for (key, (x, y)) in list.iter().zip(places) {
        let kind = l.kind(key);
        let had = l.much(key, ME);
        l.order(ME, &[mule], Order::Build(kind, Tile::new(x, y)));
        let need = l.rules.kind(kind).time * 10 / HZ;
        match l.until(need + 300, |l| l.much(key, ME) > had) {
            Some(t) => told.push(format!("{key} {}s/{}s", t / 10, need / 10)),
            None => return Err(format!("no {key}: {:?}", l.log.iter().rev().find(|e| matches!(e.1, Event::Refused { .. })))),
        }
    }
    check(l.much("bunkhouse", ME) == before + 1, told.join(", "))
}
fn all_made(_: &str) -> Proof {
    let mut l = Lab::new();
    let places = [
        ("yard", 10, 10),
        ("crewhall", 20, 10),
        ("garage", 30, 10),
        ("slip", 40, 10),
        ("airmast", 50, 10),
        ("foundry", 10, 24),
        ("signal", 20, 24),
    ];
    let houses: Vec<UnitId> = places.iter().map(|(k, x, y)| l.house(k, ME, *x, *y)).collect();
    for x in 0..12 {
        l.house("bunkhouse", ME, 6 + 4 * x, 36);
    }
    let all = [
        "mule",
        "rivet",
        "torcher",
        "lookout",
        "bosun",
        "skipjack",
        "dozer",
        "hoist",
        "boxcar",
        "piledriver",
        "kettle",
        "landship",
        "gull",
        "dredger",
    ];
    for key in all {
        let kind = l.kind(key);
        l.say(ME, &houses, What::Make { kind, one: true });
        l.run(1);
    }
    l.run(2200);
    let missing: Vec<&str> = all.into_iter().filter(|k| l.much(k, ME) == 0).collect();
    check(missing.is_empty(), format!("14 kinds; missing {missing:?}, refused {}", l.heard(|e| matches!(e, Event::Refused { .. }))))
}
fn all_learnt(_: &str) -> Proof {
    let mut l = Lab::new();
    let f = l.house("foundry", ME, 20, 20);
    for (k, x) in [("airmast", 10), ("garage", 30), ("slip", 40)] {
        l.house(k, ME, x, 10);
    }
    let all: Vec<(UpgradeId, u8, &str)> = l
        .rules
        .upgrades
        .iter()
        .enumerate()
        .filter(|(_, u)| u.people == People::Rig)
        .map(|(i, u)| (UpgradeId(i as u16), u.levels, u.key))
        .collect();
    let mut told = Vec::new();
    for (id, levels, key) in all {
        for level in 1..=levels {
            l.say(ME, &[f], What::Learn(id));
            if l.until(4000, |l| l.w.player(ME).level(id) == level).is_none() {
                return Err(format!("{key} {level} is not learnt"));
            }
        }
        told.push(format!("{key} {levels}"));
    }
    Ok(told.join(", "))
}
/// Folds up, drives, unfolds; and with greased hinges in half the time.
fn drives(key: &str) -> Proof {
    let mut l = Lab::new();
    let id = l.house(key, ME, 20, 20);
    let kind = l.kind(key);
    let from = l.at(id);
    l.order(ME, &[id], Order::Build(kind, Tile::new(32, 20)));
    let packed = l.until(100, |l| l.u(id).is_some_and(|u| u.rig.packed));
    let there = l.until(900, |l| l.u(id).is_some_and(|u| !u.rig.packed && u.rig.folding.is_none()));
    let far = l.at(id).dist(from) / ONE;
    let free = !l.w.map[Tile::new(20, 20)].blocked && l.w.map[Tile::new(32, 20)].blocked;
    check(
        there.is_some() && far == 12 && free,
        format!("packs in {packed:?}, stands after {there:?} tenths, {far} tiles on, ground free {free}"),
    )
}
fn greased(_: &str) -> Proof {
    let mut l = Lab::new();
    let id = l.house("garage", ME, 20, 20);
    let up = l.rules.upgrade("greased_hinges").ok_or("no such upgrade")?;
    l.w.player_mut(ME).learnt[usize::from(up.0)] = 1;
    l.order(ME, &[id], Order::Cast(Ability::Pack, Target::None));
    let t = l.until(100, |l| l.u(id).is_some_and(|u| u.rig.packed));
    check(t.is_some_and(|t| t <= 22), format!("packs in {t:?} tenths"))
}
/// The gun on wheels is silent, hit harder, and shoots again when it stands.
fn packed_is_weak(_: &str) -> Proof {
    let mut l = Lab::new();
    let post = l.house("nailpost", ME, 20, 20);
    let foe = l.put("dozer", FOE, 245, 205);
    l.still(foe);
    l.run(30);
    let shot = l.hits_on(foe).len();
    l.order(ME, &[post], Order::Cast(Ability::Pack, Target::None));
    l.run(60);
    let before = l.hits_on(foe).len();
    l.run(30);
    let silent = l.hits_on(foe).len() == before;
    let hp = l.hp(post);
    l.w.asks.hurt.push(Hurt { who: post, by: FOE, by_unit: None, damage: 60, pure: true });
    l.run(1);
    let lost = hp - l.hp(post);
    check(shot > 0 && silent && lost == 80, format!("{shot} hits standing, silent packed {silent}, 60 damage takes {lost}"))
}
fn overtime_house(_: &str) -> Proof {
    let time = |on: bool| {
        let mut l = Lab::new();
        let hall = l.house("garage", ME, 20, 20);
        l.house("yard", ME, 10, 30);
        let kind = l.kind("dozer");
        l.say(ME, &[hall], What::Make { kind, one: true });
        if on {
            l.say(ME, &[hall], What::Overtime);
        }
        let t = l.until(400, |l| l.much("dozer", ME) > 0);
        (t.unwrap_or(9999), l.hp(hall))
    };
    let ((slow, whole), (fast, worn)) = (time(false), time(true));
    let loss = (whole - worn) * 1000 / whole / (fast as i32 / 10).max(1);
    check(fast * 2 <= slow + 6 && worn < whole, format!("Dozer {slow} -> {fast} tenths, wears {}.{} % a second", loss / 10, loss % 10))
}
fn overtime_pump(_: &str) -> Proof {
    let gain = |on: bool| {
        let mut l = Lab::new();
        let vent = l.vent(20, 12);
        l.house("yard", ME, 12, 12);
        let pump = l.house("gluepump", ME, 20, 12);
        let mules: Vec<UnitId> = (0..3).map(|i| l.put("mule", ME, 160, 100 + 10 * i)).collect();
        l.run(1);
        l.order(ME, &mules, Order::Harvest(vent));
        if on {
            l.say(ME, &[pump], What::Overtime);
        }
        l.run(600);
        l.w.player(ME).glow - 9000
    };
    let (slow, fast) = (gain(false), gain(true));
    check(slow > 100 && fast > slow, format!("three Mules bring {slow} Glow a minute, with Overtime {fast}"))
}
fn sees_hidden(_: &str) -> Proof {
    let seen = |signal: bool| {
        let mut l = Lab::new();
        let foe = l.put("lookout", FOE, 300, 200);
        l.still(foe);
        l.put("mule", ME, 260, 200);
        if signal {
            l.house("signal", ME, 22, 20);
        }
        l.run(50);
        l.u(foe).is_some_and(|u| l.w.sees(ME, u))
    };
    let (without, with) = (seen(false), seen(true));
    check(!without && with, format!("a still Lookout 4 tiles off is seen: {without}, with a Signal Wagon {with}"))
}

// ---------------------------------------------------------------- workers and wrecks

fn harvests(_: &str) -> Proof {
    let mut l = Lab::new();
    l.house("yard", ME, 12, 20);
    for i in 0..4 {
        l.salt(18, 18 + i, 900);
    }
    for i in 0..8 {
        l.put("mule", ME, 150, 170 + 8 * i);
    }
    l.run(600);
    let got = l.w.player(ME).salt - 9000;
    check(got > 350, format!("8 new Mules find 4 crystals themselves: {got} salt in the first minute"))
}
/// Scrap from every wreck of anybody.
fn scraps(_: &str) -> Proof {
    let mut l = Lab::new();
    l.house("yard", ME, 12, 20);
    let foe = l.put("dozer", FOE, 220, 200);
    let mules = [l.put("mule", ME, 190, 190), l.put("mule", ME, 190, 210)];
    l.fell(foe);
    // Its crew would shoot at them.
    let rivet = l.kind("rivet");
    l.w.units.retain(|_, u| u.kind != rivet);
    let Some((wreck, x)) = l.w.wrecks.iter().next().map(|(i, x)| (i, x.salt)) else { return Err("no wreck".into()) };
    l.order(ME, &mules, Order::Scrap(wreck));
    let t = l.until(550, |l| l.w.player(ME).salt >= 9000 + x);
    check(t.is_some(), format!("{x} salt of an enemy Dozer brought home by two Mules in {t:?} tenths, got {}", l.w.player(ME).salt - 9000))
}
/// Every machine leaves a wreck and its crew; the crew starts it again by itself when it is quiet.
fn comes_back(key: &str) -> Proof {
    let mut l = Lab::new();
    let id = l.put(key, ME, 200, 200);
    let kind = l.kind(key);
    let crew = usize::from(l.rules.kind(kind).crewed_by);
    l.fell(id);
    let (out, wrecks) = (l.much("rivet", ME), l.w.wrecks.iter().count());
    let t = l.until(300, |l| l.much(key, ME) == 1);
    let left = l.much("rivet", ME);
    let hp = l.w.units.iter().find(|(_, u)| u.kind == kind).map_or(0, |(_, u)| u.hp * 100 / l.rules.most_hp(u));
    let back = if crew > 0 { t.is_some() && left == crew - 1 } else { t.is_none() };
    check(
        out == crew && wrecks == 1 && back,
        format!("{wrecks} wreck, {out}/{crew} climb out, runs again after {t:?} tenths with {hp} %, {left} left over"),
    )
}
/// Also of an enemy, by every sort of crew.
fn mans(key: &str) -> Proof {
    let mut l = Lab::new();
    let foe = l.put("dozer", FOE, 200, 200);
    let one = l.put(key, ME, 230, 200);
    l.still(one);
    l.fell(foe);
    // Its own crew would shoot back.
    let rivet = l.kind("rivet");
    l.w.units.retain(|_, u| u.kind != rivet || u.player == ME);
    let Some(wreck) = l.w.wrecks.ids().first().copied() else { return Err("no wreck".into()) };
    l.order(ME, &[one], Order::Man(wreck));
    let t = l.until(200, |l| l.much("dozer", ME) == 1);
    check(t.is_some() && l.u(one).is_none(), format!("enemy Dozer runs for us after {t:?} tenths"))
}
fn house_from_wreck(_: &str) -> Proof {
    let mut l = Lab::new();
    let id = l.house("garage", ME, 20, 20);
    let one = l.put("rivet", ME, 240, 200);
    l.fell(id);
    let Some(wreck) = l.w.wrecks.ids().first().copied() else { return Err("no wreck".into()) };
    l.order(ME, &[one], Order::Man(wreck));
    let t = l.until(300, |l| l.much("garage", ME) == 1);
    let kind = l.kind("garage");
    let Some(id) = l.w.units.iter().find(|(_, u)| u.kind == kind).map(|r| r.0) else { return Err("doesn't come back".into()) };
    l.order(ME, &[id], Order::Cast(Ability::Pack, Target::None));
    let stands = l.until(300, |l| l.u(id).is_some_and(|u| !u.rig.packed && u.rig.folding.is_none()));
    check(stands.is_some(), format!("fallen Garage is on its wheels after {t:?} tenths and stands {stands:?} later"))
}
fn mends(key: &str) -> Proof {
    let mut l = Lab::new();
    let id = l.put(key, ME, 200, 200);
    let hurt = l.put("dozer", ME, 220, 200);
    l.w.units.get_mut(hurt).ok_or("no Dozer")?.hp = 100;
    if key == "mule" {
        l.order(ME, &[id], Order::Mend(hurt));
    }
    l.run(100);
    let (hp, paid) = (l.hp(hurt), 9000 - l.w.player(ME).salt);
    check(hp > 150 && paid > 0, format!("100 -> {hp} health in 10 s for {paid} salt{}", if key == "mule" { "" } else { ", unasked" }))
}
fn tows(_: &str) -> Proof {
    let mut l = Lab::new();
    let yard = l.house("yard", ME, 12, 20);
    let foe = l.put("skipjack", FOE, 350, 200);
    let hoist = l.put("hoist", ME, 380, 200);
    l.still(hoist);
    l.fell(foe);
    let rivet = l.kind("rivet");
    l.w.units.retain(|_, u| u.kind != rivet);
    let Some((wreck, at)) = l.w.wrecks.iter().next().map(|(i, x)| (i, x.at)) else { return Err("no wreck".into()) };
    let was = at.dist(l.at(yard)) / ONE;
    l.order(ME, &[hoist], Order::Move(at));
    l.run(250);
    let now = l.w.wrecks.get(wreck).map_or(99, |x| x.at.dist(l.at(yard)) / ONE);
    check(now < 8, format!("the wreck is {was} tiles from the Yard, after 25 s {now}"))
}

// ---------------------------------------------------------------- weapons

/// All hits on one that stands there.
fn strikes(l: &mut Lab, id: UnitId, foe: UnitId, tenths: u32) -> Vec<i32> {
    l.run(3);
    l.order(ME, &[id], Order::Attack(foe));
    l.run(tenths);
    l.hits_on(foe)
}
/// Each weapon does its table damage to what it is made for, from its table reach.
fn weapon(what: &str) -> Proof {
    let (key, foe) = what.split_once('>').ok_or("?")?;
    let mut l = Lab::new();
    let id = l.put(key, ME, 200, 200);
    let foe = l.put(foe, FOE, 270, 200);
    l.still(foe);
    let hits = strikes(&mut l, id, foe, 120);
    let gap = l.u(id).zip(l.u(foe)).map_or(0, |(a, b)| l.w.gap(&l.rules, a, b)) * 10 / ONE;
    check(
        !hits.is_empty(),
        format!("{} hits in 12 s of {:?}, from {}.{} tiles", hits.len(), hits.first().copied().unwrap_or(0), gap / 10, gap % 10),
    )
}
/// Can't touch that one at all.
fn cannot(what: &str) -> Proof {
    let (key, foe) = what.split_once('>').ok_or("?")?;
    let mut l = Lab::new();
    let id = l.put(key, ME, 200, 200);
    let foe = l.put(foe, FOE, 225, 200);
    l.still(foe);
    l.order(ME, &[id], Order::AttackMove(tile(230, 200)));
    l.run(80);
    check(l.hits_on(foe).is_empty(), format!("{} hits", l.hits_on(foe).len()))
}
fn cone(_: &str) -> Proof {
    let mut l = Lab::new();
    let id = l.put("torcher", ME, 200, 200);
    let foes: Vec<UnitId> = (0..4).map(|i| l.put("snapper", FOE, 222 + (i % 2) * 6, 197 + (i / 2) * 6)).collect();
    foes.iter().for_each(|f| l.still(*f));
    l.order(ME, &[id], Order::Attack(foes[0]));
    l.run(40);
    let hurt = foes.iter().filter(|f| !l.hits_on(**f).is_empty()).count();
    let burning = foes.iter().filter(|f| l.u(**f).is_none_or(|u| u.has(Affliction::Burning, l.w.tick))).count();
    check(hurt >= 3 && burning >= 3, format!("{hurt} of 4 in a crowd are hit, {burning} burn"))
}
fn hides(_: &str) -> Proof {
    let mut l = Lab::new();
    let id = l.put("lookout", ME, 200, 200);
    let foe = l.put("mule", FOE, 230, 200);
    l.still(foe);
    l.w.units.get_mut(id).ok_or("?")?.fight.ready = vec![u32::MAX];
    let t = l.until(80, |l| l.u(id).is_some_and(|u| !l.w.sees(FOE, u)));
    l.order(ME, &[id], Order::Move(tile(200, 240)));
    l.run(5);
    let again = l.u(id).is_some_and(|u| l.w.sees(FOE, u));
    check(
        t.is_some_and(|t| (28..40).contains(&t)) && again,
        format!("gone from sight after {t:?} tenths, seen again when she walks: {again}"),
    )
}
fn shovel(_: &str) -> Proof {
    let hit = |face: i32| {
        let mut l = Lab::new();
        let d = l.put("dozer", ME, 200, 200);
        l.still(d);
        l.w.units.get_mut(d).map(|u| u.face = Pos { x: face, y: 0 });
        let foe = l.put("lookout", FOE, 260, 200);
        l.order(FOE, &[foe], Order::Attack(d));
        l.run(30);
        l.hits_on(d).first().copied().unwrap_or(0)
    };
    let (front, back) = (hit(ONE), hit(-ONE));
    check(front > 0 && front * 4 < back * 3, format!("a harpoon does {front} from the front, {back} from behind"))
}
/// "Rams": what it strikes is pushed.
fn rams(_: &str) -> Proof {
    let mut l = Lab::new();
    let d = l.put("dozer", ME, 200, 200);
    let foe = l.put("snapper", FOE, 230, 200);
    l.still(foe);
    l.run(3);
    let from = l.at(foe);
    l.order(ME, &[d], Order::Attack(foe));
    l.until(80, |l| !l.hits_on(foe).is_empty());
    l.run(6);
    let far = l.at(foe).dist(from) * 10 / ONE;
    check(far >= 5, format!("pushed {}.{} tiles by the first blow", far / 10, far % 10))
}
fn hooks(_: &str) -> Proof {
    let pull = |learnt: bool, x: i32| {
        let mut l = Lab::new();
        let up = l.rules.upgrade("long_cables").map_or(0, |u| usize::from(u.0));
        l.w.player_mut(ME).learnt[up] = learnt.into();
        let h = l.put("hoist", ME, 200, 200);
        let foe = l.put("snapper", FOE, x, 200);
        l.still(foe);
        // Somebody must see it: the Hoist itself sees only nine tiles far.
        l.put("mule", ME, x, 240);
        l.run(3);
        l.order(ME, &[h], Order::Cast(Ability::Hook, Target::Unit(foe)));
        let t = l.until(60, |l| l.heard(|e| matches!(e, Event::Cast { ability: Ability::Hook, .. })) > 0);
        l.run(15);
        (t.unwrap_or(999), l.at(h).dist(tile(200, 200)) * 10 / ONE, l.at(h).dist(l.at(foe)) * 10 / ONE)
    };
    let (near, far, long) = (pull(false, 270), pull(false, 300), pull(true, 300));
    check(
        near.2 < 20 && near.1 < 2 && far.1 > 10 && long.1 < 5,
        format!("(tenths until thrown, driven, distance after): 7 tiles {near:?}, 10 tiles {far:?}, with long cables {long:?}"),
    )
}
fn sets(_: &str) -> Proof {
    let mut l = Lab::new();
    let p = l.put("piledriver", ME, 200, 200);
    l.put("mule", ME, 290, 170);
    let foe = l.house("crewhall", FOE, 31, 20);
    l.run(50);
    let unset = l.hits_on(foe).len();
    l.order(ME, &[p], Order::Cast(Ability::Set, Target::None));
    let t = l.until(60, |l| l.u(p).is_some_and(|u| u.set));
    l.run(200);
    let hits = l.hits_on(foe);
    let gap = l.u(p).zip(l.u(foe)).map_or(0, |(a, b)| l.w.gap(&l.rules, a, b)) * 10 / ONE;
    l.order(ME, &[p], Order::Move(tile(160, 200)));
    l.run(60);
    let gone = l.at(p).dist(tile(200, 200)) / ONE;
    check(
        !hits.is_empty() && gone >= 3,
        format!(
            "{unset} hits on wheels; legs down in {t:?} tenths: {} hits of {:?} from {gap} tenths of a tile; sent away it drove {gone} tiles",
            hits.len(),
            hits.first()
        ),
    )
}
/// In a fight nobody gives orders in, it puts its legs down when it has attack orders.
fn sets_by_order(_: &str) -> Proof {
    let mut l = Lab::new();
    let p = l.put("piledriver", ME, 200, 200);
    l.put("mule", ME, 330, 170);
    let foe = l.house("crewhall", FOE, 36, 20);
    l.run(5);
    l.order(ME, &[p], Order::Attack(foe));
    let t = l.until(300, |l| !l.hits_on(foe).is_empty());
    check(t.is_some(), format!("told to attack a house 16 tiles off: drives, sets, first hit after {t:?} tenths"))
}
fn taller(_: &str) -> Proof {
    let l = Lab::new();
    let up = l.rules.upgrade("taller_tower").ok_or("none")?;
    let k = l.kind("piledriver");
    let unit = Unit { kind: k, ..Unit::default() };
    let mut p = Player { learnt: vec![0; l.rules.upgrades.len()], ..Player::default() };
    let gun = &l.rules.kind(k).weapons[0];
    let before = l.rules.reach_of(&unit, &p, gun);
    p.learnt[usize::from(up.0)] = 1;
    let after = l.rules.reach_of(&unit, &p, gun);
    check(after > before, format!("reach {} -> {} hundredths", before * 100 / ONE, after * 100 / ONE))
}
fn hatches(_: &str) -> Proof {
    let mut l = Lab::new();
    let b = l.put("boxcar", ME, 200, 200);
    let men: Vec<UnitId> = (0..9).map(|i| l.put("rivet", ME, 180 - 6 * (i % 3), 190 + 8 * (i / 3))).collect();
    l.order(ME, &men, Order::Board(b));
    l.run(80);
    let inside = l.u(b).map_or(0, |u| u.cargo.len());
    let foe = l.house("crewhall", FOE, 30, 20);
    l.order(ME, &[b], Order::AttackMove(tile(290, 200)));
    l.run(80);
    let hits = l.hits_on(foe).len();
    l.order(ME, &[b], Order::Unload(tile(230, 230)));
    l.run(120);
    let out = l.u(b).map_or(99, |u| u.cargo.len());
    check(
        inside == 8 && hits > 10 && out == 0,
        format!("{inside} of 9 get in, {hits} hits out of the hatches in 8 s, {out} left inside after unloading"),
    )
}
fn carrier_falls(_: &str) -> Proof {
    let mut l = Lab::new();
    let b = l.put("boxcar", ME, 200, 200);
    let men: Vec<UnitId> = (0..8).map(|i| l.put("rivet", ME, 180 - 6 * (i % 3), 190 + 8 * (i / 3))).collect();
    l.order(ME, &men, Order::Board(b));
    l.run(80);
    l.fell(b);
    l.run(5);
    let n = l.much("rivet", ME);
    check(n == 9, format!("{n} Rivets stand beside the wreck: eight friends and the driver"))
}
fn climbs(_: &str) -> Proof {
    let go = |key: &str| {
        let mut l = Lab::new();
        for t in l.w.map.tiles().collect::<Vec<_>>() {
            l.w.map[t].level = u8::from(t.x >= 24);
        }
        l.w.map.changes += 1;
        let id = l.put(key, ME, 200, 200);
        l.order(ME, &[id], Order::Move(tile(290, 200)));
        l.run(100);
        l.at(id).x / ONE
    };
    let (kettle, dozer) = (go("kettle"), go("dozer"));
    check(kettle >= 28 && dozer < 24, format!("up a cliff at 24: Kettle gets to {kettle}, Dozer to {dozer}"))
}
fn flak(_: &str) -> Proof {
    let mut l = Lab::new();
    let k = l.put("kettle", ME, 200, 200);
    let foes: Vec<UnitId> = (0..3).map(|i| l.put("gull", FOE, 250 + 5 * i, 200)).collect();
    foes.iter().for_each(|f| l.still(*f));
    l.order(ME, &[k], Order::Attack(foes[1]));
    l.run(20);
    let hurt = foes.iter().filter(|f| !l.hits_on(**f).is_empty()).count();
    check(hurt >= 2, format!("one salvo hits {hurt} of 3 Gulls close together"))
}
fn shouts(_: &str) -> Proof {
    let run = |on: bool| {
        let mut l = Lab::new();
        let b = l.put("bosun", ME, 200, 200);
        let r = l.put("rivet", ME, 210, 200);
        let foe = l.house("foundry", FOE, 26, 20);
        l.run(2);
        if on {
            l.order(ME, &[b], Order::Cast(Ability::Overtime, Target::None));
        }
        l.order(ME, &[r], Order::Attack(foe));
        l.run(100);
        let shots = l.log.iter().filter(|e| matches!(e.1, Event::Shot { unit, .. } if unit == r)).count();
        let hurry = l.u(r).is_some_and(|u| u.has(Affliction::Overtime, l.w.tick));
        (shots, l.hp(r), hurry)
    };
    let (slow, fast) = (run(false), run(true));
    check(
        fast.0 * 10 >= slow.0 * 17 && fast.1 < slow.1,
        format!("a Rivet shoots {} times in 10 s, with Overtime {}, and is worn {} -> {}", slow.0, fast.0, slow.1, fast.1),
    )
}
fn flares(_: &str) -> Proof {
    let mut l = Lab::new();
    let b = l.put("bosun", ME, 200, 200);
    let foe = l.put("lookout", FOE, 340, 200);
    l.still(foe);
    l.run(40);
    let before = l.u(foe).is_some_and(|u| l.w.sees(ME, u));
    l.order(ME, &[b], Order::Cast(Ability::Flare, Target::Place(tile(340, 210))));
    l.run(15);
    let lit = l.u(foe).is_some_and(|u| l.w.sees(ME, u));
    l.run(150);
    let after = l.u(foe).is_some_and(|u| l.w.sees(ME, u));
    check(
        !before && lit && !after,
        format!("a hidden Lookout 14 tiles off is seen before {before}, under the light {lit}, afterwards {after}"),
    )
}
fn turrets(_: &str) -> Proof {
    let mut l = Lab::new();
    let b = l.put("landship", ME, 200, 200);
    let foes = [l.put("bulwark", FOE, 260, 200), l.put("bulwark", FOE, 240, 230), l.put("bulwark", FOE, 240, 170)];
    foes.iter().for_each(|f| l.still(*f));
    l.order(ME, &[b], Order::Hold);
    l.run(60);
    let shots = |s: ShotKind| l.log.iter().filter(|e| matches!(e.1, Event::Shot { unit, shot, .. } if unit == b && shot == s)).count();
    let (pile, nail) = (shots(ShotKind::Pile), shots(ShotKind::Nail));
    check(pile >= 1 && nail >= 12, format!("in 6 s the large gun shoots {pile} times, the two small ones {nail}"))
}
fn levels(what: &str) -> Proof {
    let (up, key) = what.split_once('>').ok_or("?")?;
    let hit = |level: u8| {
        let mut l = Lab::new();
        let id = l.rules.upgrade(up).map_or(0, |u| usize::from(u.0));
        let mine = key != "spare" && key != "canvas";
        l.w.player_mut(ME).learnt[id] = level;
        let (a, b) = match key {
            "spare" => ("lookout", "dozer"),
            "canvas" => ("kettle", "gull"),
            k => (k, "dozer"),
        };
        let (by, of) = if mine { (ME, FOE) } else { (FOE, ME) };
        let a = l.put(a, by, 200, 200);
        let b = l.put(b, of, 225, 200);
        l.still(b);
        l.order(by, &[a], Order::Attack(b));
        l.until(60, |l| !l.hits_on(b).is_empty());
        l.hits_on(b).first().copied().unwrap_or(0)
    };
    let (none, all) = (hit(0), hit(3));
    let good = if matches!(key, "spare" | "canvas") { all < none } else { all > none };
    check(none > 0 && good, format!("a hit does {none}, with three levels {all}"))
}

type Test = (&'static str, fn(&str) -> Proof, &'static str);
#[rustfmt::skip]
const ALL: &[Test] = &[
    ("Mules build all ten buildings", all_built, ""), ("all fourteen units are made", all_made, ""), ("all upgrades are learnt", all_learnt, ""),
    ("drives: yard", drives, "yard"), ("drives: bunkhouse", drives, "bunkhouse"), ("drives: crewhall", drives, "crewhall"), ("drives: garage", drives, "garage"),
    ("drives: nailpost", drives, "nailpost"), ("drives: foundry", drives, "foundry"), ("drives: slip", drives, "slip"), ("drives: airmast", drives, "airmast"),
    ("drives: signal", drives, "signal"), ("greased hinges", greased, ""), ("packed is weak and silent", packed_is_weak, ""),
    ("Overtime of a hall", overtime_house, ""), ("Overtime of a pump", overtime_pump, ""), ("Signal Wagon sees hidden ones", sees_hidden, ""),
    ("Mules carry salt", harvests, ""), ("scrap from wrecks of anybody", scraps, ""),
    ("comes back: skipjack", comes_back, "skipjack"), ("comes back: dozer", comes_back, "dozer"), ("comes back: hoist", comes_back, "hoist"),
    ("comes back: piledriver", comes_back, "piledriver"), ("comes back: boxcar", comes_back, "boxcar"), ("comes back: kettle", comes_back, "kettle"),
    ("comes back: gull", comes_back, "gull"), ("comes back: dredger", comes_back, "dredger"), ("comes back: landship", comes_back, "landship"),
    ("a Mule leaves only a wreck", comes_back, "mule"),
    ("starts an enemy wreck: rivet", mans, "rivet"), ("starts an enemy wreck: torcher", mans, "torcher"), ("starts an enemy wreck: lookout", mans, "lookout"),
    ("starts an enemy wreck: bosun", mans, "bosun"), ("a building comes back", house_from_wreck, ""),
    ("mends: torcher", mends, "torcher"), ("mends: hoist", mends, "hoist"), ("mends: mule", mends, "mule"), ("Hoist tows wrecks home", tows, ""),
    ("weapon: mule", weapon, "mule>snapper"), ("weapon: rivet", weapon, "rivet>snapper"), ("weapon: rivet, air", weapon, "rivet>manta"),
    ("weapon: torcher", weapon, "torcher>bulwark"), ("weapon: lookout", weapon, "lookout>bulwark"), ("weapon: lookout, air", weapon, "lookout>manta"),
    ("weapon: skipjack", weapon, "skipjack>snapper"), ("weapon: dozer", weapon, "dozer>bulwark"), ("weapon: hoist", weapon, "hoist>bulwark"),
    ("weapon: kettle", weapon, "kettle>bulwark"), ("weapon: kettle, air", weapon, "kettle>manta"), ("weapon: gull", weapon, "gull>bulwark"),
    ("weapon: gull, air", weapon, "gull>manta"), ("weapon: dredger", weapon, "dredger>bulwark"), ("weapon: bosun", weapon, "bosun>bulwark"),
    ("weapon: landship", weapon, "landship>leviathan"),
    ("never at flyers: skipjack", cannot, "skipjack>gull"), ("never at flyers: dredger", cannot, "dredger>gull"), ("never at flyers: torcher", cannot, "torcher>gull"),
    ("Torcher burns a crowd", cone, ""), ("Lookout hides", hides, ""), ("Dozer's shovel", shovel, ""), ("Dozer rams", rams, ""), ("Hoist hooks, long cables", hooks, ""),
    ("Piledriver sets", sets, ""), ("Piledriver by one order", sets_by_order, ""), ("taller tower", taller, ""), ("Boxcar", hatches, ""), ("Boxcar falls", carrier_falls, ""),
    ("Kettle climbs", climbs, ""), ("Kettle's flak bursts", flak, ""), ("Bosun: Overtime", shouts, ""), ("Bosun: Flare", flares, ""), ("Old Bertha's turrets", turrets, ""),
    ("longer nails", levels, "longer_nails>rivet"), ("spare plates", levels, "spare_plates>spare"), ("heavier scrap", levels, "heavier_scrap>gull"),
    ("double canvas", levels, "double_canvas>canvas"),
];

fn main() -> ExitCode {
    let word = std::env::args().nth(1).unwrap_or_default();
    let mut bad = 0;
    for (name, test, with) in ALL.iter().filter(|t| t.0.contains(&word)) {
        match test(with) {
            Ok(told) => println!("works    {name}: {told}"),
            Err(why) => {
                bad += 1;
                println!("BROKEN   {name}: {why}");
            }
        }
    }
    println!("{bad} broken");
    if bad == 0 { ExitCode::SUCCESS } else { ExitCode::from(1) }
}
