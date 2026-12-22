//! Options, the last table and the list of saves on the disk. What cannot be read is as if it were not there.

use crate::book::Slot;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use sg_contract::{People, Setup};
use sg_view::{Folder, Options};
use std::collections::BTreeMap;

/// Written when somebody leaves a game; the other numbers are the quick save and three places.
pub const LEFT: u8 = 9;
const SLOTS: [u8; 5] = [0, 1, 2, 3, LEFT];

/// A save is large; what the menu shows of it stands beside it.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Line {
    pub level: String,
    pub seconds: u32,
    pub people: Option<People>,
}

fn read<T: DeserializeOwned>(folder: &Folder, name: &str) -> Option<T> {
    serde_json::from_slice(&std::fs::read(folder.0.as_ref()?.join(name)).ok()?).ok()
}
fn write<T: Serialize>(folder: &Folder, name: &str, what: &T) {
    if let Some(folder) = &folder.0
        && let Ok(text) = serde_json::to_vec_pretty(what)
    {
        let _ = std::fs::create_dir_all(folder);
        let _ = std::fs::write(folder.join(name), text);
    }
}

pub fn read_options(folder: &Folder) -> Option<Options> {
    let mut o: Options = read(folder, "options.json")?;
    (o.sound, o.music, o.quality, o.hud) = (o.sound.min(10), o.music.min(10), o.quality.min(2), o.hud.min(5));
    Some(o)
}
pub fn write_options(folder: &Folder, options: &Options) {
    write(folder, "options.json", options);
}
/// People, opponents and map chosen last.
pub fn read_table(folder: &Folder) -> Option<Setup> {
    read(folder, "table.json")
}
pub fn write_table(folder: &Folder, setup: &Setup) {
    write(folder, "table.json", setup);
}

/// Chapters of the story that were won.
pub fn read_told(folder: &Folder) -> Vec<String> {
    read(folder, "story.json").unwrap_or_default()
}
pub fn write_told(folder: &Folder, told: &[String]) {
    write(folder, "story.json", &told);
}

fn lines(folder: &Folder) -> BTreeMap<u8, Line> {
    read(folder, "saves.json").unwrap_or_default()
}
pub fn note(folder: &Folder, nr: u8, line: Line) {
    if folder.0.is_some() {
        let mut all = lines(folder);
        all.insert(nr, line);
        write(folder, "saves.json", &all);
    }
}
/// The saves that are there, newest first.
pub fn slots(folder: &Folder) -> Vec<Slot> {
    if folder.0.is_none() {
        return Vec::new();
    }
    let lines = lines(folder);
    let mut found: Vec<(u64, Slot)> = SLOTS
        .into_iter()
        .filter_map(|nr| {
            let written = std::fs::metadata(folder.slot(nr)?).ok()?.modified().ok()?;
            let age = written.elapsed().map_or(0, |d| d.as_secs());
            let line = lines.get(&nr).cloned().unwrap_or_default();
            Some((age, Slot { nr, level: line.level, seconds: line.seconds, people: line.people, age: age / 60 }))
        })
        .collect();
    found.sort_by_key(|f| f.0);
    found.into_iter().map(|f| f.1).collect()
}
