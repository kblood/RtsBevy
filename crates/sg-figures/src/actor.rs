//! One model that moves. Whoever leads it writes `want`, `awake`, `coat`, `player`, `swivel` and `burden`.

use crate::{
    clips::{Gait, Pace, Want, fade},
    coats::{Coat, Coats, Stuff},
    models::{File, Models},
};
use bevy::{
    gltf::GltfMaterialName,
    light::NotShadowCaster,
    prelude::*,
    world_serialization::{WorldAssetRoot, WorldInstanceReady},
};
use sg_view::{
    Game, Mode,
    c::{Clip, KindId, People},
};
use std::time::Duration;

/// On the entity at the feet; the model is a child of it.
#[derive(Component)]
pub struct Actor {
    pub kind: KindId,
    pub holder: Entity,
    pub want: Want,
    /// False: nobody looks, the bones stand still.
    pub awake: bool,
    pub coat: Coat,
    pub player: u8,
    pub worn: Option<(Coat, u8)>,
    /// Of the turret against the hull, in radians.
    pub swivel: f32,
    /// Size of the load on its back, 0 to 1.
    pub burden: f32,
    pub seed: u32,
    /// Parts with a mesh. Empty until the model is there.
    pub pieces: Vec<(Entity, Stuff)>,
    pub lamp: Option<Entity>,
    pub lit: bool,
    /// The entity with the clips; none for a stand-in.
    bones: Option<Entity>,
    turret: Option<Entity>,
    load: Option<Entity>,
    now: Option<(Clip, u32)>,
    clock: f32,
    slept: f32,
}
impl Actor {
    /// From the pool for somebody else of the same kind.
    pub fn anew(&mut self, seed: u32) {
        self.want = Want::round(Clip::Idle, 1.0);
        self.now = None;
        (self.swivel, self.burden, self.clock, self.slept) = (0.0, 0.0, 0.0, 0.0);
        self.seed = seed;
        self.awake = true;
    }
}
/// On the child with the model: whose it is.
#[derive(Component)]
pub struct Holder(pub Entity);

/// A new model. `None` while its file is still being read.
pub fn enter(
    commands: &mut Commands,
    models: &Models,
    coats: &Coats,
    kind: KindId,
    player: u8,
    seed: u32,
    at: Transform,
) -> Option<Entity> {
    let model = models.get(kind)?;
    let body = match &model.file {
        File::Loading(_) => return None,
        _ => commands.spawn((at, Visibility::default())).id(),
    };
    let mut holder = commands.spawn((Holder(body), ChildOf(body)));
    let id = holder.id();
    let mut pieces = Vec::new();
    match &model.file {
        File::Ready(r) => {
            // Hidden until the first pose, or it would stand there with stretched arms for a moment.
            holder.insert((WorldAssetRoot(r.scene.clone()), Transform::default(), Visibility::Hidden));
        }
        _ => {
            holder.insert((
                Mesh3d(models.plain.clone()),
                MeshMaterial3d(coats.team(player).clone()),
                Transform::default(),
                Visibility::Inherited,
            ));
            pieces.push((id, Stuff::Team));
        }
    }
    commands.entity(body).insert(Actor {
        kind,
        holder: id,
        want: Want::round(Clip::Idle, 1.0),
        awake: true,
        coat: Coat::Own(0),
        player,
        worn: None,
        swivel: 0.0,
        burden: 0.0,
        seed,
        pieces,
        lamp: None,
        lit: false,
        bones: None,
        turret: None,
        load: None,
        now: None,
        clock: 0.0,
        slept: 0.0,
    });
    Some(body)
}

/// Bevy has built the bones of a model.
pub fn ready(
    done: On<WorldInstanceReady>,
    mut commands: Commands,
    coats: Option<ResMut<Coats>>,
    game: Res<Game>,
    holders: Query<&Holder>,
    mut actors: Query<&mut Actor>,
    children: Query<&Children>,
    players: Query<(), With<AnimationPlayer>>,
    names: Query<&Name>,
    painted: Query<(&MeshMaterial3d<StandardMaterial>, Option<&GltfMaterialName>)>,
) {
    let Ok(holder) = holders.get(done.entity) else { return };
    let Ok(mut actor) = actors.get_mut(holder.0) else { return };
    let Some(mut coats) = coats else { return };
    let people = game.rules.kinds.get(usize::from(actor.kind.0)).map_or(People::Rig, |k| k.people);
    actor.pieces.clear();
    actor.worn = None;
    for e in children.iter_descendants(done.entity) {
        if players.contains(e) {
            actor.bones = Some(e);
            commands.entity(e).insert((AnimationGraphHandle(Handle::default()), AnimationTransitions::new()));
        }
        if let Ok((material, name)) = painted.get(e) {
            let stuff = coats.stuff(name.map_or("body", |n| n.0.as_str()), people, &material.0);
            if matches!(stuff, Stuff::Shines(_)) {
                commands.entity(e).insert(NotShadowCaster);
            }
            actor.pieces.push((e, stuff));
        } else if let Ok(name) = names.get(e) {
            match name.as_str() {
                "turret" => actor.turret = Some(e),
                "load" => actor.load = Some(e),
                "lamp" => actor.lamp = Some(e),
                _ => {}
            }
        }
    }
}

/// Seconds of the game in this frame.
pub fn passed(time: &Time, mode: Mode, game: &Game) -> f32 {
    time.delta_secs().min(0.1)
        * match mode {
            Mode::Title | Mode::Over => 1.0,
            Mode::Paused => 0.0,
            Mode::Play => game.speed as f32 / 100.0,
        }
}

/// Clips follow the clock of the game, not Bevy's: every running clip gets its place set by hand and has speed 0, so that blows stay in
/// step with the ticks, and pausing, other speeds and skipped frames need nothing more.
pub fn play(
    time: Res<Time>,
    mode: Res<Mode>,
    game: Res<Game>,
    models: Res<Models>,
    mut actors: Query<&mut Actor>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions, &mut AnimationGraphHandle)>,
    mut holders: Query<&mut Visibility, With<Holder>>,
) {
    let dt = passed(&time, *mode, &game);
    for mut actor in &mut actors {
        let actor = &mut *actor;
        let Some(bones) = actor.bones else { continue };
        let Some(model) = models.get(actor.kind) else { continue };
        let File::Ready(file) = &model.file else { continue };
        let want = actor.want;
        if let Pace::Loop(rate) = want.pace {
            actor.clock += dt * rate;
        }
        let Ok((mut player, mut change, mut graph)) = players.get_mut(bones) else { continue };
        if !actor.awake {
            // Bevy leaves bones without a graph alone, which is what costs the time.
            if graph.0 != Handle::default() {
                graph.0 = Handle::default();
            }
            actor.slept += dt;
            continue;
        }
        if graph.0 != file.graph {
            graph.0 = file.graph.clone();
        }
        let node = file.nodes[want.clip as usize];
        let long = model.gait.long(want.clip);
        if actor.now != Some((want.clip, want.key)) {
            let was = actor.now.map(|n| n.0);
            if was.is_none() {
                // New, or from the pool: nothing of the last one may shine through.
                player.stop_all();
                *change = AnimationTransitions::new();
                if let Ok(mut seen) = holders.get_mut(actor.holder) {
                    *seen = Visibility::Inherited;
                }
            }
            // Loops begin somewhere, so that a crowd is not in step.
            actor.clock = (actor.seed % 97) as f32 / 97.0 * long;
            // A loop that fades out runs on by itself.
            if let Some(old) = was
                && matches!(old, Clip::Walk | Clip::Idle | Clip::Work | Clip::SetIdle)
                && let Some(a) = player.animation_mut(file.nodes[old as usize])
            {
                a.set_speed(1.0);
            }
            let slow = if actor.slept > 0.3 { 0.01 } else { fade(was, want.clip) };
            change.play(&mut player, node, Duration::from_secs_f32(slow)).repeat().set_speed(0.0);
            actor.now = Some((want.clip, want.key));
        }
        actor.slept = 0.0;
        match want.pace {
            Pace::Loop(_) => actor.clock = actor.clock.rem_euclid(long),
            Pace::At(t) => actor.clock = t.clamp(0.0, (long - 0.002).max(0.0)),
        }
        if let Some(a) = player.animation_mut(node) {
            a.set_seek_time(actor.clock);
        }
    }
}

/// After the clips, which write every bone: turrets look where the gun points, loads are as large as what is carried.
pub fn bones(actors: Query<&Actor>, mut places: Query<&mut Transform, Without<Actor>>) {
    for actor in &actors {
        let Some((clip, _)) = actor.now.filter(|_| actor.awake) else { continue };
        // Falling, the turret goes its own way.
        if let Some(turret) = actor.turret
            && clip != Clip::Death
            && let Ok(mut t) = places.get_mut(turret)
        {
            t.rotation = Quat::from_rotation_y(actor.swivel);
        }
        if let Some(load) = actor.load
            && let Ok(mut t) = places.get_mut(load)
        {
            t.scale = Vec3::splat(if actor.burden > 0.0 { 0.45 + 0.55 * actor.burden.min(1.0) } else { 0.001 });
        }
    }
}

/// How the walk of a model of this size looks: a larger one takes longer strides.
pub fn sized(gait: &Gait, size: f32) -> Gait {
    Gait { walk: gait.walk * size, ..*gait }
}
