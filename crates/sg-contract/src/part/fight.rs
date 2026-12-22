use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct FightPart {
    pub target: Option<UnitId>,
    /// By weapon: tick from which it may shoot again.
    pub ready: Vec<u32>,
    /// A blow under way: weapon, tick at which it strikes, at whom.
    pub blow: Option<(u8, u32, UnitId)>,
    pub last_hurt: u32,
    pub last_hurt_by: Option<PlayerId>,
    /// Last time it attacked.
    pub last_blow: u32,
    pub kills: u32,
    /// The blow under way goes at the ground here, and its unit id means nothing.
    pub blow_at: Option<Pos>,
    /// Where an idle one stood before it went for somebody; it comes back.
    pub post: Option<Pos>,
    /// An idle one was hit from where it sees nobody: goes and looks there until then.
    pub hint: Option<(Pos, u32)>,
    /// Where it last saw whom it was told to attack.
    pub seen_at: Option<(UnitId, Pos)>,
    /// Somebody it cannot get at, and until when it leaves them alone.
    pub skip: Option<(UnitId, u32)>,
    /// Last tick it had a target.
    pub busy: u32,
    /// Last time it ran from a hit.
    pub fled: u32,
    /// Flung there by another lane, since when.
    pub flung: Option<(Pos, u32)>,
    /// `AttackGround` began at a wreck: done when that is gone.
    pub on_wreck: bool,
}
