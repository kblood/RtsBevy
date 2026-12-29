//! What every player begins with.

use sg_contract::*;

/// The place of a player before anybody lives there.
#[derive(Clone, Debug)]
pub struct Home {
    pub at: Tile,
    pub salt: Vec<FieldId>,
}
pub const WORKERS: usize = 5;
pub const SALT: i32 = 50;

/// The players of a setup, with nothing on the map.
pub fn seat(w: &mut World, setup: &Setup, seats: &[Seat], rules: &Rules) {
    w.seed = setup.seed;
    w.tide = Tide { turns: LOW_TIDE, ..Tide::default() };
    for s in seats {
        w.players.push(Player {
            people: s.people,
            team: s.team,
            computer: s.computer,
            salt: SALT,
            learnt: vec![0; rules.upgrades.len()],
            ..Player::default()
        });
        w.known.push(Known { tiles: vec![0; w.map.cells.len()], ..Known::default() });
        w.income.push(Income::default());
        w.minds.push(Mind::default());
    }
}
/// Main building, workers at their salt.
pub fn settle(w: &mut World, rules: &Rules, by: PlayerId, home: &Home) -> UnitId {
    let people = w.player(by).people;
    let main = building(w, rules, by, rules.main_of(people), home.at);
    let middle = home.at;
    let middle = Pos { x: i32::from(middle.x) * ONE, y: i32::from(middle.y) * ONE };
    let fields: Vec<(FieldId, Pos)> = home.salt.iter().filter_map(|id| Some((*id, w.fields.get(*id)?.middle()))).collect();
    // In an arc between house and salt.
    for i in 0..WORKERS {
        let Some((field, salt)) = fields.get(i * fields.len() / WORKERS).copied() else { continue };
        let at = middle.toward(salt, 3 * ONE + ONE / 2);
        let id = unit(w, rules, by, rules.worker_of(people), at, salt);
        // A Siphon that goes to the salt never comes back: its player decides how many may.
        if people != People::Brine
            && let Some(u) = w.units.get_mut(id)
        {
            u.orders.push(Order::Harvest(field));
        }
    }
    main
}
/// A finished building.
pub fn building(w: &mut World, rules: &Rules, by: PlayerId, kind: KindId, at: Tile) -> UnitId {
    let k = rules.kind(kind);
    let middle = middle_of(at, k.size.unwrap_or((1, 1)));
    // Looks at the middle of the map: a half turn of the map turns the face too.
    let centre = Pos { x: i32::from(w.map.wide) * ONE / 2, y: i32::from(w.map.high) * ONE / 2 };
    let id = unit(w, rules, by, kind, middle, centre);
    if k.on_vent {
        for (_, f) in w.fields.iter_mut().filter(|(_, f)| f.good == Good::Glow && f.middle() == middle) {
            f.used_by = Some(id);
        }
    }
    moisten(w, middle, k.wets);
    id
}
/// Somebody who has stood here for a while and looks at `look`.
pub fn unit(w: &mut World, rules: &Rules, by: PlayerId, kind: KindId, at: Pos, look: Pos) -> UnitId {
    let mut face = Pos { x: look.x - at.x, y: look.y - at.y };
    if face == Pos::default() {
        face.y = ONE;
    }
    let id = w.put(rules, NewUnit { face, ..NewUnit::of(kind, by, at) });
    if let Some(u) = w.units.get_mut(id) {
        u.clip = Clip::Idle;
    }
    id
}
/// Wet ground of the Brine as it is at low tide, so that the first picture is right; from the first tick on `sg-brine` keeps it.
fn moisten(w: &mut World, middle: Pos, tiles: i32) {
    if tiles == 0 {
        return;
    }
    let far = i64::from(tiles * ONE);
    for t in w.map.tiles() {
        let c = &w.map[t];
        if t.middle().dist2(middle) <= far * far && matches!(c.ground, Ground::Land | Ground::Basin) {
            w.map[t].wet = true;
        }
    }
}
/// Room used and given, before `sg-base` counts it for the first time.
pub fn count_room(w: &mut World, rules: &Rules) {
    for p in w.player_ids() {
        let mine = w.units.iter().filter(|(_, u)| u.player == p).map(|(_, u)| rules.kind(u.kind));
        let (used, room) = mine.fold((0, 0), |(used, room), k| (used + k.room, room + k.gives_room));
        let player = w.player_mut(p);
        (player.room_used, player.room) = (used, room.min(200));
    }
}
