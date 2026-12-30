//! Is the map a true half turn of itself? Each tile against the tile opposite, and each field and start against its opposite.
//! `mirror [level] [seed]`: prints every difference, or that there is none.
use sg_contract::*;

/// Player, place, face and kind of a unit.
type Unit4 = (u8, (i32, i32), (i32, i32), String);

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let rules = sg_rules::rules();
    let levels: Vec<String> = match a.get(1) {
        Some(l) => vec![l.clone()],
        None => ["twinbay", "saltflats", "visiting", "elbow", "hightable", "fourtides", "neighbours", "buffet", "dice"]
            .iter()
            .map(|s| s.to_string())
            .collect(),
    };
    let seed: u64 = a.get(2).and_then(|t| t.parse().ok()).unwrap_or(1);
    for level in levels {
        let seats = (0..4).map(|i| Seat { people: People::Rig, team: i, computer: Some(Skill::Even) }).collect();
        let w = sg_maps::start(&Setup { level: level.clone(), seed, seats }, &rules);
        let (wide, high) = (i32::from(w.map.wide), i32::from(w.map.high));
        let mut diffs = Vec::new();
        // Tiles: the opposite of (x, y) is (wide-1-x, high-1-y).
        for t in w.map.tiles() {
            let o = Tile::new((wide - 1 - i32::from(t.x)) as u8, (high - 1 - i32::from(t.y)) as u8);
            let (c, d) = (format!("{:?}", w.map[t]), format!("{:?}", w.map[o]));
            if c != d {
                diffs.push(format!("tile {},{} {} vs {},{} {}", t.x, t.y, c, o.x, o.y, d));
            }
        }
        // Starts: the first two are opposite. A start is the middle of its main building, in tiles: the middles of a half turn
        // are at `wide - x` and `high - y` (the tile corner is the middle), not at the tile index turned.
        let s = &w.map.starts;
        if s.len() >= 2 {
            let o = Tile::new((wide - i32::from(s[0].x)) as u8, (high - i32::from(s[0].y)) as u8);
            if o != s[1] {
                diffs.push(format!("start {:?} opposite is {:?}, not {:?}", s[0], o, s[1]));
            }
        }
        // Fields: each has an opposite of the same kind, with its middle turned.
        let mid = |p: Pos| (wide * ONE - p.x, high * ONE - p.y);
        let mut fields: Vec<(String, (i32, i32), i32)> = w
            .fields
            .iter()
            .map(|(_, f)| {
                let m = f.middle();
                (format!("{:?}", f.good), (m.x, m.y), f.left)
            })
            .collect();
        let mut turned: Vec<(String, (i32, i32), i32)> = w
            .fields
            .iter()
            .map(|(_, f)| {
                let m = mid(f.middle());
                (format!("{:?}", f.good), m, f.left)
            })
            .collect();
        fields.sort();
        turned.sort();
        let there: std::collections::BTreeSet<_> = fields.iter().cloned().collect();
        for f in &turned {
            if !there.contains(f) {
                diffs.push(format!("field with no opposite: {:?}", f));
            }
        }
        // Units of the first two players: the second's are the first's turned.
        let units: Vec<Unit4> =
            w.units.iter().map(|(_, u)| (u.player.0, (u.at.x, u.at.y), (u.face.x, u.face.y), format!("{:?}", u.kind))).collect();
        for (_, at, face, kind) in units.iter().filter(|u| u.0 == 0) {
            let want = mid(Pos { x: at.0, y: at.1 });
            let ok = units.iter().any(|v| v.0 == 1 && v.1 == want && v.3 == *kind && v.2 == (-face.0, -face.1));
            if !ok {
                diffs.push(format!("unit {kind} of player 0 at {:?} has no turned twin", at));
            }
        }
        println!("{level} seed {seed}: {} differences", diffs.len());
        for d in diffs.iter().take(12) {
            println!("  {d}");
        }
    }
}
