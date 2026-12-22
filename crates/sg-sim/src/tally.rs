//! Counts for the page after the game. Runs before `World::end`, while those who fell can still be looked at.

use sg_contract::*;

/// A point of the two curves.
pub const SAMPLE: u32 = secs(10);

pub fn step(w: &mut World, rules: &Rules, events: &[Event]) {
    let house = |k: KindId| rules.kind(k).size.is_some();
    for e in events {
        match *e {
            Event::Made { kind, player, .. } if !house(kind) => count(w, player, |t| t.made += 1),
            Event::Built { player, .. } => count(w, player, |t| t.built += 1),
            Event::Brought { player, good, much, .. } => count(w, player, |t| match good {
                Good::Salt => t.salt += much.max(0) as u32,
                Good::Glow => t.glow += much.max(0) as u32,
            }),
            Event::Fell { unit, kind, player, by, .. } => {
                // Nobody mourns a mirror image.
                if w.units.get(unit).is_some_and(|u| u.image_until.is_some()) {
                    continue;
                }
                let theirs = [by, player].iter().all(|p| usize::from(p.0) < w.players.len()) && w.enemies(by, player);
                match (house(kind), theirs) {
                    (true, true) => count(w, by, |t| t.razed += 1),
                    (false, true) => count(w, by, |t| t.killed += 1),
                    _ => {}
                }
                if !house(kind) {
                    count(w, player, |t| t.lost += 1);
                }
            }
            _ => {}
        }
    }
    if w.tick.is_multiple_of(SAMPLE) {
        let army = armies(w, rules);
        for (p, army) in w.players.iter_mut().zip(army) {
            let t = &mut p.tally;
            // A minute's worth, from what came in since the last point.
            let before: u32 = t.income.iter().map(|i| i / 6).sum();
            t.income.push((t.salt + t.glow).saturating_sub(before) * 6);
            t.army.push(army);
        }
    }
}
fn count(w: &mut World, p: PlayerId, one: impl FnOnce(&mut Tally)) {
    if let Some(p) = w.players.get_mut(usize::from(p.0)) {
        one(&mut p.tally);
    }
}

/// What one of these has cost, Salt and Glow; for those that are fused, their parts.
pub fn price(rules: &Rules, kind: KindId) -> (i32, i32) {
    let k = rules.kind(kind);
    if k.fused_of.is_empty() {
        let brood = i32::from(k.brood.max(1));
        return (k.salt / brood, k.glow / brood);
    }
    let parts = k.fused_of.iter().filter(|p| rules.kind(**p).fused_of.is_empty()).map(|p| price(rules, *p));
    parts.fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1))
}
pub fn is_army(k: &Kind) -> bool {
    !k.worker && k.size.is_none()
}
/// Value of the army of each player.
pub fn armies(w: &World, rules: &Rules) -> Vec<u32> {
    let mut sums = vec![0; w.players.len()];
    for (_, u) in w.units.iter().filter(|(_, u)| u.gone.is_none() && u.image_until.is_none()) {
        if is_army(rules.kind(u.kind))
            && let Some(sum) = sums.get_mut(usize::from(u.player.0))
        {
            let (salt, glow) = price(rules, u.kind);
            *sum += (salt + glow).max(0) as u32;
        }
    }
    sums
}
