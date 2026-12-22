mod duel;
mod opening;

use super::*;
use sg_contract::*;

fn key(r: &Rules, id: KindId) -> &'static str {
    r.kind(id).key
}

/// The first word of every row in the tables of units and buildings.
fn roster() -> Vec<(People, bool, String, String)> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/ROSTER.md")).expect("the roster");
    let (mut found, mut people, mut units) = (Vec::new(), None, true);
    for line in text.lines() {
        if line.starts_with("## ") {
            units = line.starts_with("## Units");
            people = None;
        }
        if let Some(head) = line.strip_prefix("### ") {
            people = Some(match &head[..3] {
                "Rig" => People::Rig,
                "Bri" => People::Brine,
                _ => People::Vit,
            });
        }
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        if let (Some(p), true) = (people, cells.len() > 3)
            && cells[1] != "id"
            && !cells[1].starts_with('-')
        {
            found.push((p, units, cells[1].to_owned(), cells[2].to_owned()));
        }
    }
    found
}

#[test]
fn everybody_in_the_roster_has_a_row() {
    let r = rules();
    let roster = roster();
    assert_eq!(roster.iter().filter(|x| x.1).count(), 42);
    assert_eq!(roster.iter().filter(|x| !x.1).count(), 30);
    assert_eq!(r.kinds.len(), 72);
    // Units first, each half in the order of the roster: `made_by` and all lists of buttons follow it.
    for (row, k) in roster.iter().zip(&r.kinds) {
        assert_eq!((row.0, row.1, row.2.as_str(), row.3.as_str()), (k.people, k.size.is_none(), k.key, k.name[0]));
    }
    for k in &r.kinds {
        assert!(k.name.iter().chain(&k.about).all(|w| w.len() > 2), "{}: words are missing", k.key);
        assert!(k.hp > 0 && k.radius > 0 && k.sight > 0 && k.brood > 0, "{}", k.key);
        assert_eq!(k.shield > 0, k.people == People::Vit, "{}", k.key);
        assert_eq!(k.flies, k.moves == Moves::Flies, "{}", k.key);
        assert!(k.size.is_some() || k.speed > 0 && k.room > 0, "{}", k.key);
        for (i, w) in k.weapons.iter().enumerate() {
            assert!(w.windup < w.pause && w.damage > 0 && w.reach > w.least && (w.ground || w.air), "{} weapon {i}", k.key);
        }
        for a in &k.abilities {
            let rule = r.ability(*a).unwrap_or_else(|| panic!("no rule for {a:?}"));
            // A new one has half of its energy, and gets 0.7 a second. All tricks work at once; only the Sweep has to wait, a minute at most.
            let waits = if *a == Ability::Sweep { 42 } else { 0 };
            assert!(rule.energy <= k.energy / 2 + waits, "{}: {a:?} comes too late", k.key);
        }
    }
}

#[test]
fn the_tree_of_needs_has_an_end() {
    let r = rules();
    let mut can: Vec<KindId> = People::ALL.iter().flat_map(|p| [r.main_of(*p), r.worker_of(*p)]).collect();
    loop {
        let more: Vec<KindId> = r
            .ids()
            .filter(|id| {
                let k = r.kind(*id);
                let from = k.made_by.iter().chain(&k.needs).chain(&k.fused_of);
                !can.contains(id) && from.clone().count() > 0 && from.clone().all(|n| can.contains(n) && r.kind(*n).people == k.people)
            })
            .collect();
        if more.is_empty() {
            break;
        }
        can.extend(more);
    }
    let never: Vec<_> = r.ids().filter(|id| !can.contains(id)).map(|id| key(&r, id)).collect();
    assert_eq!(never, ["reef"], "only the reef is made by nobody: a Siphon becomes it");
    for id in r.ids() {
        let k = r.kind(id);
        match (k.made_by, k.size) {
            (Some(by), Some(_)) => assert!(r.kind(by).worker, "{}", k.key),
            (Some(by), None) => assert!(r.kind(by).size.is_some(), "{}", k.key),
            (None, _) => assert!(k.key == "reef" || !k.fused_of.is_empty(), "{}", k.key),
        }
        // Fused ones cost what their shards cost, in goods and in light.
        if !k.fused_of.is_empty() {
            assert_eq!(k.room, k.fused_of.iter().map(|s| r.kind(*s).room).sum::<i32>(), "{}", k.key);
        }
    }
    for u in &r.upgrades {
        assert!(can.contains(&u.at) && u.needs.iter().all(|n| can.contains(n)), "{}", u.key);
        assert!(r.kind(u.at).people == u.people && u.levels > 0 && u.salt > 0 && u.time > 0, "{}", u.key);
    }
    for p in People::ALL {
        assert!((5..=7).contains(&r.upgrades.iter().filter(|u| u.people == p).count()));
    }
}

#[test]
fn hotkeys_on_one_card_differ() {
    let r = rules();
    let differ = |what: &str, mut keys: Vec<char>| {
        keys.sort_unstable();
        assert!(keys.iter().all(char::is_ascii_uppercase), "{what}: {keys:?}");
        assert!(keys.windows(2).all(|k| k[0] != k[1]), "{what}: {keys:?}");
    };
    for id in r.ids() {
        let k = r.kind(id);
        let mut card: Vec<char> = r.made_by(id).map(|m| r.kind(m).hotkey).collect();
        card.extend(r.upgrades.iter().filter(|u| u.at == id).map(|u| u.hotkey));
        card.extend(k.abilities.iter().filter_map(|a| r.ability(*a)).map(|a| a.hotkey));
        card.extend(if k.size.is_some() { keys::BUILDINGS.to_vec() } else { keys::UNITS.to_vec() });
        differ(k.key, card);
    }
    // A mixed group shows the abilities of all its units, and what its shards can become.
    for p in People::ALL {
        let units = || r.kinds.iter().filter(|k| k.people == p && k.size.is_none());
        let mut abilities: Vec<Ability> = units().flat_map(|k| k.abilities.clone()).collect();
        abilities.sort_unstable();
        abilities.dedup();
        let mut card: Vec<char> = abilities.iter().filter_map(|a| r.ability(*a)).map(|a| a.hotkey).collect();
        card.extend(units().filter(|k| !k.fused_of.is_empty()).map(|k| k.hotkey));
        card.extend(keys::UNITS);
        differ(&format!("army of {p:?}"), card);
    }
}

#[test]
fn hides_moves_and_reaches_flyers_as_the_roster_says() {
    let r = rules();
    let those = |f: &dyn Fn(&Kind) -> bool| r.kinds.iter().filter(|k| f(k)).map(|k| k.key).collect::<Vec<_>>();
    assert_eq!(those(&|k| k.moves == Moves::Swims), ["nipper", "volt", "courser", "nautilus", "leviathan"]);
    assert_eq!(those(&|k| k.moves == Moves::Climbs), ["kettle", "inkweaver", "facet"]);
    assert_eq!(those(&|k| k.flies), ["gull", "dredger", "puffer", "manta", "lantern", "flare", "rosewindow"]);
    assert_eq!(those(&|k| k.hides), ["lookout", "angler", "amaranth"]);
    assert_eq!(those(&|k| k.sees_hidden), ["lantern", "facet", "signal", "stinger", "oculus"]);
    assert_eq!(
        those(&|k| k.weapons.iter().any(|w| w.air)),
        [
            "rivet",
            "lookout",
            "kettle",
            "gull",
            "snapper",
            "volt",
            "manta",
            "glint",
            "flare",
            "aurora",
            "rosewindow",
            "nailpost",
            "stinger",
            "oculus"
        ]
    );
    // Siege stands further off than any tower shoots, and every tower sees as far as it shoots.
    let reach = |key: &str| r.kind(r.named(key)).weapons.iter().map(|w| w.reach).max().unwrap_or(0);
    for siege in ["piledriver", "nautilus", "sunlance"] {
        assert!(["nailpost", "stinger", "oculus"].iter().all(|t| reach(siege) >= reach(t) + 2 * ONE), "{siege}");
    }
    assert!(r.kinds.iter().filter(|k| k.size.is_some()).all(|k| k.weapons.iter().all(|w| w.reach < k.sight * ONE)));
}

#[test]
fn every_level_of_every_upgrade_is_felt() {
    let r = rules();
    for (i, up) in r.upgrades.iter().enumerate() {
        let mut by = Player { people: up.people, focus: Focus::Ward, ..Player::default() };
        for id in r.ids().filter(|id| r.kind(*id).people == up.people && r.kind(*id).size.is_none() && !r.kind(*id).worker) {
            let u = Unit { kind: id, ..Unit::default() };
            let sum = |by: &Player| {
                let of = |f: &dyn Fn(&Weapon) -> i32| r.kind(id).weapons.iter().map(f).collect::<Vec<_>>();
                (of(&|w| r.damage_of(&u, by, w)), r.armour_of(&u, by), of(&|w| r.reach_of(&u, by, w)))
            };
            for level in 0..up.levels {
                by.learnt = vec![0; r.upgrades.len()];
                by.learnt[i] = level;
                let before = sum(&by);
                by.learnt[i] = level + 1;
                let after = sum(&by);
                let mine = match up.gain {
                    Gain::Damage { air, .. } if air == r.kind(id).flies => before.0.iter().zip(&after.0).all(|(a, b)| b > a),
                    Gain::Armour { air, .. } if air == r.kind(id).flies => after.1 == before.1 + 1,
                    Gain::Reach { kind, .. } if kind == id => after.2 > before.2,
                    _ => before == after,
                };
                assert!(mine, "{} level {} for {}", up.key, level + 1, key(&r, id));
            }
        }
    }
}

#[test]
fn the_models_are_there_and_agree_with_the_blows() {
    let r = rules();
    let assets = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets"));
    for (k, sheet) in r.kinds.iter().zip(sheets(assets, &r)) {
        let Some(sheet) = sheet else { continue };
        // The first of a clip; the small guns of Old Bertha share the cannon's.
        for w in
            k.weapons.iter().enumerate().filter(|(i, w)| k.weapons[..*i].iter().all(|v| v.clip != w.clip || k.key == "kettle")).map(|x| x.1)
        {
            let name = if w.clip == Clip::SetAttack { "set_attack" } else { "attack_a" };
            let Some(hit) = sheet.attacks.get(name).and_then(|a| a.hit_at.first()) else { continue };
            // No blow cuts off the one before.
            let length = sheet.clips.get(name).map_or(0.0, |c| f64::from(c.seconds));
            assert!(
                f64::from(w.pause) / f64::from(HZ) >= length - 0.051,
                "{}: {name} lasts {length} s, the pause {} ticks",
                k.key,
                w.pause
            );
            // A tenth of a second is seen.
            let off = (f64::from(*hit) - f64::from(w.windup) / f64::from(HZ)).abs();
            assert!(off < 0.11, "{}: {name} strikes at {hit} s, the rules say {} ticks", k.key, w.windup);
        }
    }
}
