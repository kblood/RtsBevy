//! The second half: what is cast, Mirrors, Facets, upgrades and the tower.

use super::*;

fn charged(g: &mut G, key: &str, p: Pos) -> UnitId {
    let id = g.add(key, ME, p);
    let most = g.r.kind(g.r.named(key)).energy;
    g.w.units.get_mut(id).unwrap().energy = most * 10;
    id
}

pub fn casts(b: &mut Book) {
    let mut g = G::open();
    let id = charged(&mut g, "amaranth", at(200, 200));
    g.run(1);
    g.tell(&[id], Order::Cast(Ability::Blink, Target::Place(at(255, 200))));
    g.run(6);
    let far = g.get(id).map_or(0, |u| u.at.dist(at(200, 200)) * 10 / ONE);
    b.say(far >= 50, "Amaranth steps through space", format!("{far} tenths of a tile in 6 ticks"));

    let mut g = G::open();
    let id = charged(&mut g, "aurora", at(200, 200));
    let row: Vec<UnitId> = [(250, 160), (255, 200), (250, 240)].map(|(x, y)| g.dummy("dozer", at(x, y))).to_vec();
    let behind = g.dummy("dozer", at(150, 200));
    g.w.units.get_mut(id).unwrap().fight.ready = vec![u32::MAX / 2; 4];
    g.run(1);
    g.tell(&[id], Order::Cast(Ability::Sweep, Target::Place(at(255, 200))));
    g.run(secs(5));
    let hurt: Vec<i32> = row.iter().chain([&behind]).map(|d| g.full("dozer") - g.life(*d)).collect();
    b.say(hurt[..3].iter().all(|h| *h > 0) && hurt[3] == 0, "Aurora sweeps an arc", format!("{hurt:?}, the last stands behind"));

    let mut g = G::open();
    let id = charged(&mut g, "kaleido", at(200, 200));
    let model = g.add("pyre", ME, at(215, 200));
    g.run(1);
    g.tell(&[id], Order::Cast(Ability::Images, Target::Unit(model)));
    g.run(secs(2));
    let images = |g: &G| -> Vec<UnitId> { g.w.units.iter().filter(|(_, u)| u.image_until.is_some() && u.gone.is_none()).map(|r| r.0).collect() };
    let two = images(&g);
    let d = g.dummy("dozer", at(235, 200));
    g.say(ME, &[id, model], What::Order { order: Order::Move(at(100, 300)), queue: false });
    g.tell(&two, Order::Attack(d));
    g.run(secs(6));
    let hurt = g.full("dozer") - g.life(d);
    let shots = g.count(|e| matches!(e, Event::Shot { unit, .. } if two.contains(unit)));
    let last = g.until(secs(30), |g| images(g).is_empty()).map(|t| (t + secs(8)) / HZ);
    b.say(two.len() == 2 && hurt == 0 && shots > 0 && last.is_some_and(|t| t.abs_diff(20) < 3), "Kaleido's false images", format!("{} of them, {shots} blows do {hurt}, gone after {last:?} s", two.len()));
}

pub fn mirror(b: &mut Book) {
    for called in [false, true] {
        let mut g = G::open();
        let (here, there) = (g.add("mirror", ME, at(150, 150)), g.add("mirror", ME, at(400, 400)));
        let ids: Vec<UnitId> = (0..10).map(|i| g.add("flint", ME, at(130 + 9 * (i % 5), 170 + 8 * (i / 5)))).collect();
        g.run(5);
        let who = if called { vec![here] } else { ids.clone() };
        g.tell(&who, Order::Cast(Ability::MirrorStep, Target::Unit(there)));
        let near = |g: &G| ids.iter().filter(|i| g.get(**i).is_some_and(|u| u.at.dist(at(400, 400)) < 5 * ONE)).count();
        let took = g.until(secs(12), |g| near(g) > 0);
        g.run(1);
        b.say(near(&g) == 8, if called { "the Mirror takes those before it" } else { "Mirror step" }, format!("{} of 10 after {took:?} ticks", near(&g)));
    }
    // The enemy's hidden Skulk near a tower.
    let mut g = G::open();
    let tower = g.add("oculus", ME, at(200, 200));
    let _ = tower;
    let id = g.dummy("amaranth", at(240, 200));
    g.run(10);
    let seen = g.get(id).is_some_and(|u| u.seen_by & ME.bit() != 0);
    g.run(secs(5));
    b.say(seen && g.life(id) < g.full("amaranth"), "Oculus finds and strikes the hidden", format!("seen {seen}, {} lost", g.full("amaranth") - g.life(id)));
}

pub fn facet(b: &mut Book) {
    let mut g = G::open();
    let f = g.add("facet", ME, at(200, 200));
    g.w.units.get_mut(f).unwrap().fight.ready = vec![u32::MAX / 2; 2];
    let id = g.dummy("amaranth", at(240, 200));
    g.run(10);
    let seen = g.get(id).is_some_and(|u| u.seen_by & ME.bit() != 0);
    b.say(seen, "Facet sees the hidden", seen);

    let mut hurt = [0; 2];
    for (i, hurt) in hurt.iter_mut().enumerate() {
        let mut g = G::open();
        let id = g.add("glint", ME, at(200, 200));
        if i == 1 {
            let f = g.add("facet", ME, at(220, 208));
            g.w.units.get_mut(f).unwrap().fight.ready = vec![u32::MAX / 2; 2];
            g.say(ME, &[f], What::Order { order: Order::Hold, queue: false });
        }
        let (d, second) = (g.dummy("dozer", at(240, 200)), g.dummy("dozer", at(240, 225)));
        g.run(1);
        g.tell(&[id], Order::Attack(d));
        g.run(secs(6));
        *hurt = g.full("dozer") - g.life(second);
    }
    b.say(hurt[0] == 0 && hurt[1] > 0, "rays jump on at a Facet", format!("a second enemy loses {hurt:?}"));

    // A step of the ground across the whole map: only who climbs gets over it.
    let mut up = [false; 2];
    for (key, up) in ["facet", "flint"].into_iter().zip(&mut up) {
        let mut g = G::open();
        let wide = usize::from(g.w.map.wide);
        for (_, c) in g.w.map.cells.iter_mut().enumerate().filter(|(i, _)| (30..40).contains(&(i % wide))) {
            c.level = 1;
        }
        g.w.map.changes += 1;
        let id = g.add(key, ME, at(250, 200));
        g.run(1);
        g.tell(&[id], Order::Move(at(350, 200)));
        g.run(secs(8));
        *up = g.get(id).is_some_and(|u| u.at.dist(at(350, 200)) < ONE);
    }
    b.say(up == [true, false], "Facet climbs cliffs", format!("facet {}, flint {}", up[0], up[1]));
}

pub fn study(b: &mut Book) {
    for key in ["keen_edges", "tempered_glass", "hot_panes", "double_glazing", "thick_lead", "quick_shutters", "wide_rings"] {
        let mut g = G::open();
        g.w.players[0].focus = Focus::Ward;
        let id = g.of("crucible")[0];
        let up = g.r.upgrade(key).unwrap();
        g.run(2);
        g.say(ME, &[id], What::Learn(up));
        let took = g.until(secs(200), |g| g.w.players[0].learnt[usize::from(up.0)] > 0).map(|t| t / HZ);
        b.say(took.is_some(), &format!("Crucible learns {key}"), format!("{took:?} s"));
    }
    for (key, unit) in [("keen_edges", "flint"), ("hot_panes", "flare")] {
        let hit = [0, 1, 3].map(|level| {
            let mut g = G::open();
            g.w.players[0].focus = Focus::Kiln;
            g.learn(key, level);
            duel(&mut g, unit, "landship", 25, secs(8)).1
        });
        b.say(hit[0] < hit[1] && hit[1] < hit[2], &format!("{key} strikes harder"), format!("{unit} {hit:?} at level 0, 1, 3"));
    }
    for (key, unit) in [("tempered_glass", "pyre"), ("double_glazing", "flare")] {
        let lost = [0, 1, 3].map(|level| {
            let mut g = G::open();
            g.w.players[0].focus = Focus::Kiln;
            g.learn(key, level);
            let id = g.add(unit, ME, at(200, 200));
            g.w.units.get_mut(id).unwrap().shield = 0;
            g.w.units.get_mut(id).unwrap().fight.ready = vec![u32::MAX / 2; 2];
            g.say(ME, &[id], What::Order { order: Order::Hold, queue: false });
            let r = g.add("rivet", FOE, at(230, 200));
            g.run(1);
            g.say(FOE, &[r], What::Order { order: Order::Attack(id), queue: false });
            g.run(secs(5));
            g.r.kind(g.r.named(unit)).hp - g.get(id).map_or(0, |u| u.hp)
        });
        b.say(lost[0] > lost[1] && lost[1] > lost[2], &format!("{key} protects"), format!("{unit} loses {lost:?} at level 0, 1, 3"));
    }
    let far = [0, 1].map(|level| {
        let mut g = G::open();
        g.learn("wide_rings", level);
        let id = g.add("glint", ME, at(200, 200));
        let d = g.dummy("landship", at(360, 200));
        // Somebody has to see it from there.
        g.add("heliostat", ME, at(360, 250));
        g.run(3);
        g.tell(&[id], Order::Attack(d));
        g.until(secs(20), |g| g.life(d) < g.full("landship"));
        g.get(id).zip(g.get(d)).map_or(0, |(a, d)| a.at.dist(d.at) * 10 / ONE)
    });
    b.say((far[1] - far[0]).abs_diff(10) < 4, "wide_rings reach further", format!("{far:?} tenths of a tile"));
}
