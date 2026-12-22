//! The small map: one dot a tile, from the top left, x east and y south. For the HUD; it only reads.

use crate::ghosts;
use sg_contract::*;

type Dot = [i32; 3];

/// Colours of the players in sRGB, the same as `sg_view::COLOURS`.
pub const TEAM: [[u8; 3]; 4] = [[41, 115, 255], [242, 46, 41], [250, 191, 26], [77, 217, 89]];

/// Dry sand by level, lightest on top.
const LAND: [Dot; 4] = [[150, 128, 100], [176, 152, 118], [200, 178, 142], [222, 204, 172]];
const RAMP: Dot = [206, 170, 116];
const ROCK: Dot = [92, 84, 88];
const DEEP: Dot = [22, 52, 84];
/// A basin when the sea is out, and when it is in.
const MUD: Dot = [116, 112, 96];
const FLOOD: Dot = [48, 112, 140];
const WET: Dot = [40, 150, 142];
const SALT: Dot = [255, 196, 214];
const GLOW: Dot = [120, 255, 214];
const NIGHT: Dot = [14, 16, 30];
/// In thousandths: how much of the fog's colour lies over what was never seen, and over what was seen once.
const NEVER: i32 = 830;
const ONCE: i32 = 450;

fn mix(a: Dot, b: Dot, of_b: i32) -> Dot {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * of_b.clamp(0, 1000) / 1000)
}
fn team(p: PlayerId) -> Dot {
    TEAM[usize::from(p.0) % TEAM.len()].map(i32::from)
}

/// Width, height, dots in RGBA. `all_seeing`: without fog, for watching computers play and for the page after the game.
pub fn minimap(w: &World, rules: &Rules, player: PlayerId, all_seeing: bool) -> (usize, usize, Vec<[u8; 4]>) {
    let map = &w.map;
    let known = w.known.get(usize::from(player.0));
    let sight = |t: Tile| if all_seeing { 2 } else { known.and_then(|k| k.tiles.get(map.nr(t))).copied().unwrap_or(0) };
    let mut dots: Vec<Dot> = map
        .tiles()
        .map(|t| {
            let sight = sight(t);
            let ground = ground(map, t, w.tide.level, sight == 2);
            match sight {
                0 => mix(ground, NIGHT, NEVER),
                1 => mix(ground, NIGHT, ONCE),
                _ => ground,
            }
        })
        .collect();
    let mut put = |x: i32, y: i32, c: Dot| {
        if let Some(t) = map.at(x, y)
            && let Some(d) = dots.get_mut(map.nr(t))
        {
            *d = c;
        }
    };
    let mut stamp = |at: Tile, size: (u8, u8), c: Dot| footprint(at, size).for_each(|(x, y)| put(x, y, c));

    for (_, f) in w.fields.iter() {
        let seen = if map.holds(f.at) { sight(f.at) } else { 0 };
        if seen > 0 && f.left > 0 {
            let c = if f.good == Good::Salt { SALT } else { GLOW };
            stamp(f.at, f.size(), if seen == 1 { mix(c, NIGHT, ONCE) } else { c });
        }
    }
    if !all_seeing {
        for r in ghosts(w, player) {
            let size = rules.kind(r.kind).size.unwrap_or((1, 1));
            stamp(tile_of_middle(r.at, size), size, mix(team(r.player), NIGHT, ONCE));
        }
    }
    // Buildings first, then who walks between them, then one's own: they must never be covered.
    let layer = |u: &Unit| 2 * u8::from(u.player == player) + u8::from(rules.kind(u.kind).size.is_none());
    for now in 0..4 {
        for (_, u) in w.units.iter().filter(|(_, u)| u.here() && layer(u) == now) {
            if !all_seeing && !w.sees(player, u) {
                continue;
            }
            let k = rules.kind(u.kind);
            // The largest are two dots wide; troops shine a little brighter than houses.
            let (at, size) = match k.size {
                Some(size) => (tile_of_middle(u.at, size), size),
                None if k.body == Body::Huge => (tile_of_middle(u.at, (2, 2)), (2, 2)),
                None => (u.at.tile(), (1, 1)),
            };
            let c = team(u.player);
            stamp(at, size, if k.size.is_some() { c } else { mix(c, [255; 3], 250) });
        }
    }
    let dots = dots.into_iter().map(|d| [d[0] as u8, d[1] as u8, d[2] as u8, 255]).collect();
    (usize::from(map.wide), usize::from(map.high), dots)
}

/// Wet ground in the fog would give a Brine base away: only shown where one sees it.
fn ground(map: &Map, t: Tile, tide: i32, seen: bool) -> Dot {
    let Some(c) = map.get(t) else { return NIGHT };
    let mut dot = match c.ground {
        Ground::Deep => return DEEP,
        Ground::Rock => ROCK,
        Ground::Basin => mix(MUD, FLOOD, tide),
        Ground::Land if c.ramp => RAMP,
        Ground::Land => LAND[usize::from(c.level).min(LAND.len() - 1)],
    };
    if c.wet && seen {
        dot = mix(dot, WET, 550);
    }
    // Evening light from the north-west: cliffs show as a bright and a dark line.
    let lower = |dx: i32, dy: i32| {
        let next = map.at(i32::from(t.x) + dx, i32::from(t.y) + dy).and_then(|n| map.get(n));
        next.is_some_and(|n| n.level < c.level && !n.ramp)
    };
    if lower(1, 0) || lower(0, 1) {
        mix(dot, NIGHT, 450)
    } else if lower(-1, 0) || lower(0, -1) {
        mix(dot, [255; 3], 280)
    } else {
        dot
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sees_tile;

    #[test]
    fn dots_tell_fog_tide_and_teams() {
        let rules = sg_rules::rules();
        let mut map = Map::new(32, 24);
        map[Tile::new(3, 3)].ground = Ground::Basin;
        let players = vec![Player::default(), Player { team: 1, ..Player::default() }];
        let mut w = World { map, players, ..World::default() };
        w.put(&rules, NewUnit::of(rules.named("rivet"), PlayerId(0), Tile::new(4, 4).middle()));
        w.put(&rules, NewUnit::of(rules.named("nipper"), PlayerId(1), Tile::new(30, 20).middle()));
        crate::step(&mut w, &rules, &mut Vec::new());
        assert!(sees_tile(&w, PlayerId(0), Tile::new(3, 3)));
        let (wide, high, low) = minimap(&w, &rules, PlayerId(0), false);
        assert_eq!((wide, high, low.len()), (32, 24, 32 * 24));
        w.tide.level = 1000;
        let fog = low[23 * 32 + 1];
        w.map[Tile::new(1, 23)].wet = true;
        assert_eq!(minimap(&w, &rules, PlayerId(0), false).2[23 * 32 + 1], fog, "no wet ground through the fog");
        let (.., full) = minimap(&w, &rules, PlayerId(0), true);
        assert_ne!(low[3 * 32 + 3], full[3 * 32 + 3], "the basin fills");
        assert_eq!(low[4 * 32 + 4], full[4 * 32 + 4], "one's own");
        // Red is only there for whoever sees everything.
        let red = 20 * 32 + 30;
        assert!(low[red][0] < 60 && full[red][0] > 200);
    }
}
