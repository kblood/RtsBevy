//! What the page after the game shows. No engine in here.

use sg_contract::{DRAW, HZ, People, PlayerId, Words, World};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum End {
    Won,
    #[default]
    Lost,
    /// Nobody at the screen played.
    Watched,
    /// All went out in the same tick: nobody won. Last, so that the words of the page follow the order.
    Draw,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    /// Number of the player: its colour.
    pub nr: usize,
    pub me: bool,
    pub people: People,
    pub team: u8,
    /// Its team has won.
    pub won: bool,
    /// Made, built, killed, lost, razed, salt, glow.
    pub counts: [u32; 7],
    pub army: Vec<u32>,
    pub income: Vec<u32>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Report {
    pub end: End,
    /// Key of the sentence below the heading.
    pub note: &'static str,
    /// Key of the level, or of the chapter.
    pub level: String,
    /// How the chapter ends, when it was won.
    pub ending: Option<Words>,
    pub seconds: u32,
    pub rows: Vec<Row>,
}
/// The tally notes both curves this often.
pub const EVERY: u32 = 10;

impl Report {
    pub fn of(w: &World, me: PlayerId, watched: bool) -> Report {
        let rows: Vec<Row> = w
            .players
            .iter()
            .enumerate()
            .map(|(nr, p)| {
                let t = &p.tally;
                Row {
                    nr,
                    me: !watched && nr == usize::from(me.0),
                    people: p.people,
                    team: p.team,
                    won: w.over == Some(p.team),
                    counts: [t.made, t.built, t.killed, t.lost, t.razed, t.salt, t.glow],
                    army: t.army.clone(),
                    income: t.income.clone(),
                }
            })
            .collect();
        let mine = rows.iter().find(|r| r.me);
        let end = match mine {
            None => End::Watched,
            Some(r) if r.won => End::Won,
            Some(_) if w.over == Some(DRAW) => End::Draw,
            _ => End::Lost,
        };
        let seconds = w.tick / HZ;
        let note = match (end, mine) {
            (End::Won, Some(r)) => match () {
                _ if r.counts[3] == 0 => "won.whole",
                _ if seconds < 8 * 60 => "won.quick",
                _ if r.counts[3] > r.counts[2] => "won.dear",
                _ if seconds > 40 * 60 => "won.long",
                _ => match r.people {
                    People::Rig => "won.rig",
                    People::Brine => "won.brine",
                    People::Vit => "won.vit",
                },
            },
            (End::Lost, Some(r)) => match () {
                _ if seconds < 6 * 60 => "lost.quick",
                _ if r.counts[2] > r.counts[3] => "lost.brave",
                _ if r.counts[0] < 25 => "lost.few",
                _ => "lost.note",
            },
            (End::Draw, _) => "draw.note",
            _ => "watched.note",
        };
        Report { end, note, level: w.level.clone(), ending: None, seconds, rows }
    }
}
