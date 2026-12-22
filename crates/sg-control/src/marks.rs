//! Shows on the ground what a click would do: the ghost of a building, how far a spell reaches and whom it takes, where new ones go,
//! and with Shift the ways already ordered. One mesh, made anew only when what it shows is another. Rings under the chosen and under the
//! mouse are drawn by `sg-figures`.

use crate::{
    Input, Live,
    beam::Lens,
    choose,
    outlines::{Sketch, hue},
    point, sense, tools,
};
use bevy::{
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    prelude::*,
};
use sg_contract::{Ability, Aim, KindId, ONE, Order, Pos, Target, Tile, Unit, UnitId, footprint, middle_of};
use sg_shape::{Ink, Shape, alpha, ink};
use sg_view::{Chosen, Game, Pointer, TILE, Tool, height, metres, place};

#[derive(Component)]
pub(crate) struct Marks;

#[derive(Resource)]
pub(crate) struct Drawn {
    mesh: Handle<Mesh>,
    key: Option<Key>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Key {
    tool: Tool,
    ghost: Option<(KindId, Tile, bool)>,
    /// Quarters of a tile, only while a spell is aimed.
    at: Option<(i32, i32)>,
    whom: Option<UnitId>,
    ways: bool,
    lead: Option<KindId>,
    count: usize,
    round: u32,
    /// What it shows walks about under a still mouse.
    beat: u32,
}
/// So many of a group show their ways.
const MOST_WAYS: usize = 30;

pub(crate) fn prepare(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    // A mesh may not be empty; this one is hidden anyway.
    let mut s = Shape::default();
    s.tri([Vec3::ZERO, Vec3::X * 0.001, Vec3::Z * 0.001], [0.0; 4]);
    let mesh = meshes.add(sg_view::mesh(s));
    // Drawn after the water, or it would shine through.
    let paint =
        StandardMaterial { unlit: true, alpha_mode: AlphaMode::Blend, cull_mode: None, fog_enabled: false, depth_bias: 40.0, ..default() };
    commands.spawn((
        Marks,
        Mesh3d(mesh.clone()),
        MeshMaterial3d(materials.add(paint)),
        Transform::default(),
        Visibility::Hidden,
        NoFrustumCulling,
        NotShadowCaster,
        NotShadowReceiver,
    ));
    commands.insert_resource(Drawn { mesh, key: None });
}

pub(crate) fn marks(
    game: Res<Game>,
    live: Res<Live>,
    lens: Res<Lens>,
    input: Input,
    pointer: Res<Pointer>,
    tool: Res<Tool>,
    chosen: Res<Chosen>,
    mut drawn: ResMut<Drawn>,
    mut meshes: ResMut<Assets<Mesh>>,
    marks: Single<(&mut Transform, &mut Visibility), With<Marks>>,
) {
    let (mut spot, mut seen) = marks.into_inner();
    let spell = match *tool {
        Tool::Cast(a) if !pointer.on_panel => Some(a),
        _ => None,
    };
    let ways = input.shift() && matches!(*tool, Tool::Select | Tool::Build(_))
        || matches!(*tool, Tool::Rally)
        || chosen.lead.is_some_and(|k| sense::makes(&game, k));
    if !live.on || chosen.units.is_empty() || !(ways || spell.is_some() || chosen.ghost.is_some()) {
        seen.set_if_neq(Visibility::Hidden);
        drawn.key = None;
        return;
    }
    let ground = sense::ground(&game, &pointer);
    let whom = spell.filter(|a| tools::aim(&game, *a) == Aim::Unit).and_then(|a| tools::victim(&game, &chosen, a, &pointer, &lens, &input));
    let key = Key {
        tool: *tool,
        ghost: chosen.ghost,
        at: ground.filter(|_| spell.is_some()).map(|p| (p.x / (ONE / 4), p.y / (ONE / 4))),
        whom,
        ways,
        lead: chosen.lead,
        count: chosen.units.len(),
        round: game.round,
        beat: game.sim.tick / 3,
    };
    if drawn.key == Some(key) && !chosen.is_changed() {
        return;
    }
    drawn.key = Some(key);
    let base = ground.or_else(|| Some(game.sim.units.get(*chosen.units.first()?)?.at)).map(place).unwrap_or_default();
    let mut s = Sketch { shape: Shape::default(), map: game.map(), base };
    if let Some((kind, tile, may)) = chosen.ghost {
        ghost(&mut s, &game, kind, tile, may);
    }
    if let Some(a) = spell {
        aiming(&mut s, &game, &chosen, a, ground, whom);
    }
    if ways {
        for id in choose::own(&game, &chosen).into_iter().take(MOST_WAYS) {
            if let Some(u) = game.sim.units.get(id) {
                orders(&mut s, &game, u, input.shift());
            }
        }
    }
    let shape = s.shape;
    if shape.is_empty() {
        seen.set_if_neq(Visibility::Hidden);
        return;
    }
    let _ = meshes.insert(&drawn.mesh, sg_view::mesh(shape));
    seen.set_if_neq(Visibility::Inherited);
    *spot = Transform::from_translation(base);
}

fn ghost(s: &mut Sketch, game: &Game, kind: KindId, tile: Tile, may: bool) {
    let k = game.rules.kind(kind);
    let Some(size) = k.size else { return };
    let map = game.map();
    let c = ink(if may { hue::GOOD } else { hue::BAD });
    let middle = middle_of(tile, size);
    let mid = place(middle);
    let level = map.get(tile).map(|c| c.level);
    let mut top: f32 = 0.0;
    for (x, y) in footprint(tile, size) {
        let Some(t) = map.at(x, y) else { continue };
        let cell = &map[t];
        // Which tiles are to blame; when none is, all are: too near to salt, a price, a vent that is taken.
        let fits = !cell.blocked && !cell.ramp && cell.ground == sg_contract::Ground::Land && Some(cell.level) == level;
        let fits = fits && (cell.wet || !k.needs_wet) && (!cell.keep_free || k.on_vent) && game.known(t) > 0;
        let tint = if may || fits { c } else { ink(hue::BAD) };
        let y = height(map, t.middle());
        top = top.max(y);
        let at = |v: u8| [f32::from(v) * TILE + 0.05, (f32::from(v) + 1.0) * TILE - 0.05];
        s.plate(at(t.x), at(t.y), y, alpha(tint, if may || !fits { 0.34 } else { 0.14 }));
        s.frame(at(t.x), at(t.y), y + 0.01, 0.05, alpha(tint, 0.6));
    }
    let half = Vec3::new(f32::from(size.0), 0.0, f32::from(size.1)) * TILE * 0.5;
    let (x, z) = ([mid.x - half.x, mid.x + half.x], [mid.z - half.z, mid.z + half.z]);
    s.frame(x, z, top + 0.02, 0.12, alpha(c, 0.95));
    // Its model stands there, see-through, as soon as there is one; a rim of light says how it fits.
    let high = if game.sheet(kind).is_some() { 0.9 } else { point::tall(game, kind).min(half.x.min(half.z) * 2.4) };
    s.walls(x, z, top, high, alpha(c, 0.42));
    if let Some(reach) = k.weapons.iter().map(|w| w.reach).max() {
        s.reach(mid, metres(reach) + half.x.min(half.z), ink(hue::GUN));
    }
    if k.wets > 0 {
        s.reach(mid, k.wets as f32 * TILE, ink(hue::WET));
    }
}

/// How large the area is that a spell takes, in tiles; as its text says. 0: a point.
fn area(a: Ability) -> f32 {
    match a {
        Ability::Ink => 3.0,
        Ability::Flare => 5.0,
        _ => 0.0,
    }
}
fn aiming(s: &mut Sketch, game: &Game, chosen: &Chosen, a: Ability, at: Option<Pos>, whom: Option<UnitId>) {
    let c = ink(if tools::hurts(a) { hue::BAD } else { hue::SPELL });
    let reach = game.rules.ability(a).map_or(0, |r| r.reach);
    let able = choose::own(game, chosen);
    let able = able.iter().filter_map(|id| game.sim.units.get(*id)).filter(|u| game.rules.kind(u.kind).abilities.contains(&a));
    if reach > 0 {
        for u in able.take(6) {
            let foot = point::feet(game, u);
            let r = metres(reach + u.radius);
            s.ring(foot, [r - 0.09, r], (2, 3), [alpha(c, 0.5); 2]);
        }
    }
    if let Some(u) = whom.and_then(|id| game.sim.units.get(id)) {
        let r = metres(u.radius) + 0.35;
        let foot = point::feet(game, u);
        s.ring(foot, [r, r + 0.16], (3, 4), [alpha(c, 0.95); 2]);
        s.ring(foot, [r * 0.4, r], (1, 1), [alpha(c, 0.0), alpha(c, 0.4)]);
    } else if let Some(at) = at {
        let mid = place(at);
        let r = area(a) * TILE;
        if r > 0.0 {
            s.reach(mid, r, c);
        }
        // Whoever needs somebody and finds nobody gets a pale ring.
        let strength = if tools::aim(game, a) == Aim::Unit { 0.35 } else { 0.9 };
        s.ring(mid, [0.5, 0.64], (2, 3), [alpha(c, strength); 2]);
    }
}

/// Where new ones go, or the ways one has still to go.
fn orders(s: &mut Sketch, game: &Game, u: &Unit, all: bool) {
    let of = |t: UnitId| game.sim.units.get(t).filter(|x| game.shows(x)).map(|x| x.at);
    if !choose::walks(game, u) {
        if !sense::makes(game, u.kind) {
            return;
        }
        let field = u.base.rally_field.and_then(|f| game.sim.fields.get(f)).map(|f| f.middle());
        let to = match u.base.rally {
            Some(Target::Place(p)) => Some(p),
            Some(Target::Unit(id)) => of(id),
            _ => None,
        };
        if let Some(to) = field.or(to) {
            let c: Ink = ink(hue::GOOD);
            s.way(place(u.at), place(to), alpha(c, 0.75));
            s.flag(place(to), c);
        }
        return;
    }
    if !all {
        return;
    }
    let mut from = place(u.at);
    for o in u.orders.iter().take(12) {
        let (to, hostile) = match o {
            Order::Move(p) | Order::Unload(p) | Order::Patrol(_, p) => (Some(*p), false),
            Order::AttackMove(p) | Order::AttackGround(p) => (Some(*p), true),
            Order::Attack(t) => (of(*t), true),
            Order::Follow(t) | Order::Help(t) | Order::Mend(t) | Order::Board(t) => (of(*t), false),
            Order::Harvest(f) => (game.sim.fields.get(*f).map(|f| f.middle()), false),
            Order::Scrap(w) | Order::Man(w) => (game.sim.wrecks.get(*w).map(|w| w.at), false),
            Order::Build(k, t) => (game.rules.kind(*k).size.map(|size| middle_of(*t, size)), false),
            Order::Cast(_, Target::Place(p)) => (Some(*p), true),
            Order::Cast(_, Target::Unit(t)) => (of(*t), true),
            Order::Cast(_, Target::None) | Order::Hold | Order::Return | Order::Fuse => (None, false),
        };
        let Some(to) = to.map(place) else { continue };
        let c = ink(if hostile { hue::BAD } else { hue::GOOD });
        s.way(from, to, alpha(c, 0.6));
        if let Order::Build(k, _) = o
            && let Some((w, h)) = game.rules.kind(*k).size
        {
            let half = Vec3::new(f32::from(w), 0.0, f32::from(h)) * TILE * 0.5;
            s.frame([to.x - half.x, to.x + half.x], [to.z - half.z, to.z + half.z], s.down(to), 0.1, alpha(c, 0.8));
        } else {
            s.ring(to, [0.22, 0.36], (1, 1), [alpha(c, 0.8); 2]);
        }
        from = to;
    }
}
