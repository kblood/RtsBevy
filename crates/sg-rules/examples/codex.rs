//! Prints everything `rules()` knows as JSON, in plain units: metres, tiles, seconds. For `viewer/build.mjs`, so the web page never goes stale.
//!   cargo run -p sg-rules --example codex > codex.json

use serde_json::{Value, json};
use sg_contract::*;
use sg_rules::{rules, words, worth};

fn tiles(parts: i32) -> f64 {
    (f64::from(parts) * 100.0 / f64::from(ONE)).round() / 100.0
}
/// Parts a tick -> tiles a second.
fn pace(parts: i32) -> f64 {
    (f64::from(parts) * f64::from(HZ) * 20.0 / f64::from(ONE)).round() / 20.0
}
fn seconds(ticks: u32) -> f64 {
    f64::from(ticks) / f64::from(HZ)
}
/// Enums go out by their Rust name; the page has the words for them and its build fails if one is missing.
fn tag(x: impl std::fmt::Debug) -> String {
    format!("{x:?}")
}
/// "\0" and blanks mean: no key.
fn key(c: char) -> Value {
    if c.is_ascii_graphic() { json!(c.to_string()) } else { Value::Null }
}

fn weapon(w: &Weapon) -> Value {
    json!({
        "shot": tag(w.shot), "damage": w.damage, "bonus": w.bonus.map(|(b, more)| json!({ "body": tag(b), "damage": more })),
        "reach": tiles(w.reach), "least": tiles(w.least), "pause": seconds(w.pause), "windup": seconds(w.windup), "speed": pace(w.speed),
        "splash": tiles(w.splash), "line": w.line, "jumps": w.jumps, "ground": w.ground, "air": w.air, "when": tag(w.when),
        "afflicts": w.afflicts.map(|(a, ticks)| json!({ "what": tag(a), "seconds": seconds(ticks) })),
    })
}

fn kind(r: &Rules, id: KindId) -> Value {
    let k = r.kind(id);
    let keys = |ids: &[KindId]| ids.iter().map(|i| r.kind(*i).key).collect::<Vec<_>>();
    let made: Vec<_> = r.made_by(id).collect();
    let (salt, glow) = worth(r, id);
    let mut v = json!({
        "key": k.key, "people": tag(k.people), "name": k.name, "about": k.about, "hotkey": key(k.hotkey), "body": tag(k.body),
        "hp": k.hp, "shield": k.shield, "armour": k.armour, "salt": k.salt, "glow": k.glow, "worth": [salt, glow],
        "room": k.room, "gives_room": k.gives_room, "time": seconds(k.time), "brood": k.brood, "radius": tiles(k.radius),
        "size": k.size.map(|(w, d)| [w, d]), "speed": pace(k.speed), "sight": k.sight, "moves": tag(k.moves),
        "weapons": k.weapons.iter().map(weapon).collect::<Vec<_>>(), "abilities": k.abilities.iter().map(tag).collect::<Vec<_>>(),
        "energy": k.energy, "made_by": k.made_by.map(|b| r.kind(b).key), "makes": keys(&made), "needs": keys(&k.needs),
        "fused_of": keys(&k.fused_of), "bulk": k.bulk, "holds": k.holds, "crewed_by": k.crewed_by, "wets": k.wets,
    });
    let marks = [
        ("worker", k.worker),
        ("crew", k.crew),
        ("machine", k.machine),
        ("sees_hidden", k.sees_hidden),
        ("hides", k.hides),
        ("open_hatches", k.open_hatches),
        ("on_vent", k.on_vent),
        ("main", k.main),
        ("relay", k.relay),
        ("needs_wet", k.needs_wet),
    ];
    v["marks"] = json!(marks.iter().filter(|m| m.1).map(|m| m.0).collect::<Vec<_>>());
    v
}

fn upgrade(r: &Rules, u: &Upgrade) -> Value {
    json!({
        "key": u.key, "people": tag(u.people), "name": u.name, "about": u.about, "hotkey": key(u.hotkey), "at": r.kind(u.at).key,
        "needs": u.needs.iter().map(|n| r.kind(*n).key).collect::<Vec<_>>(), "salt": u.salt, "glow": u.glow, "time": seconds(u.time),
        "levels": u.levels,
    })
}

fn ability(a: &AbilityRule) -> Value {
    json!({
        "key": tag(a.ability), "name": a.name, "about": a.about, "hotkey": key(a.hotkey), "energy": a.energy, "rest": seconds(a.rest),
        "reach": tiles(a.reach), "aim": tag(a.aim),
    })
}

fn main() {
    let r = rules();
    let peoples = People::ALL.map(|p| {
        json!({ "key": tag(p), "name": words::people_name(p), "about": words::people_about(p), "room": words::room_name(p),
            "main": r.kind(r.main_of(p)).key, "worker": r.kind(r.worker_of(p)).key })
    });
    let focus = [Focus::Kiln, Focus::Ward, Focus::Edge]
        .map(|f| json!({ "key": tag(f), "name": words::focus_name(f), "about": words::focus_about(f) }));
    let ages = [0, 1, 2].map(words::age_name);
    let all = json!({
        "tile_metres": 2,
        "goods": [words::good_name(Good::Salt), words::good_name(Good::Glow)],
        "ages": ages,
        "tide": { "low": seconds(LOW_TIDE), "high": seconds(HIGH_TIDE) },
        "peoples": peoples,
        "focus": focus,
        "kinds": r.ids().map(|id| kind(&r, id)).collect::<Vec<_>>(),
        "upgrades": r.upgrades.iter().map(|u| upgrade(&r, u)).collect::<Vec<_>>(),
        "abilities": r.abilities.iter().map(ability).collect::<Vec<_>>(),
    });
    println!("{all}");
}
