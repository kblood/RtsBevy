//! Groups against each other on flat ground: numbers for the balance.

use crate::{
    args::{Args, side_by_side},
    story::{Story, clock},
};
use sg_contract::*;
use sg_sim::duel::{self, Group};

pub fn duel(rules: &Rules, args: &Args) -> Result<bool, String> {
    let [a, b] = args.words("--duel") else { return Err("--duel \"10 rivet\" \"14 nipper\"".into()) };
    let (a, b) = (duel::read(rules, a)?, duel::read(rules, b)?);
    let price = |g: &Group| g.iter().map(|(n, k)| *n as i32 * duel::worth(rules, *k)).sum::<i32>() / 10;
    println!("{} ({} salt)  against  {} ({} salt)", named(rules, &a), price(&a), named(rules, &b), price(&b));
    let learnt = args.number("--learnt", 0) as u8;
    let games = args.number("--games", 4).max(1);
    let seed = u64::from(args.number("--seed", 1));
    let mut sum = 0;
    for nr in 0..games {
        let mut story = Story::default();
        // Every second time they change sides.
        let turned = nr % 2 == 1;
        let sides = if turned { [&b, &a] } else { [&a, &b] };
        let r = duel::fight(rules, sides, seed + u64::from(nr), learnt, |w, e| story.hear(w, rules, e));
        if args.flag("--story") {
            story.lines().iter().for_each(|l| println!("{l}"));
        }
        let (first, second) = if turned { (1, 0) } else { (0, 1) };
        sum += r.left[first] - r.left[second];
        let alive = |i: usize| r.alive[i].iter().map(|(k, n)| (*n, *k)).collect::<Group>();
        let end = match r.winner {
            Some(i) if i == first => format!("the first wins with {} % left: {}", r.left[i], named(rules, &alive(i))),
            Some(i) => format!("the second wins with {} % left: {}", r.left[i], named(rules, &alive(i))),
            None => format!("no end: {} % and {} % left", r.left[first], r.left[second]),
        };
        println!("  seed {}, {}: {end}", seed + u64::from(nr), clock(r.ticks));
    }
    println!("on average {:+} (100: the first unhurt, -100: the second)", sum / games as i32);
    Ok(true)
}
fn named(rules: &Rules, g: &Group) -> String {
    let all: Vec<String> = g.iter().map(|(n, k)| format!("{n} {}", rules.kind(*k).key)).collect();
    all.join(", ")
}

/// One row for each unit, one column for each it meets: +60 means the row wins with 60 % of its value left.
pub fn net(rules: &Rules, args: &Args) -> Result<bool, String> {
    let all: Vec<KindId> = rules.ids().filter(|k| duel::fights(rules.kind(*k))).collect();
    let wanted = args.words("--net");
    if let Some(bad) = wanted.iter().find(|n| !all.iter().any(|k| rules.kind(*k).key == n.as_str())) {
        return Err(format!("no fighting unit {bad}"));
    }
    let rows: Vec<KindId> = all.iter().copied().filter(|k| wanted.is_empty() || wanted.iter().any(|n| n == rules.kind(*k).key)).collect();
    let learnt = args.number("--learnt", 0) as u8;
    let mut pairs: Vec<(KindId, KindId)> = Vec::new();
    for a in &rows {
        for b in all.iter().filter(|b| rules.kind(**b).people != rules.kind(*a).people) {
            if !pairs.contains(&(*b, *a)) {
                pairs.push((*a, *b));
            }
        }
    }
    let told = side_by_side(pairs.len(), args.threads(), |nr| {
        let (a, b) = pairs[nr];
        let (n, m) = duel::fair(rules, a, b);
        let (ga, gb) = (vec![(n, a)], vec![(m, b)]);
        let one = duel::fight(rules, [&ga, &gb], 1, learnt, |_, _| {});
        let two = duel::fight(rules, [&gb, &ga], 2, learnt, |_, _| {});
        (n, m, (one.score() - two.score()) / 2, (one.ticks + two.ticks) / 2 / HZ)
    });
    if args.flag("--long") {
        println!("unit,number,against,number,score,seconds");
        for ((a, b), (n, m, score, s)) in pairs.iter().zip(&told) {
            println!("{},{n},{},{m},{score},{s}", rules.kind(*a).key, rules.kind(*b).key);
        }
        return Ok(true);
    }
    let score = |a: KindId, b: KindId| {
        pairs.iter().zip(&told).find_map(|(p, t)| {
            if *p == (a, b) {
                Some(t.2)
            } else if *p == (b, a) {
                Some(-t.2)
            } else {
                None
            }
        })
    };
    println!("unit,{},mean", all.iter().map(|k| rules.kind(*k).key).collect::<Vec<_>>().join(","));
    for a in &rows {
        let cells: Vec<Option<i32>> = all.iter().map(|b| score(*a, *b)).collect();
        let known: Vec<i32> = cells.iter().flatten().copied().collect();
        let mean = known.iter().sum::<i32>() / known.len().max(1) as i32;
        let cells: Vec<String> = cells.iter().map(|c| c.map_or(String::new(), |c| c.to_string())).collect();
        println!("{},{},{mean}", rules.kind(*a).key, cells.join(","));
    }
    Ok(true)
}

/// What a unit gives for its price: damage a second of its best weapon, health, both for 100 Salt.
pub fn prices(rules: &Rules) {
    println!("unit,price,health,damage a second,reach,speed,health for 100,damage for 100");
    for id in rules.ids().filter(|k| duel::fights(rules.kind(*k))) {
        let k = rules.kind(id);
        let price = duel::worth(rules, id);
        let hp = k.hp + k.shield;
        let dps = k.weapons.iter().map(|x| x.damage * HZ as i32 * 10 / x.pause.max(1) as i32).max().unwrap_or(0);
        let reach = k.weapons.iter().map(|x| x.reach).max().unwrap_or(0);
        println!(
            "{},{},{hp},{}.{},{}.{},{},{},{}",
            k.key,
            price / 10,
            dps / 10,
            dps % 10,
            reach / ONE,
            reach % ONE * 10 / ONE,
            k.speed * HZ as i32 * 100 / ONE,
            hp * 1000 / price,
            dps * 100 / price
        );
    }
}
