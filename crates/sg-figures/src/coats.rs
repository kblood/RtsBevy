//! What bodies are painted with. All models share a few materials: one for the bodies of each people, one for metal, one for each player's parts, and the
//! same again for hidden ones, false images, memories and wrecks.

use crate::{actor::Actor, stage::Figure};
use bevy::{platform::collections::HashMap, prelude::*};
use sg_view::{COLOURS, Game, Glow, c::People};

const PLAYERS: usize = COLOURS.len();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coat {
    /// Its own colours, by age: the older ones of the Brine shine a little.
    Own(u8),
    /// Melts together with others.
    Hot,
    /// Hidden: half see-through.
    Faint,
    /// A false image, for its owner.
    Image,
    /// Remembered in the fog.
    Grey,
    /// A wreck.
    Burnt,
}

/// What a part of a model is, by the name of its material.
#[derive(Clone)]
pub enum Stuff {
    /// Paint, wet skin or glass.
    Body(People),
    Metal,
    Team,
    Shines(Handle<StandardMaterial>),
}

#[derive(Resource)]
pub struct Coats {
    /// By people and age.
    body: [[Handle<StandardMaterial>; 3]; 3],
    metal: Handle<StandardMaterial>,
    team: [Handle<StandardMaterial>; PLAYERS],
    hot: Handle<StandardMaterial>,
    faint: Handle<StandardMaterial>,
    faint_team: [Handle<StandardMaterial>; PLAYERS],
    image: Handle<StandardMaterial>,
    grey: Handle<StandardMaterial>,
    grey_team: [Handle<StandardMaterial>; PLAYERS],
    burnt: Handle<StandardMaterial>,
    burnt_team: [Handle<StandardMaterial>; PLAYERS],
    /// Shining parts by name, the same for all models: the name says the colour and how strongly.
    shining: HashMap<String, Handle<StandardMaterial>>,
}
impl Coats {
    pub fn stuff(&mut self, name: &str, people: People, own: &Handle<StandardMaterial>) -> Stuff {
        match name {
            "body" => Stuff::Body(people),
            "metal" => Stuff::Metal,
            "team" => Stuff::Team,
            _ => {
                if !self.shining.contains_key(name) {
                    self.shining.insert(name.to_owned(), own.clone());
                }
                Stuff::Shines(self.shining.get(name).unwrap_or(own).clone())
            }
        }
    }
    fn of<'a>(&'a self, stuff: &'a Stuff, coat: Coat, player: u8) -> &'a Handle<StandardMaterial> {
        let p = usize::from(player) % PLAYERS;
        match (coat, stuff) {
            (Coat::Own(_) | Coat::Faint | Coat::Hot, Stuff::Shines(own)) => own,
            (Coat::Own(age), Stuff::Body(people)) => &self.body[*people as usize][usize::from(age.min(2))],
            (Coat::Own(_), Stuff::Metal) => &self.metal,
            (Coat::Own(_) | Coat::Hot, Stuff::Team) => &self.team[p],
            (Coat::Hot, _) => &self.hot,
            (Coat::Faint, Stuff::Team) => &self.faint_team[p],
            (Coat::Faint, _) => &self.faint,
            (Coat::Image, _) => &self.image,
            (Coat::Grey, Stuff::Team) => &self.grey_team[p],
            (Coat::Grey, _) => &self.grey,
            (Coat::Burnt, Stuff::Team) => &self.burnt_team[p],
            (Coat::Burnt, _) => &self.burnt,
        }
    }
    pub fn team(&self, player: u8) -> &Handle<StandardMaterial> {
        &self.team[usize::from(player) % PLAYERS]
    }
}

pub fn mix(mut commands: Commands, mut materials: ResMut<Assets<StandardMaterial>>) {
    let players: [LinearRgba; PLAYERS] = std::array::from_fn(|i| COLOURS[i].to_linear());
    // The colour of a corner is multiplied with `base`.
    let solid = StandardMaterial { perceptual_roughness: 0.6, double_sided: true, cull_mode: None, ..default() };
    let seen_through = StandardMaterial { perceptual_roughness: 0.6, alpha_mode: AlphaMode::Blend, ..default() };
    let mut own = |base: [f32; 3], light: [f32; 3]| {
        materials.add(StandardMaterial {
            base_color: Color::linear_rgb(base[0], base[1], base[2]),
            emissive: LinearRgba::rgb(light[0], light[1], light[2]),
            ..solid.clone()
        })
    };
    let hot = own([1.0, 0.95, 0.85], [1.5, 1.15, 0.7]);
    let grey = own([0.3, 0.32, 0.37], [0.016, 0.018, 0.022]);
    let burnt = own([0.14, 0.125, 0.12], [0.0; 3]);
    let team = players.map(|c| own([c.red, c.green, c.blue], [c.red * 0.05, c.green * 0.05, c.blue * 0.05]));
    let dim = |c: LinearRgba, much: f32, grey: f32| [c.red * much + grey, c.green * much + grey, c.blue * much + grey];
    let grey_team = players.map(|c| own(dim(c, 0.25, 0.06), [0.0; 3]));
    let burnt_team = players.map(|c| own(dim(c, 0.2, 0.02), [0.0; 3]));
    // Painted tin, skin that has just come out of the water, and glass: the sun behind a pane shines through it.
    let ages = [([1.0, 1.0, 1.0], [0.0, 0.0, 0.0]), ([1.04, 1.06, 1.06], [0.012, 0.04, 0.045]), ([1.08, 1.12, 1.12], [0.03, 0.1, 0.11])];
    let body = [(0.72, 0.5, 0.0, 1.0), (0.36, 0.55, 0.0, 1.0), (0.2, 0.7, 0.32, 1.22)].map(
        |(rough, mirrors, through, bright): (f32, f32, f32, f32)| {
            ages.map(|(base, light): ([f32; 3], [f32; 3])| {
                materials.add(StandardMaterial {
                    base_color: Color::linear_rgb(base[0] * bright, base[1] * bright, base[2] * bright),
                    emissive: LinearRgba::rgb(light[0], light[1], light[2]),
                    perceptual_roughness: rough,
                    reflectance: mirrors,
                    diffuse_transmission: through,
                    ..solid.clone()
                })
            })
        },
    );
    // There is little for metal to mirror on a beach: mostly metal looks brown. So it is bright paint with a hard gleam.
    let metal = materials.add(StandardMaterial {
        base_color: Color::linear_rgb(1.3, 1.24, 1.14),
        metallic: 0.28,
        perceptual_roughness: 0.26,
        reflectance: 0.75,
        ..solid.clone()
    });
    let faint = materials.add(StandardMaterial { base_color: Color::linear_rgba(0.75, 0.88, 1.0, 0.38), ..seen_through.clone() });
    let faint_team = players
        .map(|c| materials.add(StandardMaterial { base_color: Color::linear_rgba(c.red, c.green, c.blue, 0.6), ..seen_through.clone() }));
    let image = materials.add(StandardMaterial { base_color: Color::linear_rgba(0.8, 0.7, 1.0, 0.55), ..seen_through });
    commands.insert_resource(Coats {
        body,
        metal,
        team,
        hot,
        faint,
        faint_team,
        image,
        grey,
        grey_team,
        burnt,
        burnt_team,
        shining: HashMap::default(),
    });
}

/// Puts on what `follow` chose, only when it changes; and lights the lamps of buildings.
pub fn wear(
    mut commands: Commands,
    coats: Res<Coats>,
    game: Res<Game>,
    mut actors: Query<(&mut Actor, &Figure)>,
    mut painted: Query<&mut MeshMaterial3d<StandardMaterial>>,
) {
    for (mut actor, figure) in &mut actors {
        if actor.pieces.is_empty() {
            continue;
        }
        let now = (actor.coat, actor.player);
        if actor.worn != Some(now) {
            for (piece, stuff) in &actor.pieces {
                if let Ok(mut m) = painted.get_mut(*piece) {
                    let new = coats.of(stuff, now.0, now.1);
                    if m.0 != *new {
                        m.0 = new.clone();
                    }
                }
            }
            actor.worn = Some(now);
        }
        let Some(lamp) = actor.lamp else { continue };
        let lit = figure.shown && figure.lit;
        if lit != actor.lit {
            actor.lit = lit;
            if lit {
                // The lamp hangs close to the wall: more of it burns the paint away.
                let (colour, power) = match game.rules.kinds.get(usize::from(actor.kind.0)).map(|k| k.people) {
                    Some(People::Brine) => (Color::srgb(0.49, 1.0, 0.94), 0.22),
                    Some(People::Vit) => (Color::srgb(1.0, 0.93, 0.78), 0.28),
                    _ => (Color::srgb(1.0, 0.8, 0.46), 0.18),
                };
                commands.entity(lamp).insert(Glow { colour, reach: 5.0 + figure.wide, power, flicker: 0.1 });
            } else {
                commands.entity(lamp).remove::<Glow>();
            }
        }
    }
}

/// False images flicker, all in the same time: it is one material.
pub fn shimmer(time: Res<Time>, coats: Res<Coats>, actors: Query<&Actor>, mut materials: ResMut<Assets<StandardMaterial>>) {
    if !actors.iter().any(|a| a.awake && a.coat == Coat::Image) {
        return;
    }
    let t = time.elapsed_secs();
    if let Some(mut m) = materials.get_mut(&coats.image) {
        let wave = 0.5 + 0.35 * (t * 5.0).sin() + 0.15 * (t * 13.7).sin();
        m.base_color = Color::linear_rgba(0.75, 0.65 + 0.2 * wave, 1.0, 0.34 + 0.3 * wave);
        m.emissive = LinearRgba::rgb(0.12 * wave, 0.05, 0.25 * (1.2 - wave));
    }
}
