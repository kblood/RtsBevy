use sg_contract::*;

/// Counts up when old saves can no longer be read.
const SAVE: u32 = 1;

pub fn save(w: &World) -> Vec<u8> {
    serde_json::to_vec(&(SAVE, w)).unwrap_or_default()
}
/// The world as it was, checked so far that no later step can fall over it.
pub fn load(bytes: &[u8]) -> Result<World, String> {
    // The number alone first: the rest of an old save may not even have the right shape.
    let (version, _): (u32, serde::de::IgnoredAny) = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if version != SAVE {
        return Err(format!("save of version {version}, this game reads {SAVE}"));
    }
    let (_, mut w): (u32, World) = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let players = w.players.len();
    let tiles = usize::from(w.map.wide) * usize::from(w.map.high);
    let known = w.known.len() == players && w.known.iter().all(|k| k.tiles.len() == tiles);
    let owned = w.units.iter().all(|(_, u)| usize::from(u.player.0) < players);
    if tiles == 0 || w.map.cells.len() != tiles || players == 0 || w.minds.len() != players || w.income.len() != players || !known || !owned
    {
        return Err("damaged save".into());
    }
    w.sort_grid();
    Ok(w)
}
