//! `assets/models/<key>.json`, written by art/forge.py.

use serde::Deserialize;
use std::{collections::BTreeMap, path::Path};

#[derive(Clone, Debug, Deserialize)]
pub struct Sheet {
    pub id: String,
    pub name: String,
    pub side: String,
    /// Metres.
    pub height: f32,
    /// "idle", "attack_a" ...
    pub clips: BTreeMap<String, ClipSheet>,
    pub attacks: BTreeMap<String, AttackSheet>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct ClipSheet {
    pub seconds: f32,
    #[serde(rename = "loop")]
    pub loops: bool,
    /// Metres a second of `walk`, as drawn.
    #[serde(default)]
    pub speed: Option<f32>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct AttackSheet {
    pub label: String,
    pub hit_at: Vec<f32>,
    /// "#rrggbb"
    pub color: String,
    /// Where the shot leaves: a bone and a place in the model at rest, in Blender's axes (z up, front -y).
    #[serde(default)]
    pub bone: Option<String>,
    #[serde(default)]
    pub at: [f32; 3],
}
impl Sheet {
    pub fn read(file: &Path) -> Option<Sheet> {
        let text = std::fs::read_to_string(file).ok()?;
        serde_json::from_str(&text).map_err(|e| eprintln!("{}: {e}", file.display())).ok()
    }
}
