//! Whole games of computer players against each other. `cargo test -p sg-mind --test games -- --nocapture` tells their story;
//! GAMES="rig,brine,sharp,20,3 vit,vit,even,30,1": peoples, skill, minutes, seed.

use sg_contract::*;

fn seat(word: &str, skill: Skill, team: u8) -> Seat {
    let people = match word {
        "brine" => People::Brine,
        "vit" => People::Vit,
        _ => People::Rig,
    };
    Seat { people, team, computer: Some(skill) }
}

/// A line for each player: what he has and does.
fn line(w: &World, rules: &Rules, p: PlayerId) -> String {
    let mut count: Vec<(&str, i32)> = Vec::new();
    for (_, u) in w.units.iter().filter(|(_, u)| u.player == p) {
        let key = rules.kind(u.kind).key;
        match count.iter_mut().find(|c| c.0 == key) {
            Some(c) => c.1 += 1,
            None => count.push((key, 1)),
        }
    }
    let all: Vec<String> = count.iter().map(|(k, n)| format!("{n} {k}")).collect();
    let (x, m) = (w.player(p), &w.minds[usize::from(p.0)]);
    let goal = m.attacking.map_or("-".into(), |g| format!("{},{}{}", g.x / ONE, g.y / ONE, if m.charge { "!" } else { "" }));
    format!(
        "  {} {:?} step {} salt {} glow {} room {}/{} learnt {} wave {} to {goal} made {} lost {} razed {} | {}",
        p.0,
        x.people,
        m.step,
        x.salt,
        x.glow,
        x.room_used,
        x.room,
        x.learnt.iter().map(|n| u32::from(*n)).sum::<u32>(),
        m.waves,
        x.tally.made,
        x.tally.lost,
        x.tally.razed,
        all.join(", ")
    )
}

fn play(game: &str) -> World {
    let rules = sg_rules::rules();
    let words: Vec<&str> = game.split(',').collect();
    let word = |i: usize| words.get(i).copied().unwrap_or("");
    let skill = match word(2) {
        "calm" => Skill::Calm,
        "sharp" => Skill::Sharp,
        _ => Skill::Even,
    };
    let minutes: u32 = word(3).parse().unwrap_or(8);
    let setup = Setup { level: "twinbay".into(), seed: word(4).parse().unwrap_or(1), seats: vec![seat(word(0), skill, 0), seat(word(1), skill, 1)] };
    let mut w = sg_maps::start(&setup, &rules);
    println!("== {game}");
    let mut refused: Vec<(PlayerId, Refusal, u32)> = Vec::new();
    while w.over.is_none() && w.tick < secs(60 * minutes) {
        for e in sg_sim::step(&mut w, &rules) {
            if let Event::Refused { player, why } = e {
                match refused.iter_mut().find(|r| (r.0, r.1) == (player, why)) {
                    Some(r) => r.2 += 1,
                    None => refused.push((player, why, 1)),
                }
            }
        }
        if w.tick.is_multiple_of(secs(60)) {
            println!("{} min, plans {:?}, refused {refused:?}", w.tick / secs(60), w.player_ids().map(|p| sg_mind::plan_name(&w, p)).collect::<Vec<_>>());
            refused.clear();
            w.player_ids().for_each(|p| println!("{}", line(&w, &rules, p)));
        }
    }
    println!("over {:?} after {} s", w.over, w.tick / HZ);
    w
}

#[test]
fn everybody_gets_an_economy_and_an_army() {
    let games = std::env::var("GAMES").unwrap_or_else(|_| "rig,brine,even,7,1 vit,rig,sharp,7,2".into());
    for game in games.split_whitespace() {
        let w = play(game);
        for p in w.player_ids().filter(|_| w.over.is_none()) {
            let t = &w.player(p).tally;
            assert!(t.built >= 5 && t.made >= 18, "{game}: player {} has built {} and made {}", p.0, t.built, t.made);
        }
    }
}
