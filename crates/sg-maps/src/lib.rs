//! Levels, how a game begins, who is out and who has won, and saves.
//!
//! Owner: lane `maps`. Maps are painted by code (`paint.rs`), each once, and appear for every player.

#![forbid(unsafe_code)]

mod arena;
mod battle;
mod crowd;
pub mod decor;
mod dice;
mod duel;
mod home;
mod missions;
mod out;
mod paint;
mod save;
mod showcase;
mod sketch;
#[cfg(test)]
mod tests;

pub use out::step;
pub use save::{load, save};
pub use sketch::sketch;

use sg_contract::*;

#[derive(Clone, Debug)]
pub struct Level {
    pub key: &'static str,
    pub name: Words,
    pub about: Words,
    /// 0: not in the menu of maps (`arena`, `showcase`). 1: a mission; peoples and opponent are fixed, start it with [`usual`].
    /// 2 to 4: a map for so many players.
    pub seats: u8,
}
#[rustfmt::skip]
const LEVELS: [Level; 15] = [
    Level { key: "twinbay", seats: 2, name: ["Twin Bay", "Tvillingebugten"], about: [
        "Two plateaus, two bays. The sea leads to the back door of the enemy, and the pans between you flood at high tide.",
        "To plateauer, to bugter. Havet fører til fjendens bagdør, og sandbankerne imellem jer oversvømmes ved højvande."] },
    Level { key: "saltflats", seats: 2, name: ["Salt Flats", "Saltsletten"], about: [
        "Open ground and salt wherever you look. March at low tide, or wade.",
        "Åbent land og salt, så langt øjet rækker. Gå ved lavvande, eller vad."] },
    Level { key: "fourtides", seats: 4, name: ["Four Tides", "Fire Tidevand"], about: [
        "Four channels meet in one lake. Everybody has a bridge to one neighbour and a ford to the other.",
        "Fire løb mødes i én sø. Alle har en bro til den ene nabo og et vadested til den anden."] },
    Level { key: "visiting", seats: 2, name: ["Visiting Hours", "Besøgstid"], about: [
        "The bay between you opens at low tide and closes at high tide. Guests who stay too long go home wet.",
        "Bugten imellem jer åbner ved lavvande og lukker ved højvande. Gæster, der bliver for længe, går hjem med våde sokker."] },
    Level { key: "elbow", seats: 2, name: ["Elbow Room", "Albueplads"], about: [
        "There is none. You can hear your neighbour snore, and it is three steps down to the street. For short evenings.",
        "Den er der ikke. Man kan høre naboen snorke, og der er tre trin ned til gaden. Til korte aftener."] },
    Level { key: "hightable", seats: 2, name: ["High Table", "Højbordet"], about: [
        "The best salt is served on the hill in the middle. Four ways up, a moat around it, and nobody has booked.",
        "Det bedste salt serveres på bakken i midten. Fire veje op, en voldgrav omkring, og ingen har bestilt bord."] },
    Level { key: "dice", seats: 4, name: ["Uncharted Shore", "Ukendt kyst"], about: [
        "For two to four. The sea draws a new coast for every game, and has never once asked where you would like your base.",
        "For to til fire. Havet tegner en ny kyst til hvert spil og har aldrig spurgt nogen, hvor de gerne vil have deres base."] },
    Level { key: "chairs", seats: 3, name: ["Musical Chairs", "Stoledans"], about: [
        "Three of you, six plateaus, and the sea plays the music. The empty chair on your left is also the one on somebody's right.",
        "I er tre, der er seks plateauer, og havet spiller musikken. Den tomme stol til venstre for dig står til højre for en anden."] },
    Level { key: "neighbours", seats: 4, name: ["Good Neighbours", "Godt naboskab"], about: [
        "Two against two. You share a gate, a front and the glory with your friend; the salt you will have to talk about.",
        "To mod to. Du deler port, front og ære med din makker; saltet må I snakke om."] },
    Level { key: "buffet", seats: 4, name: ["The Buffet", "Tag selv-bordet"], about: [
        "Everybody against everybody, and the best dishes stand on islands. Served at low tide. Whoever stays at the table gets wet feet.",
        "Alle mod alle, og de bedste retter står på øer. Der serveres ved lavvande. Den, der bliver siddende, får våde fødder."] },
    Level { key: "m1rig", seats: 1, name: ["Nothing Is Thrown Away", "Intet smides ud"], about: [
        "Rigfolk. The salt here is nearly gone, but machines lie rusting beyond the gate: crew can start them again. Then pack up and drive to better ground.",
        "Rigfolk. Saltet her er næsten brugt op, men bag porten ligger maskiner og ruster: mandskab kan starte dem igen. Pak så sammen, og kør til et bedre sted."] },
    Level { key: "m2brine", seats: 1, name: ["When the Sea Comes In", "Når havet kommer ind"], about: [
        "The Brine. Your brood hatches with the tide. Strike while the enemy wades, or swim round to where no gate is.",
        "Havfolket. Dit kuld klækkes med tidevandet. Slå til, mens fjenden vader, eller svøm udenom, hvor der ingen port er."] },
    Level { key: "m3vit", seats: 1, name: ["Red, Yellow, Blue", "Rød, gul, blå"], about: [
        "The Vitrine. Fuse your shards into something greater. A mirror already stands on the shelf in the north, where no path leads up.",
        "Vitrinerne. Smelt dine skår sammen til noget større. På hylden mod nord, hvor ingen sti fører op, står der allerede et spejl."] },
    Level { key: "arena", seats: 0, name: ["Arena", "Arena"], about: ["Three armies, one middle.", "Tre hære, én midte."] },
    Level { key: "showcase", seats: 0, name: ["Showcase", "Udstilling"], about: ["Everything there is, at peace.", "Alt, hvad der findes, i fred."] },
];
pub fn levels() -> Vec<Level> {
    LEVELS.to_vec()
}
/// Those of `showcase` and `arena` are called computers here, so that the view shows everything; [`start`] gives them no mind.
pub fn usual(level: &str, seed: u64) -> Setup {
    use People::{Brine, Rig, Vit};
    let person = |people| Seat { people, team: 0, computer: None };
    let against = |people, team, skill| Seat { people, team, computer: Some(skill) };
    let seats = match level {
        "m1rig" => vec![person(Rig), against(Vit, 1, Skill::Calm)],
        "m2brine" => vec![person(Brine), against(Rig, 1, Skill::Calm)],
        "m3vit" => vec![person(Vit), against(Brine, 1, Skill::Calm)],
        "fourtides" | "buffet" => vec![person(Rig), against(Brine, 1, Skill::Even), against(Vit, 2, Skill::Even), against(Rig, 3, Skill::Even)],
        "chairs" => vec![person(Rig), against(Brine, 1, Skill::Even), against(Vit, 2, Skill::Even)],
        "neighbours" => vec![person(Rig), against(Brine, 1, Skill::Even), against(Vit, 0, Skill::Even), against(Rig, 1, Skill::Even)],
        "arena" => vec![against(Rig, 0, Skill::Even), against(Brine, 1, Skill::Even), against(Vit, 2, Skill::Even)],
        "showcase" => vec![against(Rig, 0, Skill::Calm), against(Brine, 0, Skill::Calm), against(Vit, 0, Skill::Calm)],
        _ => vec![person(Rig), against(Brine, 1, Skill::Even)],
    };
    Setup { level: level.into(), seed, seats }
}
/// Map, players, first buildings, workers and goods. An unknown level is the first one. The first two players begin opposite each other.
/// Missions, `arena` and `showcase` keep their peoples and teams, whatever the setup says; missions take the skill of the computer from it.
pub fn start(setup: &Setup, rules: &Rules) -> World {
    let level = LEVELS.iter().find(|l| l.key == setup.level).unwrap_or(&LEVELS[0]);
    let mut seats = usual(level.key, setup.seed).seats;
    match level.seats {
        0 => seats.iter_mut().for_each(|s| s.computer = None),
        1 => {
            // Two computers may play it for a test; without an opponent there is no mission.
            for (s, wish) in seats.iter_mut().zip(&setup.seats) {
                s.computer = wish.computer.or(s.computer);
            }
        }
        most if setup.seats.is_empty() => seats.truncate(most.into()),
        most => seats = setup.seats.iter().copied().take(most.into()).collect(),
    }
    let mut w = match level.key {
        "arena" => arena::make(&seats, setup, rules),
        "showcase" => showcase::make(&seats, setup, rules),
        "m1rig" => missions::rig(&seats, setup, rules),
        "m2brine" => missions::brine(&seats, setup, rules),
        "m3vit" => missions::vit(&seats, setup, rules),
        key => {
            let (mut w, homes) = match key {
                "saltflats" => battle::saltflats(),
                "fourtides" => battle::fourtides(),
                "chairs" => crowd::chairs(),
                "neighbours" => crowd::neighbours(),
                "buffet" => crowd::buffet(),
                "visiting" => duel::visiting(),
                "elbow" => duel::elbow(),
                "hightable" => duel::hightable(),
                "dice" => dice::dice(setup.seed, seats.len()),
                _ => battle::twinbay(),
            };
            // Free starts are bases like any other: nobody looks for an opponent there.
            w.map.starts.truncate(seats.len());
            home::seat(&mut w, setup, &seats, rules);
            for (p, h) in w.player_ids().zip(&homes) {
                home::settle(&mut w, rules, p, h);
            }
            w
        }
    };
    w.level = level.key.into();
    home::count_room(&mut w, rules);
    w.sort_grid();
    w
}
/// Where the camera looks first: at the home of this player, in the arena at the middle.
pub fn focus(w: &World, me: PlayerId) -> Pos {
    let middle = Pos { x: i32::from(w.map.wide) * ONE / 2, y: i32::from(w.map.high) * ONE / 2 };
    match w.level.as_str() {
        "arena" => arena::MIDDLE.middle(),
        "showcase" => middle,
        _ => w.map.starts.get(usize::from(me.0)).map_or(middle, |t| Pos { x: i32::from(t.x) * ONE, y: i32::from(t.y) * ONE }),
    }
}
/// By tile: can one walk there from here? Buildings and salt are in the way. Next to `from` is near enough: it may be a building itself.
pub fn on_foot(map: &Map, from: Option<Tile>) -> Vec<bool> {
    let mut seen = vec![false; map.cells.len()];
    let Some(from) = from else { return seen };
    let near = map.tiles().filter(|t| map.walkable(*t) && t.x.abs_diff(from.x).max(t.y.abs_diff(from.y)) <= 3).min_by_key(|t| t.far(from));
    let mut open: Vec<Tile> = near.into_iter().collect();
    open.iter().for_each(|t| seen[map.nr(*t)] = true);
    while let Some(a) = open.pop() {
        for b in paint::sides(map, a) {
            if !seen[map.nr(b)] && map.joined(a, b) {
                seen[map.nr(b)] = true;
                open.push(b);
            }
        }
    }
    seen
}
