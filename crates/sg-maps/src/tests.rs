use super::*;
use sg_rules::rules;

fn all() -> Vec<World> {
    let rules = rules();
    LEVELS.iter().map(|l| start(&usual(l.key, 7), &rules)).collect()
}
/// `cargo test -p sg-maps look -- --nocapture`: every map as text.
#[test]
fn look() {
    for w in all() {
        println!("{} {}x{}, fields {}, units {}\n{}", w.level, w.map.wide, w.map.high, w.fields.len(), w.units.len(), sketch(&w));
    }
}
/// Same ground, height, plants and salt for everybody.
#[test]
fn maps_are_symmetric() {
    for w in all().iter().filter(|w| LEVELS.iter().any(|l| l.key == w.level && l.seats > 1)) {
        let m = &w.map;
        for t in m.tiles() {
            let (a, b) = (&m[t], &m[Tile::new(m.wide - 1 - t.x, m.high - 1 - t.y)]);
            assert_eq!(
                (a.ground, a.level, a.ramp, a.keep_free, a.decor),
                (b.ground, b.level, b.ramp, b.keep_free, b.decor),
                "{} {t:?}",
                w.level
            );
        }
        let mirrored = |f: &Field| {
            let middle = f.middle();
            let there = Pos { x: i32::from(m.wide) * ONE - middle.x, y: i32::from(m.high) * ONE - middle.y };
            w.fields.iter().any(|(_, g)| g.middle() == there && g.full == f.full)
        };
        assert!(w.fields.iter().all(|(_, f)| mirrored(f)), "{}", w.level);
    }
}
#[test]
fn everybody_can_be_reached_and_stands_free() {
    let rules = rules();
    for w in all() {
        let dry = on_foot(&w.map, w.map.starts.first().copied());
        for s in &w.map.starts {
            let near = w.map.tiles().any(|t| t.far(*s) <= 40 && dry[w.map.nr(t)]);
            assert!(near, "{}: nobody gets to {s:?}", w.level);
        }
        let mut taken = vec![false; w.map.cells.len()];
        for (_, u) in w.units.iter() {
            let k = rules.kind(u.kind);
            let Some(size) = k.size else {
                assert!(w.map.open_to(u.at.tile(), k.moves), "{}: {} stands in something at {:?}", w.level, k.key, u.at.tile());
                continue;
            };
            let tiles = w.covered(u.at, size);
            assert_eq!(tiles.len(), usize::from(size.0 * size.1), "{}: {}", w.level, k.key);
            let level = w.map[tiles[0]].level;
            for t in tiles {
                let c = &w.map[t];
                assert!(c.ground == Ground::Land && !c.ramp && c.level == level, "{}: {} at {t:?}", w.level, k.key);
                assert!(!std::mem::replace(&mut taken[w.map.nr(t)], true), "{}: two buildings at {t:?}", w.level);
            }
        }
        for (_, f) in w.fields.iter() {
            for t in w.covered(f.middle(), f.size()) {
                let vent_in_use = f.good == Good::Glow && f.used_by.is_some();
                assert!(vent_in_use || !taken[w.map.nr(t)], "{}: something stands on a field at {t:?}", w.level);
            }
            let reach = w.map.tiles().any(|t| t.far(f.at) <= 28 && dry[w.map.nr(t)]);
            assert!(reach || w.level == "m3vit", "{}: nobody gets to the field at {:?}", w.level, f.at);
        }
    }
}
/// Every main building has all its salt and a vent at the right distance, and every base a place for a main building.
#[test]
fn bases_are_complete() {
    for w in all().iter().filter(|w| w.level != "arena" && w.level != "showcase") {
        let seats = w.players.len();
        for s in w.map.starts.iter().take(seats) {
            let middle = middle_of(*s, (4, 4));
            let near = |good: Good, least: i32, most: i32| {
                w.fields.iter().filter(|(_, f)| f.good == good && (least..=most).contains(&(f.middle().dist(middle) * 10 / ONE))).count()
            };
            assert_eq!((near(Good::Salt, 60, 70), near(Good::Glow, 60, 80)), (8, 1), "{} {s:?}", w.level);
        }
        let workers = w.units.iter().filter(|(_, u)| u.radius < ONE / 2 && u.player == PlayerId(0) && !u.orders.is_empty()).count();
        assert!(workers == 5 || w.players[0].people == People::Brine, "{}: {workers}", w.level);
    }
}
#[test]
fn winning_losing_and_saving() {
    let rules = rules();
    let mut w = start(&usual("fourtides", 1), &rules);
    let mut out = Vec::new();
    step(&mut w, &rules, &mut out);
    assert!(out.is_empty() && w.over.is_none());
    let raze = |w: &mut World, p: u8| {
        for (_, u) in w.units.iter_mut().filter(|(_, u)| u.player == PlayerId(p) && u.radius >= ONE) {
            u.gone = Some(Gone::Killed(PlayerId(0)));
        }
        let mut out = Vec::new();
        step(w, &rules, &mut out);
        w.end(&rules);
        out
    };
    assert_eq!(raze(&mut w, 2), [Event::Out { player: PlayerId(2) }]);
    assert!(w.units.iter().all(|(_, u)| u.player != PlayerId(2)), "its workers leave the map");
    raze(&mut w, 3);
    assert_eq!(raze(&mut w, 1), [Event::Out { player: PlayerId(1) }, Event::Over { team: 0 }]);
    assert_eq!(w.over, Some(0));
    let bytes = save(&w);
    let back = load(&bytes).expect("reads its own save");
    assert_eq!(save(&back), bytes);
    assert!(load(b"[0,{}]").is_err() && load(b"").is_err() && load(&bytes[..bytes.len() / 2]).is_err());

    // Surrender, and an arena that waits for the last team.
    let mut w = start(&usual("twinbay", 1), &rules);
    w.now.push(Command { tick: 0, by: PlayerId(0), units: Vec::new(), what: What::Surrender });
    step(&mut w, &rules, &mut Vec::new());
    assert_eq!(w.over, Some(1));
    let mut w = start(&usual("arena", 1), &rules);
    for p in [1, 2] {
        step(&mut w, &rules, &mut Vec::new());
        assert_eq!(w.over, None);
        w.units.iter_mut().filter(|(_, u)| u.player == PlayerId(p)).for_each(|(_, u)| u.gone = Some(Gone::Killed(PlayerId(0))));
    }
    step(&mut w, &rules, &mut Vec::new());
    assert_eq!(w.over, Some(0));
}

#[test]
fn all_out_in_the_same_tick_is_a_draw() {
    let rules = rules();
    let mut w = start(&usual("fourtides", 1), &rules);
    for (_, u) in w.units.iter_mut().filter(|(_, u)| u.radius >= ONE) {
        u.gone = Some(Gone::Killed(PlayerId(0)));
    }
    let mut out = Vec::new();
    step(&mut w, &rules, &mut out);
    assert_eq!(w.over, Some(DRAW), "nobody won");
    assert_eq!(out.last(), Some(&Event::Over { team: DRAW }));
    let back = load(&save(&w)).expect("a draw is saved and loaded");
    assert_eq!(back.over, Some(DRAW));
}
