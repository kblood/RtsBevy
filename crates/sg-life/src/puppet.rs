//! One model that moves.

use crate::files::{Act, Ready};
use bevy::{
    light::NotShadowCaster,
    prelude::*,
    world_serialization::{WorldAssetRoot, WorldInstanceReady},
};
use std::time::Duration;

/// On the entity at the feet.
#[derive(Component, Default)]
pub struct Puppet {
    /// Moths throw no shadow.
    pub airy: bool,
    /// Parts with a mesh and their own paint. Empty until Bevy has built the model.
    pub pieces: Vec<(Entity, Handle<StandardMaterial>)>,
    bones: Option<Entity>,
    now: Option<Act>,
}
pub type Bones<'w, 's> =
    Query<'w, 's, (&'static mut AnimationPlayer, &'static mut AnimationTransitions, &'static mut AnimationGraphHandle)>;

pub fn enter(commands: &mut Commands, file: &Ready, at: Transform, airy: bool) -> Entity {
    // Hidden until the first pose.
    commands.spawn((WorldAssetRoot(file.scene.clone()), at, Visibility::Hidden, Puppet { airy, ..default() })).id()
}

pub fn ready(
    done: On<WorldInstanceReady>,
    mut commands: Commands,
    mut puppets: Query<&mut Puppet>,
    children: Query<&Children>,
    players: Query<(), With<AnimationPlayer>>,
    painted: Query<&MeshMaterial3d<StandardMaterial>>,
) {
    let Ok(mut puppet) = puppets.get_mut(done.entity) else { return };
    puppet.pieces.clear();
    for e in children.iter_descendants(done.entity) {
        if players.contains(e) {
            puppet.bones = Some(e);
            commands.entity(e).insert((AnimationGraphHandle::default(), AnimationTransitions::new()));
        }
        if let Ok(paint) = painted.get(e) {
            puppet.pieces.push((e, paint.0.clone()));
            if puppet.airy {
                commands.entity(e).insert(NotShadowCaster);
            }
        }
    }
}

impl Puppet {
    pub fn built(&self) -> bool {
        !self.pieces.is_empty()
    }
    /// The clip, `clock` seconds into it. The clock is ours, so that pausing and other speeds of the game need nothing more.
    /// False: the bones are not there yet.
    pub fn pose(&mut self, bones: &mut Bones, file: &Ready, act: Act, clock: f32) -> bool {
        let Some(e) = self.bones else { return false };
        let Ok((mut player, mut change, mut graph)) = bones.get_mut(e) else { return false };
        if graph.0 != file.graph {
            graph.0 = file.graph.clone();
        }
        let node = file.nodes[act as usize];
        if self.now != Some(act) {
            let slow = if self.now.is_none() { 0.01 } else { 0.14 };
            change.play(&mut player, node, Duration::from_secs_f32(slow)).repeat().set_speed(0.0);
            self.now = Some(act);
        }
        if let Some(a) = player.animation_mut(node) {
            a.set_seek_time(clock);
        }
        true
    }
    /// Nobody looks: Bevy leaves bones without a graph alone, which is what costs the time.
    pub fn sleep(&mut self, bones: &mut Bones) {
        let Some(e) = self.bones.filter(|_| self.now.is_some()) else { return };
        let Ok((mut player, mut change, mut graph)) = bones.get_mut(e) else { return };
        player.stop_all();
        *change = AnimationTransitions::new();
        graph.0 = Handle::default();
        self.now = None;
    }
}
