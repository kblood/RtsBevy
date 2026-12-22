//! All numbers of the game, our own, and what the model files say about their clips (`sheet.rs`), so that rules and pictures agree.
//! Owner: lane `rules`. Everybody reads. The thoughts behind the numbers: docs/BALANCE.md.

#![forbid(unsafe_code)]

mod abilities;
mod brine;
pub mod keys;
mod rig;
mod row;
mod sheet;
mod upgrades;
mod vit;
pub mod words;

#[cfg(test)]
mod tests;

pub use sheet::{AttackSheet, ClipSheet, Sheet};

use sg_contract::{KindId, Rules};
use std::path::Path;

/// The tables alone, without any file. For the simulation, the tests and the match program.
pub fn rules() -> Rules {
    let rows: Vec<row::Row> = [rig::units(), brine::units(), vit::units(), rig::buildings(), brine::buildings(), vit::buildings()]
        .into_iter()
        .flatten()
        .collect();
    let mut rules = Rules { kinds: rows.iter().map(|r| r.kind.clone()).collect(), abilities: abilities::abilities(), ..Rules::default() };
    for (i, r) in rows.iter().enumerate() {
        let made_by = (!r.by.is_empty()).then(|| rules.named(r.by));
        let needs = r.needs.iter().map(|n| rules.named(n)).collect();
        let fused_of = r.of.iter().map(|n| rules.named(n)).collect();
        let k = &mut rules.kinds[i];
        (k.made_by, k.needs, k.fused_of) = (made_by, needs, fused_of);
    }
    rules.upgrades = upgrades::upgrades(&rules);
    rules
}

/// Salt and Glow that are in ONE of this kind: its share of the brood, the shards it is fused of. For the value of an army.
pub fn worth(rules: &Rules, kind: KindId) -> (i32, i32) {
    let k = rules.kind(kind);
    let brood = i32::from(k.brood.max(1));
    k.fused_of.iter().map(|s| worth(rules, *s)).fold((k.salt / brood, k.glow / brood), |a, b| (a.0 + b.0, a.1 + b.1))
}

/// The model files by kind number; `None` while a model does not exist yet. For pictures only: no rule depends on a file.
pub fn sheets(assets: &Path, rules: &Rules) -> Vec<Option<Sheet>> {
    rules.kinds.iter().map(|k| Sheet::read(&assets.join("models").join(format!("{}.json", k.key)))).collect()
}
