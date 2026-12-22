//! Without the other lanes: a small walker that knows no walls stands in for them.

use super::*;

const ME: PlayerId = PlayerId(0);
const FOE: PlayerId = PlayerId(1);

struct Game {
    w: World,
    r: Rules,
    out: Vec<Event>,
}
fn at(x: i32, y: i32) -> Pos {
    Pos { x: x * ONE / 10, y: y * ONE / 10 }
}
impl Game {
    fn new() -> Game {
        let r = sg_rules::rules();
        let side = |people, team| Player { people, team, ..Player::default() };
        let players = vec![side(People::Vit, 0), side(People::Rig, 1)];
        Game { w: World { map: Map::new(40, 40), players, ..World::default() }, r, out: Vec::new() }
    }
    /// With everything that opens fusing, far from where the tests play.
    fn open() -> Game {
        let mut g = Game::new();
        g.add("crucible", ME, at(350, 350));
        g.add("atelier", ME, at(350, 300));
        g.add("basilica", ME, at(350, 250));
        g
    }
    fn add(&mut self, key: &str, player: PlayerId, at: Pos) -> UnitId {
        self.w.put(&self.r, NewUnit::of(self.r.named(key), player, at))
    }
    fn say(&mut self, units: &[UnitId], what: What) {
        self.w.queue.push(Command { tick: 0, by: ME, units: units.to_vec(), what });
    }
    fn order(&mut self, unit: UnitId, order: Order) {
        self.w.units.get_mut(unit).unwrap().orders = vec![order];
    }
    fn get(&self, id: UnitId) -> &Unit {
        self.w.units.get(id).unwrap()
    }
    fn of(&self, key: &str) -> Vec<UnitId> {
        let kind = self.r.named(key);
        self.w.units.iter().filter(|(_, u)| u.kind == kind).map(|r| r.0).collect()
    }
    fn tick(&mut self, fight: impl FnOnce(&mut World, &mut Vec<Event>)) {
        self.out.clear();
        self.w.begin();
        step(&mut self.w, &self.r, &mut self.out);
        self.w.asks.ail.clear();
        fight(&mut self.w, &mut self.out);
        fallen(&mut self.w, &self.r, &mut self.out);
        for id in self.w.units.ids() {
            let u = self.w.units.get(id).unwrap();
            let pace = self.r.kind(u.kind).speed;
            let (to, near, pace) = match u.go {
                Go::Stay => continue,
                Go::To(p, near) => (p, near, pace),
                Go::Near(t, near) => (self.w.units.get(t).unwrap().at, near + ONE / 2, pace),
                Go::Flung(p, pace) => (p, 0, pace),
            };
            let u = self.w.units.get_mut(id).unwrap();
            u.walk.there = u.at.dist(to) <= near;
            if !u.walk.there {
                u.at = u.at.toward(to, pace);
            }
        }
        self.w.end(&self.r);
    }
    fn run(&mut self, ticks: u32) -> Vec<Event> {
        let mut all = Vec::new();
        for _ in 0..ticks {
            self.tick(|_, _| {});
            all.append(&mut self.out);
        }
        all
    }
    fn hurt(w: &mut World, id: UnitId, much: i32) {
        let u = w.units.get_mut(id).unwrap();
        let held = much.min(u.shield);
        u.shield -= held;
        u.hp -= much - held;
        u.fight.last_hurt_by = Some(FOE);
    }
}

#[test]
fn every_recipe_makes_its_unit() {
    let keys = ["pyre", "sunlance", "bastion", "flare", "viridian", "amaranth", "aurora"];
    for key in keys {
        let mut g = Game::open();
        let kind = g.r.named(key);
        let recipe = g.r.kind(kind).fused_of.clone();
        assert!(recipe.len() > 1, "{key}");
        let parts: Vec<UnitId> = recipe
            .iter()
            .enumerate()
            .map(|(i, k)| g.w.put(&g.r, NewUnit { hp: 100 - 40 * i as i32, ..NewUnit::of(*k, ME, at(80 + 35 * i as i32, 80)) }))
            .collect();
        assert!(fusions(&g.w, &g.r, &parts).contains(&(kind, 1)), "{key}");
        g.say(&parts, What::Fuse(kind));
        let seen = g.run(120);
        assert!(seen.iter().any(|e| matches!(e, Event::Fused { kind: k, .. } if *k == kind)), "{key}");
        assert!(parts.iter().all(|p| g.w.units.get(*p).is_none()), "{key}");
        let [new] = g.of(key)[..] else { panic!("one {key}") };
        let (hp, most) = (g.get(new).hp, g.r.kind(kind).hp);
        // 100, 60 and 20 percent.
        let want = if recipe.len() == 2 { 80 } else { 60 };
        assert!((hp * 100 / most - want).abs() <= 3, "{key}: {hp} of {most}");
        assert_eq!(g.get(new).shield, 0, "{key}");
    }
}

#[test]
fn without_the_building_nothing_melts() {
    let mut g = Game::new();
    let two = [g.add("flint", ME, at(80, 80)), g.add("flint", ME, at(90, 80))];
    let pyre = g.r.named("pyre");
    assert!(fusions(&g.w, &g.r, &two).is_empty());
    assert_eq!(possible(&g.w, &g.r, &two), [(pyre, 1, false)]);
    g.say(&two, What::Fuse(pyre));
    assert!(g.run(1).contains(&Event::Refused { player: ME, why: Refusal::Needs }));
    assert!(g.get(two[0]).orders.is_empty());
}

#[test]
fn a_mixed_crowd_gives_as_many_as_it_can_and_the_nearest() {
    let mut g = Game::open();
    let mut all = Vec::new();
    // Red and yellow in pairs, far apart, mixed up in the selection; some blue ones between.
    for x in [250, 50, 150] {
        all.push(g.add("flint", ME, at(x, 50)));
    }
    for x in [150, 250, 50, 200] {
        all.push(g.add("glint", ME, at(x, 65)));
    }
    let blue = [g.add("gloss", ME, at(100, 60)), g.add("gloss", ME, at(210, 60))];
    all.extend(blue);
    all.push(all[0]);
    let n = |key: &str, g: &Game| fusions(&g.w, &g.r, &all).iter().find(|f| f.0 == g.r.named(key)).map(|f| f.1);
    let much = ["pyre", "sunlance", "bastion", "flare", "viridian", "amaranth", "aurora"].map(|k| n(k, &g));
    assert_eq!(much, [1, 2, 1, 3, 2, 2, 2].map(Some));
    let flare = g.r.named("flare");
    g.say(&all, What::Fuse(flare));
    // A second press takes nobody away from the first; the spare yellow one goes with a blue one.
    let viridian = g.r.named("viridian");
    g.run(1);
    g.say(&all, What::Fuse(viridian));
    g.run(100);
    let mut x: Vec<i32> = g.of("flare").iter().map(|id| g.get(*id).at.x * 10 / ONE).collect();
    x.sort_unstable();
    assert_eq!(x.len(), 3);
    assert!(x.iter().zip([50, 150, 250]).all(|(a, b)| (a - b).abs() < 8), "{x:?}");
    assert_eq!((g.of("viridian").len(), g.of("gloss").len(), g.of("glint").len()), (1, 1, 0));
}

#[test]
fn who_is_called_away_does_not_melt_and_the_rest_finds_others() {
    let mut g = Game::open();
    let red: Vec<UnitId> = [50, 60, 100, 110].map(|x| g.add("flint", ME, at(x, 80))).to_vec();
    g.say(&red, What::Fuse(g.r.named("pyre")));
    g.run(2);
    g.order(red[0], Order::Move(at(10, 10)));
    g.order(red[3], Order::Move(at(10, 10)));
    g.run(90);
    assert_eq!((g.of("pyre").len(), g.of("flint").len()), (1, 2));
    assert!(g.get(red[0]).vit.fusing.is_none());
    // And one alone does not wait for ever.
    g.order(red[0], Order::Fuse);
    g.run(secs(11));
    assert!(g.get(red[0]).orders.is_empty());
}

#[test]
fn melting_glass_takes_every_hit_twice_but_only_twice() {
    let mut g = Game::open();
    let two = [g.add("gloss", ME, at(80, 80)), g.add("gloss", ME, at(84, 80))];
    g.say(&two, What::Fuse(g.r.named("bastion")));
    g.run(3);
    assert!(g.get(two[0]).vit.melt.is_some());
    let had = g.get(two[0]).hp + g.get(two[0]).shield;
    let mut asked = 0;
    for i in 0..5 {
        g.tick(|w, _| {
            // As `fight` does at its end.
            for h in std::mem::take(&mut w.asks.hurt) {
                asked += h.damage;
                Game::hurt(w, h.who, h.damage);
            }
            if i == 0 {
                Game::hurt(w, two[0], 10);
            }
        });
    }
    assert_eq!((asked, had - g.get(two[0]).hp - g.get(two[0]).shield), (10, 20));
}

#[test]
fn what_was_fused_shatters() {
    for (key, much) in [("pyre", 1), ("aurora", 2)] {
        let mut g = Game::open();
        let one = g.add(key, ME, at(100, 100));
        g.run(3);
        g.tick(|w, _| w.units.get_mut(one).unwrap().gone = Some(Gone::Killed(FOE)));
        assert!(g.out.iter().any(|e| matches!(e, Event::Shattered { .. })));
        g.run(20);
        let shards: Vec<&Unit> = g.w.units.iter().map(|r| r.1).filter(|u| g.r.kind(u.kind).size.is_none()).collect();
        assert_eq!(shards.len(), much, "{key}");
        for s in &shards {
            let k = g.r.kind(s.kind);
            assert!(g.r.kind(g.r.named(key)).fused_of.contains(&s.kind));
            assert_eq!((s.hp, s.shield), (k.hp * shatter::LEFT / 100, 0));
            assert!((s.at.dist(at(100, 100)) - shatter::FAR).abs() < ONE / 4);
            assert!(s.orders.is_empty() && s.go == Go::Stay);
        }
        assert!(much == 1 || shards[0].kind != shards[1].kind);
    }
    // Used up, false or whole of itself: nothing is left.
    let mut g = Game::open();
    let used = g.add("pyre", ME, at(100, 100));
    let flint = g.add("flint", ME, at(120, 100));
    let kind = g.r.named("pyre");
    let image = g.w.put(&g.r, NewUnit { image_until: Some(900), ..NewUnit::of(kind, ME, at(140, 100)) });
    g.tick(|w, _| {
        w.units.get_mut(used).unwrap().gone = Some(Gone::Used);
        w.units.get_mut(flint).unwrap().gone = Some(Gone::Killed(FOE));
        w.units.get_mut(image).unwrap().gone = Some(Gone::Killed(FOE));
    });
    assert_eq!(g.w.units.len(), 3);
}

#[test]
fn the_light_turns_in_four_seconds() {
    let mut g = Game::new();
    g.say(&[], What::Focus(Focus::Edge));
    g.run(secs(4));
    assert_eq!(g.w.player(ME).focus, Focus::Kiln);
    assert!(g.run(1).contains(&Event::Focused { player: ME, on: Focus::Edge }));
    assert_eq!((g.w.player(ME).focus, g.w.player(ME).focus_next), (Focus::Edge, None));
    // Thinking better of it.
    g.say(&[], What::Focus(Focus::Ward));
    g.run(20);
    g.say(&[], What::Focus(Focus::Edge));
    g.run(secs(5));
    assert_eq!((g.w.player(ME).focus, g.w.player(ME).focus_next), (Focus::Edge, None));
}

#[test]
fn eight_at_once_step_through_a_mirror() {
    let mut g = Game::new();
    let (here, there) = (g.add("mirror", ME, at(55, 55)), g.add("mirror", ME, at(305, 305)));
    let crowd: Vec<UnitId> = (0..10).map(|i| g.add("flint", ME, at(30 + 5 * i, 80))).collect();
    for id in &crowd {
        g.order(*id, Order::Cast(Ability::MirrorStep, Target::Unit(there)));
    }
    let gone_over = |g: &Game| crowd.iter().filter(|id| g.get(**id).at.dist(at(305, 305)) < 6 * ONE).count();
    g.run(secs(4));
    assert_eq!(gone_over(&g), 8);
    assert!(g.get(here).vit.step_ready > g.w.tick);
    g.run(secs(15));
    assert_eq!(gone_over(&g), 8);
    g.run(secs(5));
    assert_eq!(gone_over(&g), 10);
    assert!(crowd.iter().all(|id| g.get(*id).orders.is_empty()));
}

#[test]
fn rays_bounce_off_a_facet() {
    let mut g = Game::new();
    let glint = g.add("glint", ME, at(50, 50));
    g.add("facet", ME, at(80, 60));
    let (first, second) = (g.add("rivet", FOE, at(100, 50)), g.add("rivet", FOE, at(100, 70)));
    for id in [first, second] {
        g.w.units.get_mut(id).unwrap().seen_by = ME.bit();
    }
    g.w.units.get_mut(glint).unwrap().fight.target = Some(first);
    let kind = g.r.named("glint");
    let shot = Event::Shot { unit: glint, kind, player: ME, shot: ShotKind::Ray, from: at(50, 50), to: at(100, 50), high: false, id: None };
    g.tick(|_, out| out.push(shot.clone()));
    let hit: Vec<UnitId> = g.w.asks.hurt.iter().map(|h| h.who).collect();
    assert_eq!(hit, [second]);
    assert!(g.out.iter().any(|e| matches!(e, Event::Jump { .. })));
    // The Facet needs a moment before the next.
    g.w.asks.hurt.clear();
    g.tick(|_, out| out.push(shot));
    assert!(g.w.asks.hurt.is_empty());
}

#[test]
fn abilities_of_the_fused() {
    let mut g = Game::new();
    // Amaranth: as far as she can, and out of a wall she stays.
    let ama = g.add("amaranth", ME, at(55, 55));
    g.w.units.get_mut(ama).unwrap().energy = 1000;
    g.order(ama, Order::Cast(Ability::Blink, Target::Place(at(355, 55))));
    g.run(1);
    assert!((g.get(ama).at.dist(at(55, 55)) - 6 * ONE).abs() < ONE / 8);
    assert!(g.get(ama).energy < 1000 && g.get(ama).orders.is_empty());
    // Aurora: a quarter circle, everybody in it once.
    let aurora = g.add("aurora", ME, at(200, 200));
    g.w.units.get_mut(aurora).unwrap().energy = 1500;
    let hit = [g.add("rivet", FOE, at(240, 200)), g.add("rivet", FOE, at(230, 225)), g.add("rivet", FOE, at(230, 175))];
    let safe = [g.add("rivet", FOE, at(160, 200)), g.add("rivet", FOE, at(200, 240)), g.add("flint", ME, at(235, 200))];
    g.order(aurora, Order::Cast(Ability::Sweep, Target::Place(at(240, 200))));
    g.run(secs(2));
    for id in hit {
        assert_eq!(g.w.asks.hurt.iter().filter(|h| h.who == id).count(), 1);
    }
    assert!(!g.w.asks.hurt.iter().any(|h| safe.contains(&h.who)));
    assert!(g.get(aurora).orders.is_empty() && g.get(aurora).vit.sweep.is_none());
    // Bastion: a dome while it is open; it closes when it has to march.
    let bastion = g.add("bastion", ME, at(100, 200));
    g.order(bastion, Order::Cast(Ability::Set, Target::None));
    g.run(HZ + 1);
    assert!(g.get(bastion).set && g.w.zones.iter().any(|z| z.1.kind == ZoneKind::Dome));
    g.order(bastion, Order::Move(at(150, 200)));
    g.run(2);
    assert!(!g.get(bastion).set && !g.w.zones.iter().any(|z| z.1.kind == ZoneKind::Dome));
    // Kaleido: two more, for a while.
    let kaleido = g.add("kaleido", ME, at(100, 100));
    let model = g.add("gloss", ME, at(120, 100));
    g.w.units.get_mut(kaleido).unwrap().energy = 1500;
    g.order(kaleido, Order::Cast(Ability::Images, Target::Unit(model)));
    g.run(2);
    assert_eq!(g.of("gloss").len(), 3);
    g.run(secs(20));
    assert_eq!(g.of("gloss"), [model]);
}
