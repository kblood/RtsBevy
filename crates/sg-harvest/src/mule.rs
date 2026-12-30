//! Rigfolk: boxes. Eight salt from a crystal or a wreck, six Glow out of a pump, and home with it.

use crate::{board::*, *};

/// A box, and the time the crane takes to lift it.
const LOAD: i32 = 8;
const LIFT: u32 = 44;
/// A flask of Glow (three Mules bring 166 a minute, a Bloom 74, a Still 46 or 92: the same for what each costs), and the time inside the pump. One at a time.
const FLASK: i32 = 4;
const FILL: u32 = 28;
/// From edge to edge when it unloads or steps into the pump.
const TOUCH: i32 = ONE / 4;
/// Mules at one wreck.
const AT_WRECK: usize = 3;
/// A field further away than this is left when the Yard has moved.
const TOO_FAR: i32 = 14 * ONE;

pub fn step(w: &mut World, rules: &Rules, board: &mut Board, id: UnitId, out: &mut Vec<Event>) {
    let Some(u) = w.units.get(id) else { return };
    let order = u.order().copied();
    if u.inside.is_some() && !matches!(order, Some(Order::Harvest(f)) if w.fields.get(f).is_some_and(|x| x.used_by == u.inside)) {
        // Sent to another field while in the pump, or the pump is gone.
        return rest(w, id);
    }
    if u.harvest.load > 0 && u.inside.is_none() {
        board.stops(id);
        if carry(w, rules, board, id, out) {
            // Harvesting has no end: whatever is queued behind it comes after this box.
            if w.units.get(id).is_some_and(|u| u.orders.len() > 1) {
                return give_up(w, board, id);
            }
            follow_yard(w, board, id, order);
        }
        return;
    }
    match order {
        Some(Order::Harvest(f)) => match w.fields.get(f).map(|x| (x.good, x.left)) {
            Some((Good::Salt, 1..)) => crystal(w, board, id, f, out),
            Some((Good::Glow, 1..)) => pump(w, rules, board, id, f, out),
            _ => next(w, board, id),
        },
        Some(Order::Scrap(r)) => scrap(w, id, r),
        Some(Order::Return) => returned(w, board, id),
        _ => {}
    }
}

fn next(w: &mut World, board: &mut Board, id: UnitId) {
    rest(w, id);
    match board.next(w, id, None, NEXT, AT_CRYSTAL + 1) {
        Some(n) => go_to_field(w, board, id, n),
        None => give_up(w, board, id),
    }
}
/// `Return` leads back to the old field, if nothing else is to be done.
fn returned(w: &mut World, board: &mut Board, id: UnitId) {
    let Some(u) = w.units.get(id) else { return };
    match u.harvest.field.filter(|f| u.orders.len() == 1 && w.fields.get(*f).is_some()) {
        Some(f) => go_to_field(w, board, id, f),
        None => give_up(w, board, id),
    }
}

/// True in the tick in which it unloads.
fn carry(w: &mut World, rules: &Rules, board: &mut Board, id: UnitId, out: &mut Vec<Event>) -> bool {
    let Some(u) = w.units.get(id) else { return false };
    let home = board
        .homes
        .iter()
        .find(|h| h.main && h.player == u.player && Some(h.id) == u.harvest.home && u.walk.stuck < GIVE_UP)
        .or_else(|| board.main(u.player, u.at))
        .map(|h| (h.id, h.at));
    let Some((h, at)) = home else {
        // The Yard is on its wheels: wait with the box.
        if let Some(u) = w.units.get_mut(id) {
            (u.go, u.harvest.working, u.harvest.home) = (Go::Stay, false, None);
        }
        return false;
    };
    let gap = w.units.get(h).map_or(i32::MAX, |b| gap(rules, u, b));
    let there = gap <= TOUCH + SLACK || (u.walk.there && u.go == Go::Near(h, TOUCH) && gap <= ONE);
    // No way on foot to this Yard: asked when it is a new goal, and again while the walk gives up. The box stays with the Mule, which
    // stands and is told to look for work again only when a Yard can be reached (idle.rs).
    let walking = u.go == Go::Near(h, TOUCH);
    if !there && (!walking || u.walk.stuck >= GIVE_UP) && !sg_walk::reachable(w, u.at.tile(), at.tile(), rules.kind(u.kind).moves) {
        give_up(w, board, id);
        if let Some(u) = w.units.get_mut(id) {
            (u.harvest.working, u.harvest.home) = (false, None);
        }
        return false;
    }
    let Some(u) = w.units.get_mut(id) else { return false };
    (u.harvest.working, u.harvest.home) = (false, Some(h));
    if !there {
        u.go = Go::Near(h, TOUCH);
        return false;
    }
    let (load, good) = (std::mem::take(&mut u.harvest.load), u.harvest.good.take().unwrap_or(Good::Salt));
    u.go = Go::Stay;
    let (player, place) = (u.player, u.at);
    earn(w, player, good, load, place, out);
    // What it saw at its last visit is compared in `follow_yard`.
    if let Some(u) = w.units.get_mut(id)
        && u.harvest.brought_at.is_none()
    {
        u.harvest.brought_at = Some(at);
    }
    true
}
/// The Yard has driven to other crystals since the last box: its Mules go along instead of commuting.
fn follow_yard(w: &mut World, board: &mut Board, id: UnitId, order: Option<Order>) {
    let Some(u) = w.units.get(id) else { return };
    let Some(home) = u.harvest.home.and_then(|h| w.units.get(h)).map(|h| h.at) else { return };
    let moved = u.harvest.brought_at.is_some_and(|at| at.dist(home) > ONE);
    let mut to = None;
    if let Some(Order::Harvest(f)) = order
        && let Some(field) = w.fields.get(f)
    {
        let far = field.middle().dist(home) > TOO_FAR;
        to = match field.good {
            _ if moved && far => board.next(w, id, Some(home), HOME_LAND, AT_CRYSTAL + 1),
            // After each trip: is there a less crowded one?
            Good::Salt => board.settle(w, id, f, AT_CRYSTAL + 1),
            Good::Glow => None,
        }
        .filter(|n| *n != f);
    }
    if let Some(u) = w.units.get_mut(id) {
        u.harvest.brought_at = Some(home);
    }
    if let Some(n) = to {
        go_to_field(w, board, id, n);
    }
}

fn crystal(w: &mut World, board: &mut Board, id: UnitId, f: FieldId, out: &mut Vec<Event>) {
    let tick = w.tick;
    let Some(u) = w.units.get(id) else { return };
    if u.harvest.field != Some(f) || u.harvest.near.is_none() {
        // A new order: goes on to the neighbour when two are here already.
        let to = board.settle(w, id, f, AT_CRYSTAL + 1).unwrap_or(f);
        return go_to_field(w, board, id, to);
    }
    let Some(at) = w.fields.get(f).map(Field::middle) else { return };
    let near = beside(u);
    if !is_beside(u, at) {
        if lost(u, Go::To(at, near)) {
            return elsewhere(w, board, id, f, AT_CRYSTAL + 1);
        }
        board.stops(id);
        if let Some(u) = w.units.get_mut(id) {
            (u.go, u.harvest.working, u.harvest.home) = (Go::To(at, near), false, None);
        }
        return;
    }
    // One crane at a time; the others wait for their turn.
    let free = board.busy(id, f) == 0;
    let quick = u.has(Affliction::Overtime, tick);
    let Some(u) = w.units.get_mut(id) else { return };
    u.go = Go::Stay;
    if !u.harvest.working {
        if free {
            (u.harvest.working, u.harvest.until, u.harvest.fails) = (true, tick + if quick { LIFT / 2 } else { LIFT }, 0);
            board.starts(id, f);
            look_at(u, at);
            u.play(Clip::Work, tick);
        } else if u.clip == Clip::Work {
            u.play(Clip::Idle, tick);
        }
        return;
    }
    look_at(u, at);
    u.play(Clip::Work, tick);
    if u.harvest.until <= tick {
        u.harvest.working = false;
        board.stops(id);
        let much = take(w, f, LOAD, out);
        lifted(w, id, Good::Salt, much);
    }
}
fn lifted(w: &mut World, id: UnitId, good: Good, much: i32) {
    if let Some(u) = w.units.get_mut(id)
        && much > 0
    {
        (u.harvest.load, u.harvest.good, u.harvest.home) = (much, Some(good), None);
    }
}
pub fn look_at(u: &mut Unit, at: Pos) {
    let to = Pos { x: at.x - u.at.x, y: at.y - u.at.y };
    if to != Pos::default() {
        (u.face, u.aim) = (to, to);
    }
}

fn pump(w: &mut World, rules: &Rules, board: &mut Board, id: UnitId, f: FieldId, out: &mut Vec<Event>) {
    let tick = w.tick;
    let Some(u) = w.units.get(id) else { return };
    let p = w.fields.get(f).and_then(|x| x.used_by);
    let ours = p.and_then(|p| w.units.get(p)).filter(|p| p.player == u.player && p.gone.is_none() && !p.rig.packed);
    let (Some(p), Some(b)) = (p, ours) else {
        // No pump of ours here (any more): salt is better than nothing.
        return next(w, board, id);
    };
    let runs = b.finished() && b.rig.folding.is_none();
    if u.inside == Some(p) {
        if !runs {
            return rest(w, id);
        }
        if u.harvest.until <= tick {
            board.in_pump.retain(|x| *x != p);
            rest(w, id);
            let much = take(w, f, FLASK, out);
            lifted(w, id, Good::Glow, much);
        }
        return;
    }
    if u.harvest.field != Some(f) {
        if board.others(u, f) >= AT_PUMP
            && let Some(n) = board.next(w, id, None, NEXT, AT_CRYSTAL)
        {
            return go_to_field(w, board, id, n);
        }
        return go_to_field(w, board, id, f);
    }
    let gap = gap(rules, u, b);
    let there = gap <= TOUCH + SLACK || (u.walk.there && u.go == Go::Near(p, TOUCH) && gap <= ONE);
    let quick = b.rig.overtime || u.has(Affliction::Overtime, tick);
    if !there && u.walk.stuck > GIVE_UP {
        return elsewhere(w, board, id, f, AT_CRYSTAL + 1);
    }
    let enters = there && runs && !board.in_pump.contains(&p);
    let Some(u) = w.units.get_mut(id) else { return };
    (u.harvest.home, u.harvest.working) = (Some(p), false);
    if enters {
        (u.inside, u.harvest.spot, u.harvest.until) = (Some(p), Some(u.at), tick + if quick { FILL / 2 } else { FILL });
        u.go = Go::Stay;
        board.in_pump.push(p);
    } else {
        u.go = if there { Go::Stay } else { Go::Near(p, TOUCH) };
    }
}

fn scrap(w: &mut World, id: UnitId, r: WreckId) {
    let tick = w.tick;
    let Some(u) = w.units.get(id) else { return };
    let Some(at) = w.wrecks.get(r).filter(|x| x.salt > 0 && x.hp > 0).map(|x| x.at) else {
        let from = u.harvest.near.unwrap_or(u.at);
        let to = nearest_wreck(w, from, NEXT).map(Order::Scrap);
        // Back to the salt it was taken from, if it is not told to do anything else.
        let back = u.harvest.field.filter(|f| u.orders.len() == 1 && w.fields.get(*f).is_some()).map(Order::Harvest);
        if let Some(u) = w.units.get_mut(id) {
            u.harvest.working = false;
            match to.or(back) {
                Some(o) => u.orders[0] = o,
                None => u.done(),
            }
        }
        return;
    };
    let near = ONE / 2 + u.radius;
    let there = u.at.dist(at) <= near + SLACK || (u.walk.there && u.go == Go::To(at, near) && u.at.dist(at) <= near + ONE);
    let at_it = w.units.iter().filter(|(o, x)| *o != id && x.harvest.working && x.order() == Some(&Order::Scrap(r))).count();
    let quick = u.has(Affliction::Overtime, tick);
    let stuck = u.walk.stuck > 2 * GIVE_UP;
    let Some(u) = w.units.get_mut(id) else { return };
    u.harvest.near = Some(at);
    if !there {
        (u.go, u.harvest.working) = (Go::To(at, near), false);
        if stuck {
            u.walk.stuck = 0;
            u.done();
        }
        return;
    }
    u.go = Go::Stay;
    if !u.harvest.working {
        if at_it < AT_WRECK {
            (u.harvest.working, u.harvest.until) = (true, tick + if quick { LIFT / 2 } else { LIFT });
        }
        return;
    }
    look_at(u, at);
    u.play(Clip::Work, tick);
    if u.harvest.until > tick {
        return;
    }
    u.harvest.working = false;
    let Some(wreck) = w.wrecks.get_mut(r) else { return };
    let much = wreck.salt.min(LOAD);
    wreck.salt -= much;
    if wreck.salt <= 0 {
        // Picked clean; `rig` clears it away.
        wreck.hp = 0;
    }
    lifted(w, id, Good::Salt, much);
}
pub fn nearest_wreck(w: &World, from: Pos, far: i32) -> Option<WreckId> {
    w.wrecks
        .iter()
        .filter(|(_, x)| x.salt > 0 && x.hp > 0 && x.at.dist(from) <= far)
        .min_by_key(|(r, x)| (x.at.dist2(from), *r))
        .map(|(r, _)| r)
}
