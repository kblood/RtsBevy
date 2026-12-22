//! A map as text, for looking at it without a window.

use sg_contract::*;

/// One letter a tile. `.` low land, `:` first and `;` second level, `^` ramp, `~` basin, `=` deep, `#` rock, `*` salt, `o` vent, `1`-`4` main
/// buildings by player, `B` other buildings, `u` units, `w` wrecks, `,` land where only swimmers and flyers come.
pub fn sketch(w: &World) -> String {
    let dry = crate::on_foot(&w.map, w.map.starts.first().copied());
    let mut letters: Vec<u8> = w
        .map
        .tiles()
        .map(|t| {
            let c = &w.map[t];
            match (c.ground, c.level) {
                (Ground::Rock, _) => b'#',
                (Ground::Deep, _) => b'=',
                (Ground::Basin, _) => b'~',
                _ if c.ramp => b'^',
                _ if !dry.is_empty() && !dry[w.map.nr(t)] && !c.blocked => b',',
                (_, 0) => b'.',
                (_, 1) => b':',
                _ => b';',
            }
        })
        .collect();
    let mut mark = |t: Tile, letter: u8| {
        if w.map.holds(t) {
            letters[w.map.nr(t)] = letter;
        }
    };
    for (_, f) in w.fields.iter() {
        w.covered(f.middle(), f.size()).into_iter().for_each(|t| mark(t, if f.good == Good::Salt { b'*' } else { b'o' }));
    }
    for (_, wreck) in w.wrecks.iter() {
        mark(wreck.at.tile(), b'w');
    }
    for (_, u) in w.units.iter() {
        let main =
            w.map.starts.get(usize::from(u.player.0)).is_some_and(|s| Pos { x: i32::from(s.x) * ONE, y: i32::from(s.y) * ONE } == u.at);
        // Buildings are at least half a tile in radius and stand on blocked ground.
        if w.map.get(u.at.tile()).is_some_and(|c| c.blocked) {
            let half = u.radius / ONE;
            for t in w.covered(u.at, (2 * half as u8 + (u.radius % ONE != 0) as u8, 2 * half as u8 + (u.radius % ONE != 0) as u8)) {
                mark(t, if main { b'1' + u.player.0 } else { b'B' });
            }
        } else {
            mark(u.at.tile(), b'u');
        }
    }
    let wide = usize::from(w.map.wide).max(1);
    let mut text = String::with_capacity(letters.len() + letters.len() / wide);
    for line in letters.chunks(wide) {
        text.extend(line.iter().map(|b| char::from(*b)));
        text.push('\n');
    }
    text
}
