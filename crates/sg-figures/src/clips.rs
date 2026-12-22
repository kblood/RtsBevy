//! Which clip a unit plays, and where in it. No engine.

use sg_view::c::{Affliction, Clip, HZ, Kind, Unit};

pub const CLIPS: usize = 11;
/// Names in the files, by [`Clip`].
pub const NAMES: [&str; CLIPS] =
    ["idle", "walk", "attack_a", "attack_b", "special", "death", "work", "set_idle", "set_attack", "spawn", "build"];
/// Slower than this, in metres a second, is standing.
const STANDS: f32 = 0.22;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pace {
    /// Round and round, so many times as fast as it was made.
    Loop(f32),
    /// Seconds into the clip; stays on the last picture.
    At(f32),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Want {
    pub clip: Clip,
    /// Another number starts the same clip anew.
    pub key: u32,
    pub pace: Pace,
}
impl Want {
    pub fn round(clip: Clip, rate: f32) -> Want {
        Want { clip, key: 0, pace: Pace::Loop(rate) }
    }
    pub fn at(clip: Clip, key: u32, seconds: f32) -> Want {
        Want { clip, key, pace: Pace::At(seconds) }
    }
}

/// What the choice needs of the model.
#[derive(Clone, Copy, Debug)]
pub struct Gait {
    /// Metres a second at which the feet do not slide.
    pub walk: f32,
    /// By [`Clip`].
    pub seconds: [f32; CLIPS],
    /// Seconds into the clip at which a blow strikes.
    pub hit: [f32; CLIPS],
    pub has: [bool; CLIPS],
}
impl Default for Gait {
    fn default() -> Self {
        Gait { walk: 1.0, seconds: [1.0; CLIPS], hit: [0.4; CLIPS], has: [true; CLIPS] }
    }
}
impl Gait {
    pub fn long(&self, c: Clip) -> f32 {
        self.seconds[c as usize].max(0.05)
    }
    /// The clip, or the one that stands in for it.
    pub fn or(&self, c: Clip) -> Clip {
        if self.has[c as usize] {
            return c;
        }
        match c {
            Clip::AttackB | Clip::SetAttack if self.has[Clip::AttackA as usize] => Clip::AttackA,
            _ => Clip::Idle,
        }
    }
}

/// How far a building is, 0 to 1, when it is being built, folded or unfolded.
pub fn built(u: &Unit, k: &Kind, now: f32) -> Option<f32> {
    if let Some(site) = &u.base.site {
        return Some((site.done as f32 / k.time.max(1) as f32).clamp(0.0, 1.0));
    }
    let until = u.rig.folding?;
    // The clip began with it; how long it takes depends on what its player has learnt.
    let whole = until.saturating_sub(u.clip_from).max(1) as f32;
    let open = (1.0 - (until as f32 - now) / whole).clamp(0.0, 1.0);
    Some(if u.rig.closing { 1.0 - open } else { open })
}

/// `now` in ticks with a fraction, `pace` in metres a second, `part` from [`built`], `own` a little more or less than 1.
pub fn choose(u: &Unit, k: &Kind, now: f32, pace: f32, gait: &Gait, part: Option<f32>, own: f32) -> Want {
    if let Some(part) = part {
        return if gait.has[Clip::Build as usize] {
            Want::at(Clip::Build, 0, part * gait.long(Clip::Build))
        } else {
            Want::at(Clip::Idle, 0, 0.0)
        };
    }
    let tick = now.max(0.0) as u32;
    let hurry = if u.has(Affliction::Overtime, tick) || u.rig.overtime { 1.6 } else { 1.0 };
    if u.rig.packed {
        // Packed and standing: the wheels stand still.
        return match gait.has[Clip::Walk as usize] {
            true => Want::round(Clip::Walk, if pace > STANDS { stride(pace, gait) } else { 0.0 }),
            false => Want::at(Clip::Build, 0, 0.0),
        };
    }
    let since = ((now - u.clip_from as f32) / HZ as f32).max(0.0);
    match u.clip {
        Clip::Special if u.busy_until as f32 > now && k.abilities.contains(&sg_view::c::Ability::Set) => {
            // The way into being set up, or back.
            let opens = u.brine.setting.unwrap_or(if u.rig.setting.is_some() { !u.set } else { u.set });
            let whole = u.busy_until.saturating_sub(u.clip_from).max(1) as f32 / HZ as f32;
            let t = (since / whole).clamp(0.0, 1.0);
            let clip = gait.or(Clip::Special);
            return Want::at(clip, u.clip_from, if opens { t } else { 1.0 - t } * gait.long(clip));
        }
        Clip::Death => return Want::at(gait.or(Clip::Death), 0, since),
        // The arms stay closed as long as they hold somebody.
        Clip::AttackB if u.brine.grab.is_some() => {
            let clip = gait.or(Clip::AttackB);
            return Want::at(clip, u.clip_from, since.min(gait.hit[clip as usize]));
        }
        Clip::AttackA | Clip::AttackB | Clip::SetAttack | Clip::Special | Clip::Spawn => {
            let clip = gait.or(u.clip);
            let t = if clip == Clip::Idle { f32::MAX } else { blow(u, k, clip, since * hurry, gait) };
            // Whoever is on its way again doesn't wait for the end of a gesture.
            let goes = pace > 0.6 && t > gait.hit[clip as usize] + 0.25;
            if t < gait.long(clip) && !goes {
                return Want::at(clip, u.clip_from, t);
            }
        }
        _ => {}
    }
    if pace > STANDS && k.size.is_none() && gait.has[Clip::Walk as usize] {
        return Want::round(Clip::Walk, stride(pace, gait));
    }
    let busy = u.clip == Clip::Work || !u.base.queue.is_empty() || !u.brine.eggs.is_empty();
    let rest = match () {
        _ if busy && gait.has[Clip::Work as usize] => Clip::Work,
        // Mending and starting wrecks: the Torcher has her torch for it, the others knock on it with what they have.
        _ if busy && k.size.is_none() && gait.has[Clip::Special as usize] => Clip::Special,
        _ if busy && k.size.is_none() && gait.has[Clip::AttackA as usize] => Clip::AttackA,
        _ if (u.set || u.clip == Clip::SetIdle) && gait.has[Clip::SetIdle as usize] => Clip::SetIdle,
        _ => Clip::Idle,
    };
    Want::round(rest, own * hurry)
}

/// So fast that the feet stay where they are.
fn stride(pace: f32, gait: &Gait) -> f32 {
    (pace / gait.walk.max(0.2)).clamp(0.4, 2.8)
}

/// Seconds into the clip, so that the blow in the picture falls when the one in the rules does, and is over before the next begins.
fn blow(u: &Unit, k: &Kind, clip: Clip, since: f32, gait: &Gait) -> f32 {
    let Some(weapon) = k.weapons.iter().find(|w| w.clip == u.clip) else { return since };
    let (long, hit) = (gait.long(clip), gait.hit[clip as usize]);
    let (windup, pause) = (weapon.windup.max(1) as f32 / HZ as f32, weapon.pause as f32 / HZ as f32);
    if since < windup {
        return since / windup * hit;
    }
    let rate = ((long - hit) / (pause - windup).max(0.1)).max(1.0);
    hit + (since - windup) * rate
}

/// Seconds from one clip to the next.
pub fn fade(from: Option<Clip>, to: Clip) -> f32 {
    use Clip::{AttackA, AttackB, Build, Death, SetAttack, Spawn, Special};
    match (from, to) {
        (None, _) | (_, Spawn) => 0.01,
        (Some(Build), _) | (_, Build) => 0.05,
        (_, AttackA | AttackB | SetAttack | Special) => 0.08,
        (_, Death) => 0.1,
        _ => 0.17,
    }
}
