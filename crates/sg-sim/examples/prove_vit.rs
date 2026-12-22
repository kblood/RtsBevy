//! Does the Vitrine do what docs/ROSTER.md promises? Small worlds, each run through the whole of `sg_sim::step`.
//! `cargo run -p sg-sim --example prove_vit [word]`: only those whose name holds the word. Fails when a promise is broken.

#[path = "prove_vit/spells.rs"]
mod spells;

use sg_contract::*;
use spells::*;
use std::process::ExitCode;

const ME: PlayerId = PlayerId(0);
const FOE: PlayerId = PlayerId(1);
const FUSED: [&str; 7] = ["pyre", "sunlance", "bastion", "flare", "viridian", "amaranth", "aurora"];
const HALLS: [&str; 4] = ["kiln", "crucible", "atelier", "basilica"];

/// Flat ground of 60 x 60 tiles, high tide never, nobody wins.
struct G {
    w: World,
    r: Rules,
    seen: Vec<Event>,
}
fn at(x: i32, y: i32) -> Pos {
    Pos { x: x * ONE / 10, y: y * ONE / 10 }
}
impl G {
    fn new() -> G {
        let r = sg_rules::rules();
        let side = |people, team| Player { people, team, focus: Focus::Edge, learnt: vec![0; r.upgrades.len()], ..Player::default() };
        let players = vec![side(People::Vit, 0), side(People::Rig, 1)];
        let mut w = World { seed: 5, map: Map::new(60, 60), level: "showcase".into(), players, ..World::default() };
        w.tide.turns = u32::MAX;
        w.map.starts = vec![Tile::new(10, 10), Tile::new(50, 50)];
        (w.players[0].salt, w.players[0].glow) = (9000, 9000);
        G { w, r, seen: Vec::new() }
    }
    /// With everything that opens fusing, in the far corner.
    fn open() -> G {
        let mut g = G::new();
        g.halls();
        g
    }
    fn halls(&mut self) {
        for (i, k) in ["greatlens"].iter().chain(&HALLS).enumerate() {
            self.add(k, ME, at(500, 60 + 60 * i as i32));
        }
        for i in 0..6 {
            self.add("heliostat", ME, at(560, 50 + 40 * i));
        }
    }
    fn add(&mut self, key: &str, by: PlayerId, p: Pos) -> UnitId {
        let kind = self.r.named(key);
        let size = self.r.kind(kind).size;
        let p = size.map_or(p, |s| middle_of(p.tile(), s));
        self.w.put(&self.r, NewUnit::of(kind, by, p))
    }
    /// One that stands and does nothing: without a weapon ready for a long time.
    fn dummy(&mut self, key: &str, p: Pos) -> UnitId {
        let id = self.add(key, FOE, p);
        let u = self.w.units.get_mut(id).unwrap();
        (u.fight.ready, u.orders) = (vec![u32::MAX / 2; u.fight.ready.len()], vec![Order::Hold]);
        id
    }
    fn say(&mut self, by: PlayerId, units: &[UnitId], what: What) {
        self.w.queue.push(Command { tick: self.w.tick + 1, by, units: units.to_vec(), what });
    }
    fn tell(&mut self, units: &[UnitId], order: Order) {
        self.say(ME, units, What::Order { order, queue: false });
    }
    fn run(&mut self, ticks: u32) {
        for _ in 0..ticks {
            let e = sg_sim::step(&mut self.w, &self.r);
            self.seen.extend(e);
        }
    }
    fn get(&self, id: UnitId) -> Option<&Unit> {
        self.w.units.get(id)
    }
    fn life(&self, id: UnitId) -> i32 {
        self.get(id).map_or(0, |u| u.hp + u.shield)
    }
    fn full(&self, key: &str) -> i32 {
        let k = self.r.kind(self.r.named(key));
        k.hp + k.shield
    }
    fn of(&self, key: &str) -> Vec<UnitId> {
        let kind = self.r.named(key);
        self.w.units.iter().filter(|(_, u)| u.kind == kind && u.gone.is_none()).map(|r| r.0).collect()
    }
    fn count(&self, f: impl Fn(&Event) -> bool) -> usize {
        self.seen.iter().filter(|e| f(e)).count()
    }
    fn learn(&mut self, key: &str, level: u8) {
        let id = self.r.upgrade(key).unwrap();
        self.w.players[0].learnt[usize::from(id.0)] = level;
    }
    /// Until it holds; ticks it took.
    fn until(&mut self, most: u32, f: impl Fn(&G) -> bool) -> Option<u32> {
        for t in 0..most {
            if f(self) {
                return Some(t);
            }
            self.run(1);
        }
        None
    }
}

struct Book {
    only: String,
    bad: u32,
    all: u32,
}
impl Book {
    fn wants(&self, name: &str) -> bool {
        name.contains(&self.only)
    }
    fn say(&mut self, ok: bool, name: &str, what: impl std::fmt::Display) {
        self.all += 1;
        self.bad += u32::from(!ok);
        println!("{} {name}: {what}", if ok { "works   " } else { "DOES NOT" });
    }
}

fn main() -> ExitCode {
    let mut b = Book { only: std::env::args().nth(1).unwrap_or_default(), bad: 0, all: 0 };
    let all: [(&str, fn(&mut Book)); 13] = [
        ("harvest", harvest),
        ("make", make),
        ("build", build),
        ("fuse", fuse),
        ("shatter", shatter),
        ("focus", focus),
        ("weapons", weapons),
        ("skills", skills),
        ("light", light),
        ("casts", casts),
        ("mirror", mirror),
        ("facet", facet),
        ("study", study),
    ];
    for (name, f) in all {
        if b.wants(name) {
            f(&mut b);
        }
    }
    println!("{} promises, {} broken", b.all, b.bad);
    if b.bad == 0 { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

fn salt(g: &mut G, x: i32, y: i32) -> FieldId {
    let at = Tile::new(x as u8, y as u8);
    g.w.block(at.middle(), (1, 1), true);
    g.w.fields.add(Field { good: Good::Salt, at, left: 900, full: 900, used_by: None })
}
fn harvest(b: &mut Book) {
    // Near the Lens, too far from it, and there again with a Mirror.
    for (name, x, mirror, some) in [("near a Lens", 16, false, true), ("too far away", 34, false, false), ("by a Mirror", 34, true, true)] {
        let mut g = G::new();
        g.add("greatlens", ME, at(100, 100));
        if mirror {
            g.add("mirror", ME, at(x * 10, 130));
        }
        let f = salt(&mut g, x, 10);
        let ids = [g.add("gleaner", ME, at(x * 10 - 30, 90)), g.add("gleaner", ME, at(x * 10 - 30, 110))];
        g.tell(&ids, Order::Harvest(f));
        g.run(secs(10));
        let before = g.w.players[0].salt;
        g.run(secs(60));
        let got = g.w.players[0].salt - before;
        b.say((got > 100) == some && (some || got == 0), &format!("harvest {name}"), format!("{got} salt a minute from two"));
    }
    let mut got = [0; 2];
    for (i, got) in got.iter_mut().enumerate() {
        let mut g = G::new();
        g.add("greatlens", ME, at(100, 100));
        let vent = Tile::new(18, 10);
        let f = g.w.fields.add(Field { good: Good::Glow, at: vent, left: 2000, full: 2000, used_by: None });
        g.w.put(&g.r, NewUnit::of(g.r.named("still"), ME, middle_of(vent, (2, 2))));
        if i == 1 {
            let id = g.add("gleaner", ME, at(150, 130));
            g.run(2);
            g.tell(&[id], Order::Harvest(f));
        }
        g.run(secs(10));
        let before = g.w.players[0].glow;
        g.run(secs(60));
        *got = g.w.players[0].glow - before;
    }
    b.say(got[0] > 20 && got[1] > got[0] * 3 / 2, "still and Gleaner", format!("{} glow a minute alone, {} with one", got[0], got[1]));
}

fn make(b: &mut Book) {
    let of = [("greatlens", "gleaner"), ("kiln", "flint"), ("kiln", "glint"), ("kiln", "gloss"), ("atelier", "facet"), ("atelier", "kaleido"), ("basilica", "rosewindow")];
    for (hall, key) in of {
        let mut took = [0; 2];
        for (on, took) in [Focus::Kiln, Focus::Edge].into_iter().zip(&mut took) {
            let mut g = G::open();
            g.w.players[0].focus = on;
            g.run(2);
            let id = g.of(hall)[0];
            let kind = g.r.named(key);
            g.say(ME, &[id], What::Make { kind, one: true });
            *took = g.until(secs(200), |g| !g.of(key).is_empty()).unwrap_or(0);
        }
        let want = g_time(key);
        let good = took[1].abs_diff(want) < 6 && (took[0] * 135 / 100).abs_diff(want) < 12;
        b.say(good, &format!("{hall} makes {key}"), format!("{} s, with light on the Kiln {} s", took[1] / HZ, took[0] / HZ));
    }
    let mut g = G::new();
    let id = g.add("kiln", ME, at(100, 100));
    g.run(2);
    g.say(ME, &[id], What::Make { kind: g.r.named("flint"), one: true });
    g.run(secs(30));
    let no = g.count(|e| matches!(e, Event::Refused { why: Refusal::Room, .. }));
    b.say(g.of("flint").is_empty() && no == 1, "no light, no shards", format!("refused {no}"));
}
fn g_time(key: &str) -> u32 {
    let r = sg_rules::rules();
    r.kind(r.named(key)).time
}

fn build(b: &mut Book) {
    for key in ["greatlens", "heliostat", "kiln", "mirror", "still", "oculus", "crucible", "atelier", "basilica"] {
        let mut g = G::open();
        let kind = g.r.named(key);
        let before = g.of(key).len();
        let tile = Tile::new(20, 20);
        if key == "still" {
            g.w.fields.add(Field { good: Good::Glow, at: tile, left: 2000, full: 2000, used_by: None });
        }
        let id = g.add("gleaner", ME, at(150, 200));
        g.run(2);
        let (salt, room) = (g.w.players[0].salt, g.w.players[0].room);
        g.tell(&[id], Order::Build(kind, tile));
        g.until(secs(20), |g| g.of(key).len() > before);
        g.tell(&[id], Order::Move(at(300, 400)));
        let took = g.until(secs(200), |g| g.of(key).iter().any(|u| g.get(*u).is_some_and(|u| u.finished() && u.born > 1))).unwrap_or(0);
        g.run(2);
        let far = g.get(id).map_or(0, |u| u.at.dist(tile.middle()) / ONE);
        let k = g.r.kind(kind);
        let good = took > 0 && salt - g.w.players[0].salt == k.salt && far > 5 && g.w.players[0].room == (room + k.gives_room).min(200);
        b.say(good, &format!("Gleaner places {key} and goes"), format!("{} s of {}, builder {far} tiles off, light +{}", took / HZ, k.time / HZ, g.w.players[0].room - room));
    }
}

fn parts(g: &G, key: &str) -> Vec<&'static str> {
    g.r.kind(g.r.named(key)).fused_of.iter().map(|k| g.r.kind(*k).key).collect()
}
fn fuse(b: &mut Book) {
    for key in FUSED {
        let mut g = G::open();
        let of = parts(&g, key);
        let ids: Vec<UnitId> = of.iter().enumerate().map(|(i, k)| g.add(k, ME, at(200 + 50 * i as i32, 200))).collect();
        g.run(2);
        let kind = g.r.named(key);
        g.say(ME, &ids, What::Fuse(kind));
        let took = g.until(secs(20), |g| !g.of(key).is_empty());
        let left = ids.iter().filter(|i| g.get(**i).is_some()).count();
        // The same without the buildings.
        let mut n = G::new();
        let two: Vec<UnitId> = of.iter().enumerate().map(|(i, k)| n.add(k, ME, at(200 + 20 * i as i32, 200))).collect();
        n.run(2);
        n.say(ME, &two, What::Fuse(kind));
        n.run(secs(8));
        b.say(took.is_some() && left == 0 && n.of(key).is_empty(), &format!("{} make {key}", of.join(" + ")), format!("in {:?} ticks, not without its buildings", took));
    }
    // While it melts, it suffers twice.
    let mut lost = [0; 2];
    for (i, lost) in lost.iter_mut().enumerate() {
        let mut g = G::open();
        let ids = [g.add("gloss", ME, at(200, 200)), g.add("gloss", ME, at(212, 200))];
        g.run(2);
        if i == 1 {
            g.say(ME, &ids, What::Fuse(g.r.named("bastion")));
            g.until(secs(4), |g| g.get(ids[0]).is_some_and(|u| u.vit.melt.is_some()));
        }
        let before = g.life(ids[0]);
        g.w.asks.hurt.push(Hurt { who: ids[0], by: FOE, by_unit: None, damage: 12, pure: true });
        g.run(3);
        *lost = before - g.life(ids[0]);
    }
    b.say(lost == [12, 24], "melting glass suffers twice", format!("{lost:?}"));
}

fn shatter(b: &mut Book) {
    for key in FUSED {
        let mut much = Vec::new();
        for lead in [0, 1] {
            let mut g = G::open();
            g.learn("thick_lead", lead);
            let id = g.add(key, ME, at(200, 200));
            g.run(2);
            g.w.asks.hurt.push(Hurt { who: id, by: FOE, by_unit: None, damage: 5000, pure: true });
            g.run(HZ + HZ / 2);
            let left: Vec<(i32, i32)> = parts(&g, key)
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .flat_map(|k| g.of(k).into_iter().map(|i| (k, i)).collect::<Vec<_>>())
                .filter_map(|(k, i)| g.get(i).map(|u| (u.hp * 100 / g.r.kind(g.r.named(k)).hp, u.at.dist(at(200, 200)) * 10 / ONE)))
                .collect();
            much.push(left);
        }
        let n = if key == "aurora" { 2 } else { 1 };
        let good = |l: &Vec<(i32, i32)>, hp: i32| l.len() == n && l.iter().all(|x| (x.0 - hp).abs() <= 2 && x.1 > 5);
        b.say(good(&much[0], 40) && good(&much[1], 70), &format!("{key} shatters"), format!("(health %, tenths of a tile away) {:?}, with thick lead {:?}", much[0], much[1]));
    }
}

fn focus(b: &mut Book) {
    for (quick, want) in [(0, secs(4)), (1, HZ)] {
        let mut g = G::open();
        g.learn("quick_shutters", quick);
        g.run(2);
        g.say(ME, &[], What::Focus(Focus::Ward));
        let took = g.until(secs(9), |g| g.w.players[0].focus == Focus::Ward).unwrap_or(0);
        b.say(took.abs_diff(want) < 4, "changing the Focus", format!("{took} ticks, quick shutters {quick}"));
    }
    let mut back = [0; 2];
    for (on, back) in [Focus::Kiln, Focus::Ward].into_iter().zip(&mut back) {
        let mut g = G::open();
        g.w.players[0].focus = on;
        let id = g.add("bastion", ME, at(200, 200));
        g.run(2);
        g.w.asks.hurt.push(Hurt { who: id, by: FOE, by_unit: None, damage: 130, pure: true });
        g.run(2);
        *back = g.until(secs(40), |g| g.get(id).is_some_and(|u| u.shield >= 140)).unwrap_or(9999);
    }
    b.say(back[0] > 0 && back[1] * 3 < back[0], "Ward brings shields back", format!("{} ticks, else {}", back[1], back[0]));
    let mut hits = [0; 2];
    for (on, hits) in [Focus::Kiln, Focus::Edge].into_iter().zip(&mut hits) {
        let mut g = G::open();
        g.w.players[0].focus = on;
        *hits = duel(&mut g, "sunlance", "landship", 30, secs(12)).1;
    }
    b.say((hits[0] + 3) * 5 / 4 <= hits[1] + 6 && hits[1] > hits[0], "Edge strikes harder", format!("{} instead of {} a hit", hits[1], hits[0]));
}

/// `key` attacks a dummy `far` tenths away: life lost, and the largest hit.
fn duel(g: &mut G, key: &str, foe: &str, far: i32, ticks: u32) -> (i32, i32) {
    let a = g.add(key, ME, at(200, 200));
    let d = g.dummy(foe, at(200 + far, 200));
    g.run(2);
    g.seen.clear();
    g.tell(&[a], Order::Attack(d));
    g.run(ticks);
    let most = g.seen.iter().filter_map(|e| if let Event::Hit { on: Some(o), damage, .. } = e { (*o == d).then_some(*damage) } else { None }).max();
    (g.full(foe) - g.life(d), most.unwrap_or(0))
}
fn weapons(b: &mut Book) {
    let air = ["glint", "flare", "aurora", "rosewindow", "oculus"];
    let all = ["gleaner", "flint", "glint", "gloss", "facet", "kaleido", "rosewindow", "oculus"];
    for key in all.iter().chain(&FUSED) {
        let (ground, hit) = duel(&mut G::open(), key, "landship", 40, secs(10));
        let (up, _) = duel(&mut G::open(), key, "dredger", 40, secs(10));
        let good = ground > 0 && (up > 0) == air.contains(key);
        b.say(good, &format!("{key} strikes"), format!("{ground} in 10 s ({hit} a hit), at flyers {up}"));
    }
}

fn skills(b: &mut Book) {
    let mut g = G::open();
    let a = g.add("gloss", ME, at(200, 200));
    let d = g.dummy("rivet", at(212, 200));
    let was = g.get(d).unwrap().at;
    g.run(1);
    g.tell(&[a], Order::Attack(d));
    g.until(secs(5), |g| g.life(d) < g.full("rivet"));
    g.run(4);
    let slow = g.get(d).is_some_and(|u| u.has(Affliction::Slowed, g.w.tick));
    let off = g.get(d).map_or(0, |u| (u.at.x - was.x) * 100 / ONE);
    b.say(slow && off > 25, "Gloss shoves", format!("{off} hundredths of a tile, slowed {slow}"));

    let mut g = G::open();
    let a = g.add("pyre", ME, at(200, 200));
    let round: Vec<UnitId> = [(214, 200), (186, 200), (200, 214), (200, 186)].map(|(x, y)| g.dummy("dozer", at(x, y))).to_vec();
    g.run(1);
    g.tell(&[a], Order::Attack(round[0]));
    g.run(secs(4));
    let hurt: Vec<i32> = round.iter().map(|d| g.full("dozer") - g.life(*d)).collect();
    b.say(hurt.iter().all(|h| *h > 0), "Pyre swings all around", format!("front, behind, sides lose {hurt:?}"));

    let mut g = G::open();
    let a = g.add("sunlance", ME, at(200, 200));
    let row: Vec<UnitId> = [240, 255, 270].map(|x| g.dummy("dozer", at(x, 200))).to_vec();
    let aside = g.dummy("dozer", at(255, 225));
    g.run(1);
    g.tell(&[a], Order::Attack(row[0]));
    g.run(secs(3));
    let hurt: Vec<i32> = row.iter().chain([&aside]).map(|d| g.full("dozer") - g.life(*d)).collect();
    b.say(hurt[..3].iter().all(|h| *h > 0) && hurt[3] == 0, "Sunlance through a row", format!("{hurt:?}, the last stands aside"));

    let mut g = G::open();
    let id = g.add("flare", ME, at(200, 200));
    let d = g.dummy("landship", at(230, 200));
    g.run(1);
    g.tell(&[id], Order::Attack(d));
    let fire = g.until(secs(8), |g| g.w.zones.iter().any(|z| z.1.kind == ZoneKind::Fire));
    g.w.asks.hurt.push(Hurt { who: id, by: FOE, by_unit: None, damage: 5000, pure: true });
    g.run(3);
    let before = g.life(d);
    g.run(HZ);
    b.say(fire.is_some() && before > g.life(d), "Flare leaves fire", format!("after {fire:?} ticks, burns {} a second", before - g.life(d)));

    let mut g = G::open();
    let id = g.add("rosewindow", ME, at(200, 200));
    let two = [g.dummy("dozer", at(240, 200)), g.dummy("dozer", at(258, 200))];
    g.run(1);
    g.tell(&[id], Order::Attack(two[0]));
    g.run(secs(4));
    let hurt = two.map(|d| g.full("dozer") - g.life(d));
    b.say(hurt.iter().all(|h| *h > 0), "Rose Window: shards leap on", format!("{hurt:?}"));
}

fn light(b: &mut Book) {
    let mut g = G::open();
    let id = g.add("viridian", ME, at(200, 200));
    let sick = g.add("pyre", ME, at(215, 200));
    g.w.units.get_mut(sick).unwrap().hp = 60;
    let foe = g.dummy("dozer", at(200, 222));
    g.w.units.get_mut(id).unwrap().fight.ready = vec![u32::MAX / 2];
    g.w.units.get_mut(sick).unwrap().fight.ready = vec![u32::MAX / 2];
    g.say(ME, &[id, sick], What::Order { order: Order::Hold, queue: false });
    g.run(secs(10));
    let hp = g.get(sick).map_or(0, |u| u.hp);
    let slow = g.get(foe).is_some_and(|u| u.has(Affliction::Slowed, g.w.tick));
    b.say(hp > 95 && slow, "Viridian mends and slows", format!("+{} health in 10 s, enemy slowed {slow}", hp - 60));

    // Three Rivets shoot at one inside a dome, then at the same without.
    let mut lost = [0; 2];
    for (i, lost) in lost.iter_mut().enumerate() {
        let mut g = G::open();
        let dome = g.add("bastion", ME, at(200, 200));
        let in_it = g.add("glint", ME, at(218, 200));
        g.w.units.get_mut(in_it).unwrap().fight.ready = vec![u32::MAX / 2];
        g.say(ME, &[in_it], What::Order { order: Order::Hold, queue: false });
        if i == 1 {
            g.tell(&[dome], Order::Cast(Ability::Set, Target::None));
        } else {
            g.say(ME, &[dome], What::Order { order: Order::Hold, queue: false });
        }
        g.run(secs(2));
        let set = g.get(dome).is_some_and(|u| u.set);
        assert_eq!(set, i == 1);
        let men: Vec<UnitId> = [180, 200, 220].map(|y| g.add("rivet", FOE, at(252, y))).to_vec();
        g.run(1);
        g.say(FOE, &men, What::Order { order: Order::Attack(in_it), queue: false });
        g.run(secs(3));
        *lost = g.full("glint") - g.life(in_it);
        if i == 1 {
            g.tell(&[dome], Order::Move(at(150, 300)));
            g.run(secs(4));
            let u = g.get(dome).unwrap();
            b.say(!u.set && u.at.dist(at(200, 200)) > ONE, "Bastion closes and marches", format!("{} tiles", u.at.dist(at(200, 200)) / ONE));
        }
    }
    b.say(lost[0] > 20 && lost[1] == 0, "the dome stops shots", format!("lost {} without, {} inside", lost[0], lost[1]));
    let mut lost = [0; 2];
    for (i, lost) in lost.iter_mut().enumerate() {
        let mut g = G::open();
        let a = g.add("amaranth", ME, at(200, 200));
        let d = g.dummy("dozer", at(230, 200));
        g.run(3);
        if i == 0 {
            let seen = g.get(a).is_some_and(|u| u.hidden && u.seen_by & FOE.bit() == 0);
            b.say(seen, "Amaranth is hidden", "until it strikes");
        } else {
            g.w.units.get_mut(a).unwrap().vit.veil = 0;
            g.w.asks.ail.push((a, Ailment { what: Affliction::Revealed, until: secs(60), by: FOE }));
            g.run(2);
        }
        g.tell(&[a], Order::Attack(d));
        g.until(secs(6), |g| g.life(d) < g.full("dozer"));
        g.run(3);
        *lost = g.full("dozer") - g.life(d);
        let seen = g.get(a).is_some_and(|u| !u.hidden && u.seen_by & FOE.bit() != 0);
        b.say(seen, "Amaranth is seen when she strikes", seen);
    }
    b.say(lost[0] >= 2 * lost[1] - 2 && lost[1] > 0, "first strike out of the veil", format!("{} instead of {}", lost[0], lost[1]));
}
