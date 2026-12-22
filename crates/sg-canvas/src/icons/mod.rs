//! All icons by name: `kind.<key>`, `up.<key of the upgrade>`, and with the names of the contract `order.*`, `can.<Ability>`,
//! `ail.<Affliction>`, `shot.<ShotKind>`; the rest is `ui.*`.

mod brine;
mod rig;
mod signs;
mod upgrades;
mod vit;

use crate::{Picture, pen::Pen};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, PoisonError},
};

static MADE: Mutex<BTreeMap<String, Arc<Picture>>> = Mutex::new(BTreeMap::new());

/// 20 by 20 dots; drawn once, then kept. An unknown name gives a question mark in a stone.
pub fn icon(name: &str) -> Arc<Picture> {
    let mut made = MADE.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(m) = made.get(name) {
        return m.clone();
    }
    let mut p = Pen::new();
    let (group, what) = name.split_once('.').unwrap_or(("", name));
    let known = match group {
        "kind" => rig::draw(&mut p, what) || brine::draw(&mut p, what) || vit::draw(&mut p, what),
        "order" => signs::order(&mut p, what),
        "can" => signs::ability(&mut p, what),
        "ail" => signs::ailment(&mut p, what),
        "shot" => signs::shot(&mut p, what),
        "ui" => signs::sign(&mut p, what),
        "up" => upgrades::draw(&mut p, what),
        _ => false,
    };
    if !known {
        p = Pen::new();
        p.oval(10.0, 10.0, 8.5, 8.5, 0x5a6070).way(
            &[(7.0, 7.5), (8.5, 5.2), (11.5, 5.2), (13.0, 7.5), (10.0, 10.5), (10.0, 12.0)],
            1.8,
            0xf4e4c0,
        );
        p.oval(10.0, 15.0, 1.2, 1.2, 0xf4e4c0);
    }
    let m = Arc::new(p.done());
    made.insert(name.to_owned(), m.clone());
    m
}
