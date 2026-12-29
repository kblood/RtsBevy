//! Who is out, and who has won.

use sg_contract::*;

/// Only buildings of at least four tiles keep a player in the game: nobody has to look for the last mirror or reef.
const COUNTS: u8 = 4;
/// In the arena those who have nothing to do go for the nearest enemy, looked for this often.
const HUNT: u32 = secs(4);

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    if w.over.is_some() || w.level == "showcase" {
        return;
    }
    if w.level == "arena" {
        return arena(w, rules, out);
    }
    let mut stands = vec![false; w.players.len()];
    for (_, u) in w.units.iter().filter(|(_, u)| u.gone.is_none()) {
        if rules.kind(u.kind).size.is_some_and(|(x, y)| x * y >= COUNTS)
            && let Some(s) = stands.get_mut(usize::from(u.player.0))
        {
            *s = true;
        }
    }
    for c in w.now.iter().filter(|c| c.what == What::Surrender) {
        if let Some(s) = stands.get_mut(usize::from(c.by.0)) {
            *s = false;
        }
    }
    let fresh: Vec<PlayerId> = w.player_ids().filter(|p| !stands[usize::from(p.0)] && !w.player(*p).lost).collect();
    if fresh.is_empty() {
        return;
    }
    let before = teams(w);
    for p in &fresh {
        w.player_mut(*p).lost = true;
        out.push(Event::Out { player: *p });
    }
    let left = teams(w);
    match left.as_slice() {
        // All at the same moment: nobody wins. Before this was the first team that stood, which gave the win to whoever came first in the list.
        [] => finish(w, out, DRAW),
        // One team against nobody (a map to try things out) goes on.
        [team] if before.len() > 1 => finish(w, out, *team),
        _ => fresh.into_iter().for_each(|p| clear(w, p)),
    }
}
/// Teams that are still in it, each once, in the order of the players.
fn teams(w: &World) -> Vec<u8> {
    let mut teams = Vec::new();
    for p in w.players.iter().filter(|p| !p.lost) {
        if !teams.contains(&p.team) {
            teams.push(p.team);
        }
    }
    teams
}
fn finish(w: &mut World, out: &mut Vec<Event>, team: u8) {
    w.over = Some(team);
    out.push(Event::Over { team });
}
/// The game goes on without this player: whatever is left of it leaves the map.
fn clear(w: &mut World, p: PlayerId) {
    let theirs: Vec<UnitId> = w.units.iter().filter(|(_, u)| u.player == p).map(|r| r.0).collect();
    let is_theirs = |id: UnitId| theirs.binary_search(&id).is_ok();
    let places: Vec<(UnitId, Pos)> = theirs.iter().filter_map(|id| Some((*id, w.units.get(*id)?.at))).collect();
    for (_, u) in w.units.iter_mut() {
        if u.player == p {
            u.gone = u.gone.or(Some(Gone::Used));
            u.cargo.clear();
        } else if let Some(host) = u.inside
            && let Some((_, at)) = places.iter().find(|(id, _)| *id == host)
        {
            // Swallowed, and free again.
            (u.inside, u.at, u.was) = (None, *at, *at);
        }
    }
    for (_, f) in w.fields.iter_mut() {
        if f.used_by.is_some_and(is_theirs) {
            f.used_by = None;
        }
    }
    w.queue.retain(|c| c.by != p);
}

/// No buildings here: the last team with anybody left wins.
fn arena(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let real = |u: &Unit| u.gone.is_none() && u.image_until.is_none();
    let mut left = vec![0u32; w.players.len()];
    for (_, u) in w.units.iter().filter(|(_, u)| real(u)) {
        if let Some(n) = left.get_mut(usize::from(u.player.0)) {
            *n += 1;
        }
    }
    let mut standing: Vec<u8> = w.player_ids().filter(|p| left[usize::from(p.0)] > 0).map(|p| w.player(p).team).collect();
    standing.dedup();
    let first = standing.first().copied();
    if standing.iter().all(|t| Some(*t) == first) {
        let team = first.or(w.players.first().map(|p| p.team)).unwrap_or(0);
        for p in w.player_ids() {
            if w.player(p).team != team {
                w.player_mut(p).lost = true;
                out.push(Event::Out { player: p });
            }
        }
        return finish(w, out, team);
    }
    if w.tick.is_multiple_of(HUNT) {
        hunt(w, rules);
    }
}
/// Goes through `queue` like every other order.
fn hunt(w: &mut World, rules: &Rules) {
    let all: Vec<(UnitId, PlayerId, Pos, bool)> =
        w.units.iter().filter(|(_, u)| u.here()).map(|(id, u)| (id, u.player, u.at, rules.kind(u.kind).flies)).collect();
    let mut sent = Vec::new();
    for (id, by, at, _) in &all {
        let Some(u) = w.units.get(*id) else { continue };
        if !u.orders.is_empty() || u.fight.target.is_some() || u.fight.blow.is_some() {
            continue;
        }
        let k = rules.kind(u.kind);
        let hits = |high: bool| k.weapons.is_empty() || k.weapons.iter().any(|x| if high { x.air } else { x.ground });
        let enemies = all.iter().filter(|e| w.enemies(*by, e.1) && hits(e.3));
        if let Some(to) = enemies.min_by_key(|e| (e.2.dist2(*at), e.0)).map(|e| e.2) {
            let order = What::Order { order: Order::AttackMove(to), queue: false };
            sent.push(Command { tick: w.tick + 1, by: *by, units: vec![*id], what: order });
        }
    }
    w.queue.extend(sent);
}
