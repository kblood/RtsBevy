//! Who fuses with whom: as many as the units give, nearest together.

use sg_contract::*;

/// One that may be used: which, its kind, where.
pub type Part = (UnitId, KindId, Pos);

/// How often `recipe` can be made of `parts`.
pub fn times(recipe: &[KindId], parts: &[Part]) -> u32 {
    let count = |k: KindId, of: &mut dyn Iterator<Item = KindId>| of.filter(|x| *x == k).count() as u32;
    recipe
        .iter()
        .map(|k| count(*k, &mut parts.iter().map(|p| p.1)) / count(*k, &mut recipe.iter().copied()).max(1))
        .min()
        .unwrap_or(0)
}

/// Groups in the order of the recipe. First always the nearest that are left, then neighbours exchange parts as long as that shortens ways.
pub fn groups(recipe: &[KindId], parts: &[Part]) -> Vec<Vec<Part>> {
    let much = times(recipe, parts) as usize;
    let mut left = parts.to_vec();
    let mut all: Vec<Vec<Part>> = Vec::with_capacity(much);
    while all.len() < much {
        let best = left.iter().filter(|p| p.1 == recipe[0]).filter_map(|first| gather(recipe, *first, &left)).min_by_key(|g| spread(g));
        let Some(group) = best else { break };
        left.retain(|p| group.iter().all(|g| g.0 != p.0));
        all.push(group);
    }
    exchange(&mut all, recipe.len());
    all
}

/// `first` and the nearest others that the recipe wants.
fn gather(recipe: &[KindId], first: Part, left: &[Part]) -> Option<Vec<Part>> {
    let mut group = vec![first];
    for kind in &recipe[1..] {
        let near = left.iter().filter(|p| p.1 == *kind && group.iter().all(|g| g.0 != p.0)).min_by_key(|p| (p.2.dist2(first.2), p.0))?;
        group.push(*near);
    }
    Some(group)
}
fn spread(group: &[Part]) -> i64 {
    group.iter().enumerate().flat_map(|(i, a)| group[i + 1..].iter().map(|b| a.2.dist2(b.2))).sum()
}
fn exchange(all: &mut [Vec<Part>], long: usize) {
    // Four rounds are enough for the crowds there are; each only ever makes it better.
    for _ in 0..4 {
        let mut better = false;
        for a in 0..all.len() {
            for b in a + 1..all.len() {
                for i in 0..long {
                    for j in 0..long {
                        if all[a][i].1 != all[b][j].1 {
                            continue;
                        }
                        let before = spread(&all[a]) + spread(&all[b]);
                        let (p, q) = (all[a][i], all[b][j]);
                        (all[a][i], all[b][j]) = (q, p);
                        if spread(&all[a]) + spread(&all[b]) < before {
                            better = true;
                        } else {
                            (all[a][i], all[b][j]) = (p, q);
                        }
                    }
                }
            }
        }
        if !better {
            break;
        }
    }
}
