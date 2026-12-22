//! Few real lights for many glows: those nearest to what the player looks at have them. A light fades in and out when it changes hands.

use bevy::prelude::*;
use sg_view::{Game, Glow, Options, Rig};

/// Real lights by quality: low, middle, high.
const POOL: [usize; 3] = [4, 12, 20];
/// So many of them are only fading out.
const SPARE: usize = 2;
/// Lumens of a torch: it must show in the evening sun.
const TORCH: f32 = 130_000.0;
/// Explosions are over this: they cannot wait for their light.
const STRONG: f32 = 2.0;
/// Seconds between two looks at who is near.
const PAUSE: f32 = 0.2;

/// A real light and to whom it is lent.
#[derive(Component)]
pub struct Lent {
    to: Option<Entity>,
    /// Still among the nearest; else it fades and is free afterwards.
    wanted: bool,
    strength: f32,
    /// Remembered, so that it can fade when its glow is gone.
    last: Glow,
}

pub fn hang(mut commands: Commands) {
    let none = Glow { colour: Color::WHITE, reach: 6.0, power: 0.0, flicker: 0.0 };
    for _ in 0..POOL[2] {
        commands.spawn((
            Lent { to: None, wanted: false, strength: 0.0, last: none },
            PointLight { intensity: 0.0, range: 6.0, radius: 0.08, ..default() },
            Transform::default(),
            Visibility::Hidden,
        ));
    }
}

/// A few times a second, and at once when the camera jumps or something flares up: who is nearest to what the player looks at?
pub fn lend(
    time: Res<Time>,
    options: Res<Options>,
    rig: Res<Rig>,
    game: Res<Game>,
    glows: Query<(Entity, &Glow, &GlobalTransform)>,
    mut lent: Query<&mut Lent>,
    mut near: Local<Vec<(f32, Entity)>>,
    mut last: Local<(f32, Vec3, f32)>,
) {
    let focus = rig.focus;
    let (wait, from, far) = &mut *last;
    *wait -= time.delta_secs();
    let jumped = focus.distance(*from) > 4.0 || (rig.far - *far).abs() > 6.0;
    let flares = |g: &Glow, e: Entity| g.power > STRONG && lent.iter().all(|l| l.to != Some(e));
    if *wait > 0.0 && !jumped && !glows.iter().any(|(e, g, _)| flares(g, e)) {
        return;
    }
    (*wait, *from, *far) = (PAUSE, focus, rig.far);
    near.clear();
    for (entity, glow, at) in &glows {
        let at = at.translation();
        // One frame old at least, or it has no place yet; and nothing unseen gives itself away.
        if glow.power <= 0.0 || at == Vec3::ZERO || !game.inside(at).is_some_and(|t| game.known(t) == 2) {
            continue;
        }
        let far = at.distance(focus) - 2.0 * glow.power.min(4.0) - if glow.power > STRONG { 6.0 } else { 0.0 };
        if far < rig.far * 1.5 + 12.0 {
            near.push((far, entity));
        }
    }
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    let count = POOL[usize::from(options.quality).min(2)];
    let most = count - SPARE;
    // Who has a light keeps it until somebody is clearly nearer.
    let limit = near.get(most).map_or(f32::MAX, |n| n.0);
    near.retain(|(far, entity)| *far < limit || (*far < limit + 2.5 && lent.iter().any(|l| l.to == Some(*entity))));
    near.truncate(most);

    for (nr, mut l) in lent.iter_mut().enumerate() {
        l.wanted = nr < count && l.to.is_some_and(|e| near.iter().any(|n| n.1 == e));
        if let Some(e) = l.to.filter(|_| l.wanted) {
            near.retain(|n| n.1 != e);
        }
    }
    for (far, e) in near.iter() {
        // The one that has faded most.
        let free = lent.iter_mut().take(count).filter(|l| !l.wanted).min_by(|a, b| a.strength.total_cmp(&b.strength));
        let Some(mut l) = free else { break };
        (l.to, l.wanted) = (Some(*e), true);
        l.strength = if jumped || *far < 0.0 { 1.0 } else { 0.0 };
    }
}

pub fn shine(
    time: Res<Time>,
    options: Res<Options>,
    glows: Query<(&Glow, &GlobalTransform), Without<Lent>>,
    mut lent: Query<(&mut Lent, &mut PointLight, &mut Transform, &mut Visibility)>,
) {
    let (t, step) = (time.elapsed_secs_wrapped(), time.delta_secs() * 5.0);
    for (nr, (mut l, mut light, mut at, mut visible)) in lent.iter_mut().enumerate() {
        match l.to.and_then(|e| glows.get(e).ok()) {
            Some((glow, place)) => {
                l.last = *glow;
                at.translation = place.translation();
            }
            None => l.wanted = false,
        }
        let goal = if l.wanted { 1.0 } else { 0.0 };
        l.strength += (goal - l.strength).clamp(-step, step);
        if l.strength <= 0.0 {
            l.to = None;
        }
        // Three waves that never meet: no two flames move alike.
        let n = nr as f32 * 1.7;
        let wave = (t * 9.1 + n).sin() * 0.4 + (t * 15.7 + n * 2.3).sin() * 0.3 + (t * 3.3 + n * 4.1).sin() * 0.3;
        let calm = if options.calm { 0.3 } else { 1.0 };
        let flicker = 1.0 - l.last.flicker * calm * (0.16 + 0.16 * wave);
        light.color = l.last.colour;
        light.range = l.last.reach;
        light.intensity = TORCH * l.last.power * l.strength * flicker;
        visible.set_if_neq(if l.strength > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
    }
}
