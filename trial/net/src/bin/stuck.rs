//! One unit that stands still in a computer war, followed tick by tick: the same game as `match` (every seat a computer, the
//! same seats and seed), from `from` to `to` seconds. Printed every `every` ticks for the unit and for those within three tiles.
//! `stuck <level> <peoples,csv> <seed> <unit id> <from s> <to s> [every ticks]`
//! At the end a summary over every tick of the window: how often its order, its goal or its group changed, which clips it
//! was in, the most ticks it could not go on (`walk.stuck`), how far it got from where it stood at `from`, and how many ticks
//! it stood on the same spot with an order to go. That tells the kinds apart: a goal that is changed again and again shows many
//! changes; a unit wedged between others shows a long `stuck` with few changes.
use sg_contract::*;
use sg_sim::step_with;
use std::collections::BTreeSet;

fn people(word: &str) -> People {
    match word {
        "brine" => People::Brine,
        "vit" => People::Vit,
        _ => People::Rig,
    }
}

/// The name of an order without its numbers.
fn kind_of(o: Option<&Order>) -> String {
    o.map_or_else(|| "none".into(), |o| format!("{o:?}").split(['(', ' ']).next().unwrap_or_default().to_string())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [level, peoples, seed, unit, from, to, ..] = args.as_slice() else {
        eprintln!("stuck <level> <peoples,csv> <seed> <unit id> <from s> <to s> [every ticks]");
        return;
    };
    let every: u32 = args.get(6).and_then(|s| s.parse().ok()).unwrap_or(HZ * 2);
    let rules = sg_rules::rules();
    let names: Vec<People> = peoples.split(',').map(people).collect();
    let known = sg_maps::levels().into_iter().find(|l| l.key == level.as_str()).expect("a known level");
    let many = names.len().max(usize::from(known.seats));
    let seats = (0..many).map(|i| Seat { people: names[i % names.len()], team: i as u8, computer: Some(Skill::Even) }).collect();
    let setup = Setup { level: level.clone(), seed: seed.parse().expect("a seed"), seats };
    let mut w = sg_maps::start(&setup, &rules);
    let id = UnitId(unit.parse().expect("a unit id"));
    let (from, to): (u32, u32) = (from.parse::<u32>().expect("from") * HZ, to.parse::<u32>().expect("to") * HZ);
    let (mut last_order, mut last_go, mut last_group) = (String::new(), String::new(), u8::MAX);
    let (mut order_changes, mut go_changes, mut group_changes) = (0u32, 0u32, 0u32);
    let mut orders_seen: BTreeSet<String> = BTreeSet::new();
    let mut groups: BTreeSet<u8> = BTreeSet::new();
    let mut clips: BTreeSet<String> = BTreeSet::new();
    let (mut max_stuck, mut stood_ticks, mut start_at, mut max_away) = (0u32, 0u32, None::<Pos>, 0i32);
    let mut last_at: Option<Pos> = None;
    while w.over.is_none() && w.tick < to {
        step_with(&mut w, &rules, |_| {});
        if w.tick < from {
            continue;
        }
        let Some(u) = w.units.get(id) else {
            if w.tick.is_multiple_of(secs(10)) {
                println!("tick {}: unit {} is not there", w.tick, unit);
            }
            continue;
        };
        let (order, go) = (kind_of(u.order()), format!("{:?}", u.go));
        let go_name = go.split(['(', ' ']).next().unwrap_or_default().to_string();
        if order != last_order {
            order_changes += 1;
            last_order.clone_from(&order);
        }
        if go_name != last_go.split(['(', ' ']).next().unwrap_or_default() {
            go_changes += 1;
        }
        last_go.clone_from(&go);
        if u.mind.group != last_group {
            group_changes += 1;
            last_group = u.mind.group;
        }
        groups.insert(u.mind.group);
        clips.insert(format!("{:?}", u.clip));
        orders_seen.insert(format!("{:?}", u.order()).chars().take(40).collect());
        max_stuck = max_stuck.max(u.walk.stuck);
        let at0 = *start_at.get_or_insert(u.at);
        max_away = max_away.max(u.at.dist(at0) / ONE);
        if last_at.is_some_and(|p| p.dist(u.at) <= ONE / 2) && !matches!(u.go, Go::Stay) {
            stood_ticks += 1;
        }
        last_at = Some(u.at);
        if !w.tick.is_multiple_of(every) {
            continue;
        }
        let k = rules.kind(u.kind).key;
        let wk = &u.walk;
        println!(
            "t{:>6} {k} {} p{} grp {} n {} at {},{} clip {:?} order {:?} go {:?} | stuck {} there {} of {:?} tile {},{} way {},{} rest {} best {} side {} direct {} short {} shared {} slips {} through {}",
            w.tick,
            unit,
            u.player.0,
            u.mind.group,
            u.orders.len(),
            u.at.tile().x,
            u.at.tile().y,
            u.clip,
            u.order(),
            u.go,
            wk.stuck,
            wk.there,
            wk.of,
            wk.tile.x,
            wk.tile.y,
            wk.way.tile().x,
            wk.way.tile().y,
            wk.rest,
            wk.best,
            wk.side,
            wk.direct,
            wk.short,
            wk.shared,
            wk.slips,
            wk.through
        );
        for (nid, n) in w.units.iter() {
            if nid == id || !n.here() || n.at.dist(u.at) > ONE * 3 {
                continue;
            }
            println!(
                "      near {} {} p{} at {},{} clip {:?} order {:?} go {:?} stuck {} way {},{}",
                rules.kind(n.kind).key,
                nid.0,
                n.player.0,
                n.at.tile().x,
                n.at.tile().y,
                n.clip,
                n.order(),
                n.go,
                n.walk.stuck,
                n.walk.way.tile().x,
                n.walk.way.tile().y
            );
        }
    }
    println!(
        "summary {}..{} ticks: order changes {order_changes} (kinds {:?}), go kind changes {go_changes}, group changes {group_changes} (groups {:?}), clips {:?}, max walk.stuck {max_stuck}, ticks on the same spot with a goal {stood_ticks}, furthest from start {max_away} tiles",
        from,
        to,
        orders_seen.iter().map(|s| s.split(['(', ' ']).next().unwrap_or_default()).collect::<BTreeSet<_>>(),
        groups,
        clips
    );
    println!("end at tick {} over {:?}", w.tick, w.over);
}
