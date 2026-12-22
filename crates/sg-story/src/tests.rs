use super::*;
use sg_rules::rules;

const P: PlayerId = ME;

/// The next tick of a world nobody works on.
fn tick(w: &mut World, rules: &Rules) {
    w.begin();
    w.end(rules);
}
fn keys(want: &Want) -> Vec<&'static str> {
    match *want {
        Want::Stand(k, _) => vec![k],
        Want::Make(k, _) | Want::Fuse(k, _) | Want::Raze(k, _) => k.to_vec(),
        Want::Bring { who: Who::Kind(k), .. } | Want::Hold { who: Who::Kind(k), .. } => vec![k],
        _ => Vec::new(),
    }
}
/// Puts one on the map, there or near home, and moves everybody else who counts out of the way of nobody.
fn put(w: &mut World, rules: &Rules, key: &str, at: (u8, u8)) {
    let kind = rules.named(key);
    w.units.add(Unit { kind, player: P, at: Tile::new(at.0, at.1).middle(), hp: 1, ..Unit::default() });
}
/// Does by hand what the player would have to do for this goal, as far as it can be done in one tick.
fn fulfil(w: &mut World, rules: &Rules, tale: &Tale, want: &Want) -> Vec<Event> {
    let at = Tile::new(3, 3).middle();
    let foes: Vec<UnitId> = w.units.iter().filter(|(_, u)| u.player == FOE && rules.kind(u.kind).size.is_none()).map(|r| r.0).collect();
    let some = |n: i32, e: Event| vec![e; n.max(0) as usize];
    match *want {
        Want::Stand(key, _) => {
            put(w, rules, key, (3, 3));
            Vec::new()
        }
        Want::Make(k, _) => some(1, Event::Made { unit: UnitId(0), kind: rules.named(k[0]), player: P, at }),
        Want::Fuse(k, _) => some(1, Event::Fused { kind: rules.named(k[0]), player: P, at }),
        Want::Restart(_) => some(1, Event::Restarted { at, player: P, kind: rules.named("dozer") }),
        Want::Hatch(_) => some(1, Event::Hatched { player: P, at, much: 2 }),
        Want::CallTide => some(1, Event::Tide { high: true, called_by: Some(P) }),
        Want::Focus(f) => {
            (w.player_mut(P).focus, w.player_mut(P).focus_next) = (f, None);
            Vec::new()
        }
        Want::Slay { .. } => {
            let wet = w.map.tiles().find(|t| w.map[*t].wet).unwrap_or_default().middle();
            let kind = rules.named("rivet");
            some(1, Event::Fell { unit: UnitId(0), kind, player: FOE, by: P, at: wet, face: at, age: 0 })
        }
        Want::Raze(k, _) => some(1, Event::Fell { unit: UnitId(0), kind: rules.named(k[0]), player: FOE, by: P, at, face: at, age: 0 }),
        Want::Bring { who, at, .. } | Want::Hold { who, at, .. } => {
            let place = Tile::new(at.0, at.1).middle();
            for id in foes {
                if let Some(u) = w.units.get_mut(id) {
                    u.at = Pos::default();
                }
            }
            match who {
                Who::Named(name) => {
                    let id = tale.named(name).expect("the stage names everybody the goals ask for");
                    w.units.get_mut(id).expect("alive").at = place;
                }
                Who::Kind(key) => put(w, rules, key, at),
                Who::Any => put(w, rules, "rivet", at),
            }
            Vec::new()
        }
        Want::Tides(_) => some(1, Event::Tide { high: false, called_by: None }),
    }
}

#[test]
fn all_keys_exist_and_all_is_said_twice() {
    let rules = rules();
    let all = chapters();
    assert_eq!((all.len(), all.iter().filter(|c| c.lesson).count()), (9, 3));
    for p in People::ALL {
        assert_eq!(all.iter().filter(|c| c.people == p && c.lesson).count(), 1);
        assert_eq!(all.iter().filter(|c| c.people == p && !c.lesson).count(), 2);
    }
    for (i, c) in all.iter().enumerate() {
        assert!(all[..i].iter().all(|b| b.key != c.key), "{} twice", c.key);
        assert!(sg_maps::levels().iter().any(|l| l.key == c.level), "{}: no level {}", c.key, c.level);
        assert_eq!(c.seats[0].people, c.people, "{}", c.key);
        for g in c.goals {
            // Panics on a key that does not exist.
            assert!(keys(&g.want).iter().all(|k| rules.kind(rules.named(k)).key == *k));
        }
        for x in c.waves {
            if let Deed::Make(what) = x.deed {
                let people = c.seats[usize::from(x.by.0)].people;
                assert!(what.iter().all(|(k, _)| rules.kind(rules.named(k)).people == people), "{}: a wave of strangers", c.key);
            }
        }
        for q in c.cues {
            if let When::Reached(nr) = q.when {
                assert!(nr < c.goals.len(), "{}: {}", c.key, q.words[0]);
            }
        }
        let steps = c.goals.iter().map(|g| g.step).max().unwrap_or(0);
        assert!((0..=steps).all(|n| c.goals.iter().any(|g| g.step == n && !g.extra)), "{}: an empty step", c.key);
        let texts =
            [c.name, c.about, c.opening, c.ending].into_iter().chain(c.goals.iter().map(|g| g.text)).chain(c.cues.iter().map(|q| q.words));
        for t in texts {
            assert!(!t[0].is_empty() && !t[1].is_empty() && t[0] != t[1], "{}: {t:?}", c.key);
        }
    }
}

/// `cargo test -p sg-story stage -- --nocapture` shows the maps.
#[test]
fn every_stage_stands_free() {
    let rules = rules();
    let mut wrong: Vec<String> = Vec::new();
    let mut check = |good: bool, what: String| {
        if !good {
            wrong.push(what);
        }
    };
    for c in chapters() {
        let (w, tale) = begin(c.key, 5, &rules).expect("starts");
        println!("{}\n{}", c.key, sg_maps::sketch(&w));
        let mut taken = vec![false; w.map.cells.len()];
        for (_, u) in w.units.iter() {
            let k = rules.kind(u.kind);
            let Some(size) = k.size else {
                check(w.map.open_to(u.at.tile(), k.moves), format!("{}: {} in a wall at {:?}", c.key, k.key, u.at.tile()));
                continue;
            };
            for t in w.covered(u.at, size) {
                check(w.map[t].ground == Ground::Land, format!("{}: {} at {t:?}", c.key, k.key));
                check(!std::mem::replace(&mut taken[w.map.nr(t)], true), format!("{}: two houses at {t:?}", c.key));
            }
        }
        for p in &w.players {
            check(p.room >= p.room_used, format!("{}: {} of {} beds for {:?}", c.key, p.room_used, p.room, p.people));
        }
        // Nothing is reached before anybody has done anything, and nobody is out.
        assert!(tale.goals().iter().all(|g| !g.done) && !tale.goals().is_empty());
        if let Some(name) = c.hero {
            assert!(tale.named(name).is_some(), "{}: {name} is missing", c.key);
        }
        // Whatever is to be brought down must stand there or be built by the opponent; whoever walks must find a place.
        for g in c.goals {
            if let Want::Raze(k, much) = g.want {
                let stand = w.units.iter().filter(|(_, u)| u.player != P && k.contains(&rules.kind(u.kind).key)).count() as i32;
                check(stand >= much, format!("{}: {}", c.key, g.text[0]));
            }
            if let Want::Restart(much) = g.want {
                check(w.wrecks.len() as i32 >= much, format!("{}: {} wrecks", c.key, w.wrecks.len()));
            }
            if let Want::Stand(key, much) = g.want {
                let stand = w.units.iter().filter(|(_, u)| u.player == P && rules.kind(u.kind).key == key).count() as i32;
                check(stand < much, format!("{}: {key} stands there already", c.key));
            }
            if let Want::Bring { at, .. } | Want::Hold { at, .. } = g.want {
                let near = w.map.tiles().filter(|t| t.far(Tile::new(at.0, at.1)) <= 30 && w.map.walkable(*t)).count();
                // On foot from home, or out of a Mirror.
                let dry = sg_maps::on_foot(&w.map, w.map.starts.first().copied());
                let walks = w.map.tiles().any(|t| t.far(Tile::new(at.0, at.1)) <= 20 && dry[w.map.nr(t)]);
                let steps =
                    |u: &Unit| u.player == P && rules.kind(u.kind).key == "mirror" && u.at.dist(Tile::new(at.0, at.1).middle()) < 6 * ONE;
                let comes = walks || w.units.iter().any(|(_, u)| steps(u));
                check(comes, format!("{}: nobody gets there: {}", c.key, g.text[0]));
                check(near >= 12, format!("{}: {} is no place", c.key, g.text[0]));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn goals_are_reached_in_order_to_the_end() {
    let rules = rules();
    for c in chapters() {
        let (mut w, mut tale) = begin(c.key, 5, &rules).expect("starts");
        let mut reached = Vec::new();
        let mut lines = 0;
        for _ in 0..secs(400) {
            tick(&mut w, &rules);
            let mut events = Vec::new();
            for g in tale.goals().iter().filter(|g| !g.done && !g.extra) {
                if w.tick.is_multiple_of(10) || g.clock {
                    let want = &c.goals[g.nr].want;
                    // A clock needs somebody there only once.
                    if !(g.clock && g.have > 0) {
                        events.extend(fulfil(&mut w, &rules, &tale, want));
                    }
                }
            }
            for s in tale.watch(&w, &rules, &events) {
                match s {
                    Say::Reached(nr) => reached.push(nr),
                    Say::Line { words, secs, .. } => {
                        lines += 1;
                        assert!((2..=14).contains(&secs), "{}: too long: {}", c.key, words[0]);
                    }
                    Say::Order(x) => {
                        assert!(x.tick > w.tick && x.by != P, "{}: only the others get orders", c.key);
                    }
                    _ => {}
                }
            }
            if tale.won() {
                break;
            }
        }
        assert!(tale.won(), "{}: stuck at step {} with {:?}", c.key, tale.step(), tale.goals());
        assert!(tale.goals().iter().all(|g| g.done || g.extra));
        assert!(reached.windows(2).all(|r| c.goals[r[0]].step <= c.goals[r[1]].step), "{}: {reached:?}", c.key);
        assert!(lines >= 6, "{}: too quiet", c.key);
    }
}

#[test]
fn losing_saving_and_an_heir() {
    let rules = rules();
    let (mut w, mut tale) = begin("c1", 5, &rules).expect("starts");
    tick(&mut w, &rules);
    tale.watch(&w, &rules, &[]);
    // Kept beside the world, it goes on where it was, and says nothing twice.
    let text = serde_json::to_string(&tale).expect("can be written");
    let mut tale: Tale = serde_json::from_str(&text).expect("can be read");
    assert!(tale.watch(&w, &rules, &[]).is_empty());

    // Gerda starts a wreck: now she is the one inside the machine.
    let gerda = tale.named("gerda").expect("on stage");
    let (at, dozer) = (w.units.get(gerda).expect("alive").at, rules.named("dozer"));
    w.units.get_mut(gerda).expect("alive").gone = Some(Gone::Used);
    w.ask_unit(NewUnit::of(dozer, P, at));
    tick(&mut w, &rules);
    tale.watch(&w, &rules, &[Event::Restarted { at, player: P, kind: dozer }]);
    let inside = tale.named("gerda").expect("still there");
    assert!(inside != gerda && w.units.get(inside).is_some_and(|u| u.kind == dozer) && !tale.lost());

    // And when she is gone for good, it is over: our side gives up a little later.
    w.units.get_mut(inside).expect("alive").gone = Some(Gone::Killed(FOE));
    tick(&mut w, &rules);
    let said = tale.watch(&w, &rules, &[Event::Fell { unit: inside, kind: dozer, player: P, by: FOE, at, face: at, age: 0 }]);
    assert!(tale.lost() && said.contains(&Say::Lost));
    let gives_up = |s: &Say| matches!(s, Say::Order(Command { by: P, what: What::Surrender, .. }));
    assert_eq!(said.iter().filter(|s| gives_up(s)).count(), 1);
    assert!(tale.watch(&w, &rules, &[]).is_empty(), "after the end nobody speaks");
}

/// Mules may take every wreck apart, and a wave may fall on dry ground: neither may stop the story.
#[test]
fn what_has_run_out_is_let_go() {
    let rules = rules();
    let (mut w, mut tale) = begin("c1", 5, &rules).expect("starts");
    tick(&mut w, &rules);
    assert!(!tale.watch(&w, &rules, &[]).contains(&Say::Reached(0)), "the wrecks still lie there");
    for (_, x) in w.wrecks.iter_mut() {
        x.hp = 0;
    }
    tick(&mut w, &rules);
    assert!(tale.watch(&w, &rules, &[]).contains(&Say::Reached(0)));

    let (mut w, mut tale) = begin("lesson-brine", 5, &rules).expect("starts");
    let mut let_go = None;
    for _ in 0..secs(400) {
        tick(&mut w, &rules);
        let mut events = Vec::new();
        for g in tale.goals().iter().filter(|g| !g.done && g.nr < 3) {
            events.extend(fulfil(&mut w, &rules, &tale, &chapter("lesson-brine").expect("there").goals[g.nr].want));
        }
        w.units.retain(|_, u| u.player == P || rules.kind(u.kind).size.is_some());
        if tale.watch(&w, &rules, &events).contains(&Say::Reached(3)) {
            let_go = Some(w.tick);
            break;
        }
    }
    // Not before the last wave has gone out.
    assert!(let_go.is_some_and(|t| t > secs(230)), "{let_go:?}");
}
