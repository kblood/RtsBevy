//! Who is where, among one's own.

use sg_contract::{Good, Kind, Pos, Unit, UnitId};
use sg_view::Game;

pub(crate) fn mine(game: &Game) -> impl Iterator<Item = (UnitId, &Unit, &Kind)> {
    let me = game.me;
    let kind = |u: &Unit| game.rules.kinds.get(usize::from(u.kind.0));
    game.sim.units.iter().filter(move |(_, u)| u.player == me && u.gone.is_none()).filter_map(move |(id, u)| Some((id, u, kind(u)?)))
}
/// The same as `sg-control` means with F1.
pub(crate) fn idle(game: &Game) -> Vec<UnitId> {
    let free = |u: &Unit, k: &Kind| k.worker && u.here() && u.orders.is_empty() && !u.harvest.working;
    mine(game).filter(|(_, u, k)| free(u, k)).map(|r| r.0).collect()
}
/// Those the player can see now and that still hold salt.
pub(crate) fn wrecks(game: &Game) -> Vec<Pos> {
    game.sim.wrecks.iter().filter(|(_, w)| w.salt > 0 && w.hp > 0 && game.known(w.at.tile()) == 2).map(|(_, w)| w.at).collect()
}
/// What came in during the last minute.
pub(crate) fn income(game: &Game, good: Good) -> i32 {
    let nr = u8::from(good == Good::Glow);
    let all = game.sim.income.get(usize::from(game.me.0));
    all.map_or(0, |i| i.recent.iter().filter(|r| r.1 == nr).map(|r| r.2).sum())
}
