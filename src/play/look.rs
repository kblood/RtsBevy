//! What a picture shows, and where the camera stands for it.

use bevy::prelude::*;
use sg_contract::{Ground, Map, PlayerId, Tile, Unit, UnitId};
use sg_view::{Game, TILE, height, metres, middle, place, pos_at, spot, tile_at};

/// The camera stands there from the picture before on, so that lights and models have settled.
#[derive(Clone, Debug, PartialEq)]
pub enum Look {
    /// `whole`: the map; on `arena` and `showcase` only where somebody is.
    Whole,
    /// `base`: a main building and what is round it; another player's each time.
    Base,
    /// `fight`: at eye height beside two who fight; another pair each time.
    Fight,
    /// `crowd`: where most of the fighting is, from above.
    Crowd,
    /// `army`: where most soldiers of one player are; another player's each time.
    Army,
    /// `tide`: basins and shore.
    Tide,
    /// `work`: a worker at work.
    Work,
    /// `unit:<key>`, `building:<key>`: one of these from the front, filling half of the picture; another one each time.
    One(String),
    /// `row:<n>`, `row:<from>-<to>`: a stretch of a row of the showcase, so close that one can judge the models. The run ends after the
    /// last one.
    Row(usize),
    /// `at:<x>:<y>:<metres>:<yaw>:<pitch>`: a tile.
    At(Tile, f32, f32, f32),
}

/// `whole,base,row:0-5`. Whatever isn't understood is left out and said.
pub fn looks_named(all: &str) -> Vec<Look> {
    let mut looks = Vec::new();
    for word in all.split(',').map(str::trim).filter(|w| !w.is_empty()) {
        let had = looks.len();
        let (name, rest) = word.split_once(':').unwrap_or((word, ""));
        match name {
            "whole" => looks.push(Look::Whole),
            "base" => looks.push(Look::Base),
            "fight" => looks.push(Look::Fight),
            "crowd" => looks.push(Look::Crowd),
            "army" => looks.push(Look::Army),
            "tide" => looks.push(Look::Tide),
            "work" => looks.push(Look::Work),
            "unit" | "building" if !rest.is_empty() => looks.push(Look::One(rest.to_owned())),
            "row" => {
                let (from, to) = rest.split_once('-').unwrap_or((rest, rest));
                if let (Ok(from), Ok(to)) = (from.parse::<usize>(), to.parse::<usize>()) {
                    looks.extend((from..=to.min(from + 199)).map(Look::Row));
                }
            }
            "at" => {
                let numbers: Vec<f32> = rest.split(':').filter_map(|p| p.parse().ok()).collect();
                if let [x, y, far, yaw, pitch] = numbers[..] {
                    looks.push(Look::At(Tile::new(x as u8, y as u8), far, yaw, pitch));
                }
            }
            _ => {}
        }
        if looks.len() == had {
            eprintln!("--shots: don't understand {word:?}");
        }
    }
    looks
}

pub fn looks_of(level: &str) -> Vec<Look> {
    use Look::*;
    match level {
        "arena" => vec![Whole, Army, Army, Army, Crowd, Fight, Fight, Crowd, Fight, Fight, Whole],
        "showcase" => std::iter::once(Whole).chain((0..200).map(Row)).collect(),
        _ => vec![Base, Base, Whole, Work, Tide, Army, Crowd, Fight, Fight, Base],
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Stand {
    pub focus: Vec3,
    pub far: f32,
    pub yaw: f32,
    pub pitch: f32,
}

/// Half of what the camera sees at one metre, up and to the side: 0.75 radians high, 16 to 9.
const UP: f32 = 0.394;
const SIDE: f32 = 0.70;
/// Fighting or standing together, in metres.
const TOGETHER: f32 = 14.0;
/// A stretch of a row in the showcase is at most so long, in metres: units, buildings.
const STRETCH: [f32; 2] = [13.0, 27.0];
/// Who stands no further behind the last one than this is in the same row.
const SAME_ROW: f32 = 1.6;

/// `None` when there is no such thing to see now. `nr`: how often the same look was taken before; `whom`: the one the camera has
/// followed since the last picture.
pub fn stand(game: &Game, look: &Look, nr: usize, whom: &mut Option<UnitId>) -> Option<Stand> {
    match look {
        Look::Whole => whole(game),
        Look::Base => base(game, nr),
        Look::Crowd => {
            let now = game.sim.tick;
            let near = thickest(game, |u| u.fight.last_blow > 0 && now < u.fight.last_blow + 60)?;
            Some(Stand { focus: near, far: 27.0, yaw: 0.4, pitch: 0.75 })
        }
        Look::Army => {
            let soldier = |u: &Unit| {
                let k = game.rules.kind(u.kind);
                k.size.is_none() && !k.worker && !k.weapons.is_empty()
            };
            let owners: Vec<PlayerId> =
                game.sim.player_ids().filter(|p| game.sim.units.iter().any(|(_, u)| u.player == *p && u.here() && soldier(u))).collect();
            let owner = owners.get(nr % owners.len().max(1)).copied()?;
            let focus = thickest(game, |u| u.player == owner && soldier(u))?;
            Some(Stand { focus, far: 24.0, yaw: 0.3, pitch: 0.7 })
        }
        Look::Fight => {
            let old = whom.filter(|id| game.sim.units.get(*id).is_some_and(|u| foe(game, u).is_some()));
            *whom = old.or_else(|| {
                let all: Vec<UnitId> = game.sim.units.iter().filter(|(_, u)| foe(game, u).is_some()).map(|(id, _)| id).collect();
                all.get((nr * 7 + 3) % all.len().max(1)).copied()
            });
            let u = game.sim.units.get((*whom)?)?;
            let (a, b) = (foot(game, u), foot(game, foe(game, u)?));
            let across = (b - a).with_y(0.0).normalize_or(Vec3::X);
            let focus = (a + b) / 2.0 + Vec3::Y * 0.9;
            let far = 5.5 + a.distance(b) * 0.9 + metres(u.radius);
            let pitch = 0.32;
            Some(Stand { focus, far, yaw: free_yaw(game, focus, (-across.z).atan2(across.x), pitch, far, 3.0), pitch })
        }
        Look::Work => {
            let works = |u: &Unit| u.here() && u.harvest.working;
            let old = whom.filter(|id| game.sim.units.get(*id).is_some_and(works));
            *whom = old.or_else(|| nth(game, nr, works));
            follow(game, game.sim.units.get((*whom)?)?, 9.0, 0.6)
        }
        Look::One(key) => {
            let fits = |u: &Unit| u.here() && u.finished() && game.rules.kind(u.kind).key == key;
            let old = whom.filter(|id| game.sim.units.get(*id).is_some_and(fits));
            *whom = old.or_else(|| nth(game, nr, fits));
            let u = game.sim.units.get((*whom)?)?;
            let big = tall(game, u).max(metres(u.radius) * 2.0);
            follow(game, u, 2.4 * big + 1.5, 0.5)
        }
        Look::Row(n) => rows(game).get(*n).map(|r| frame(r.low, r.high, 0.18, 0.55)),
        Look::Tide => tide(game, nr),
        Look::At(t, far, yaw, pitch) => {
            let focus = on_ground(&game.sim.map, middle(*t));
            Some(Stand { focus, far: *far, yaw: *yaw, pitch: *pitch })
        }
    }
}

fn nth(game: &Game, nr: usize, fits: impl Fn(&Unit) -> bool) -> Option<UnitId> {
    let all: Vec<UnitId> = game.sim.units.iter().filter(|(_, u)| fits(u)).map(|(id, _)| id).collect();
    all.get(nr % all.len().max(1)).copied()
}
/// The one it shoots at, when both are close to each other.
fn foe<'a>(game: &'a Game, u: &Unit) -> Option<&'a Unit> {
    let now = game.sim.tick;
    let strikes = u.here() && u.fight.last_blow > 0 && now < u.fight.last_blow + 40;
    let other = game.sim.units.get(u.fight.target.filter(|_| strikes)?)?;
    (other.here() && place(u.at).distance(place(other.at)) < TOGETHER).then_some(other)
}
/// The place of the one with the most others round it.
fn thickest(game: &Game, fits: impl Fn(&Unit) -> bool) -> Option<Vec3> {
    let all: Vec<Vec3> = game.sim.units.iter().filter(|(_, u)| u.here() && fits(u)).map(|(_, u)| place(u.at)).collect();
    // Not everybody is asked: this happens in every frame.
    let some = all.iter().step_by(all.len() / 40 + 1);
    let best = some.max_by_key(|a| all.iter().filter(|b| a.distance(**b) < TOGETHER).count())?;
    let near: Vec<Vec3> = all.iter().copied().filter(|b| best.distance(*b) < TOGETHER).collect();
    Some(on_ground(&game.sim.map, near.iter().sum::<Vec3>() / near.len().max(1) as f32))
}

/// Metres from its feet to its top.
pub fn tall(game: &Game, u: &Unit) -> f32 {
    game.sheet(u.kind).map_or(metres(u.radius) * 2.0, |s| s.height).max(0.4)
}
/// Where it is drawn: on the ground or in the air.
pub fn foot(game: &Game, u: &Unit) -> Vec3 {
    spot(&game.sim.map, &game.rules, u, game.part)
}
pub fn on_ground(map: &Map, p: Vec3) -> Vec3 {
    p.with_y(height(map, pos_at(p)))
}

/// Far enough to see this box whole.
fn frame(low: Vec3, high: Vec3, yaw: f32, pitch: f32) -> Stand {
    let size = high - low;
    let up = size.y * pitch.cos() + size.z * pitch.sin();
    let far = (size.x / 2.0 / SIDE).max(up / 2.0 / UP) * 1.08 + size.z / 2.0 * pitch.cos() + 1.0;
    Stand { focus: (low + high) / 2.0, far, yaw, pitch }
}
fn whole(game: &Game) -> Option<Stand> {
    let map = &game.sim.map;
    if matches!(game.level.as_str(), "arena" | "showcase") {
        let all = game.sim.units.iter().filter(|(_, u)| u.here());
        let (low, high) = all.fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(low, high), (_, u)| {
            let (p, r) = (foot(game, u), metres(u.radius) + 1.0);
            (low.min(p - Vec3::splat(r)), high.max(p + Vec3::splat(r)))
        });
        return low.cmple(high).all().then(|| frame(low, high, 0.0, 0.95));
    }
    let corner = middle(Tile::new(map.wide.saturating_sub(1), map.high.saturating_sub(1)));
    (map.wide > 0).then(|| frame(Vec3::ZERO, corner, 0.0, 1.25))
}
pub fn base(game: &Game, nr: usize) -> Option<Stand> {
    // One main building of each player who has any.
    let mut mains: Vec<&Unit> = Vec::new();
    for (_, u) in game.sim.units.iter().filter(|(_, u)| u.here() && game.rules.kind(u.kind).size.is_some()) {
        match mains.iter_mut().find(|m| m.player == u.player) {
            Some(m) if game.rules.kind(u.kind).main && !game.rules.kind(m.kind).main => *m = u,
            Some(_) => {}
            None => mains.push(u),
        }
    }
    let u = mains.get(nr % mains.len().max(1))?;
    Some(Stand { focus: foot(game, u), far: 40.0, yaw: 0.15, pitch: 0.85 })
}
/// Where a lot of shallow ground, some sea and some land lie together.
fn tide(game: &Game, nr: usize) -> Option<Stand> {
    let map = &game.sim.map;
    let score = |t: Tile| {
        let (mut basin, mut deep, mut land) = (0, 0, 0);
        for (dx, dy) in (-8..=8).step_by(4).flat_map(|y| (-8..=8).step_by(4).map(move |x| (x, y))) {
            match map.at(i32::from(t.x) + dx, i32::from(t.y) + dy).map(|t| map[t].ground) {
                Some(Ground::Basin) => basin += 1,
                Some(Ground::Deep) => deep += 1,
                Some(Ground::Land) => land += 1,
                _ => {}
            }
        }
        2 * basin.min(12) + deep.min(6) + land.min(8)
    };
    let best = map.tiles().filter(|t| t.x % 4 == 0 && t.y % 4 == 0 && map[*t].ground == Ground::Basin).max_by_key(|t| score(*t))?;
    Some(Stand { focus: on_ground(map, middle(best)), far: 36.0, yaw: 0.3 + nr as f32 * 0.9, pitch: 0.65 })
}
/// Before its face, a little to the side.
fn follow(game: &Game, u: &Unit, far: f32, pitch: f32) -> Option<Stand> {
    let focus = foot(game, u) + Vec3::Y * tall(game, u) * 0.45;
    let yaw = (u.face.x as f32).atan2(u.face.y as f32) + 0.6;
    Some(Stand { focus, far, yaw: free_yaw(game, focus, yaw, pitch, far, metres(u.radius) * 1.5 + 1.0), pitch })
}
/// The turn nearest to the wanted one at which neither cliff nor building stands between camera and focus. The first `near` metres are free.
fn free_yaw(game: &Game, focus: Vec3, wanted: f32, pitch: f32, far: f32, near: f32) -> f32 {
    let map = &game.sim.map;
    let open = |yaw: f32| {
        let back = Quat::from_rotation_y(yaw) * Vec3::new(0.0, pitch.sin(), pitch.cos());
        let way = (0..40).map(|i| near + i as f32).take_while(|m| *m <= far);
        way.take_while(|m| {
            let p = focus + back * *m;
            let Some(t) = tile_at(p).and_then(|(x, y)| map.at(x, y)) else { return true };
            // Nobody's model is known to be lower than this.
            height(map, pos_at(p)) + if map[t].blocked { 4.0 } else { 0.3 } < p.y
        })
        .count()
    };
    let turns = [0.0, 0.4, -0.4, 0.8, -0.8, 1.2, -1.2, 1.6, -1.6, 2.2, -2.2, 3.1];
    // The first of the best: max_by_key would take the last.
    let best = turns.iter().map(|t| open(wanted + t)).max().unwrap_or(0);
    wanted + turns.into_iter().find(|t| open(wanted + t) == best).unwrap_or(0.0)
}

/// A stretch of the showcase that fits into one picture.
pub struct Stretch {
    pub units: Vec<UnitId>,
    low: Vec3,
    high: Vec3,
}
/// Found from where they stand, so nobody has to say how the rows are laid.
pub fn rows(game: &Game) -> Vec<Stretch> {
    // Buildings of all sizes stand on the same front line, units with their middles.
    let line_of = |u: &Unit, p: Vec3| p.z + game.rules.kind(u.kind).size.map_or(0.0, |s| f32::from(s.1) * TILE / 2.0);
    let mut all: Vec<(UnitId, &Unit, Vec3)> =
        game.sim.units.iter().filter(|(_, u)| u.here()).map(|(id, u)| (id, u, foot(game, u))).collect();
    all.sort_by(|a, b| line_of(a.1, a.2).total_cmp(&line_of(b.1, b.2)));
    let mut lines: Vec<Vec<(UnitId, &Unit, Vec3)>> = Vec::new();
    for one in all {
        match lines.last_mut() {
            Some(line) if line.last().is_some_and(|l| line_of(one.1, one.2) - line_of(l.1, l.2) < SAME_ROW) => line.push(one),
            _ => lines.push(vec![one]),
        }
    }
    let mut rows: Vec<Stretch> = Vec::new();
    for mut line in lines {
        line.sort_by(|a, b| a.2.x.total_cmp(&b.2.x));
        // People, and unit or building, of the stretch that is being filled.
        let mut sort = None;
        for (id, u, p) in line {
            let k = game.rules.kind(u.kind);
            let r = Vec3::new(1.0, 0.0, 1.0) * (metres(u.radius) + 0.3);
            let (low, high) = (p - r, p + r + Vec3::Y * tall(game, u));
            let same = sort.replace((k.people, k.size.is_some())) == Some((k.people, k.size.is_some()));
            let most = STRETCH[usize::from(k.size.is_some())];
            match rows.last_mut() {
                Some(row) if same && high.x - row.low.x <= most => {
                    row.units.push(id);
                    (row.low, row.high) = (row.low.min(low), row.high.max(high));
                }
                _ => rows.push(Stretch { units: vec![id], low, high }),
            }
        }
    }
    rows
}
