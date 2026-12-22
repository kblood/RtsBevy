//! The pages before a game: who plays whom on which map, and the three missions.

use crate::{
    book::{Act, Book, Land, MISSIONS, Who},
    look::{self, State},
    lore,
    pages::{Paper, back, board, button, label_on, paragraph},
    words::word,
};
use sg_canvas::{Area, Tip, cut, width, wrap};
use sg_contract::{People, Skill};

pub fn people_name(p: Option<People>, da: usize) -> &'static str {
    p.map_or(word(da, "chance"), |p| sg_rules::words::people_name(p)[da])
}

/// A field that goes one further with the left button and one back with the right.
fn turner(s: &mut Paper, a: Area, act: fn(u8, i8) -> Act, nr: u8, label: &str, sign: &str, off: bool) {
    let lit = s.hit(a, Some(act(nr, 1)), Some(act(nr, -1)), Tip::default());
    let state = if lit {
        State::Lit
    } else if off {
        State::Off
    } else {
        State::Idle
    };
    look::plate(&mut s.canvas, a, state);
    label_on(&mut s.canvas, Area::new(a.x, a.y, a.w - 8, a.h), label, sign, 1, state);
    let ink = if lit { look::SAND_LIGHT } else { look::SAND_DARK };
    s.canvas.text(a.x + a.w - 9, a.y + (a.h - 7) / 2, ">", 1, ink);
}

pub fn new_game(s: &mut Paper, b: &Book) {
    let da = b.da();
    let a = board(s, 604, 346, word(da, "choose"));
    let (large, seats) = (a.w > 500, b.seats());
    let row = if large { 23 } else { 17 };
    let under = row * 4 + 14 + 28;
    let top = a.h - under - 4;

    // Maps, their picture, and what is said about them.
    let list = if large { 178 } else { 140 };
    let maps: Vec<_> = b.maps().collect();
    // Many maps in a small window: low rows, close together, but never over the table below.
    let high = (top / maps.len().max(1) as i32).clamp(10, 34);
    let gap = if high < 16 { 1 } else { 3 };
    for (i, land) in maps.iter().enumerate() {
        let plate = Area::new(a.x, a.y + i as i32 * high, list, high - gap);
        let lit = s.hit(plate, Some(Act::Level(i)), None, Tip::default());
        let state = if i == b.level {
            State::On
        } else if lit {
            State::Lit
        } else {
            State::Idle
        };
        let c = &mut s.canvas;
        // Too low for a plate with its edges: a plain line, and a bar under the chosen one.
        match state {
            _ if plate.h >= 13 => look::plate(c, plate, state),
            State::On => c.rect(plate, [148, 62, 52, 255]),
            State::Lit => c.rect(plate, [52, 70, 98, 255]),
            _ => {}
        }
        let ink = if state == State::Idle { look::CREAM } else { look::SAND_LIGHT };
        let mid = plate.y + plate.h / 2;
        if plate.h >= 27 {
            look::carved(c, plate.x + 8, mid - 10, &cut(land.name[da], list - 16), 1, ink);
            c.text(
                plate.x + 8,
                mid + 3,
                &format!("{} {}", land.seats, word(da, "players")),
                1,
                if i == b.level { look::CREAM } else { look::MIST },
            );
        } else {
            look::carved(c, plate.x + 8, mid - 3, &cut(land.name[da], list - 30), 1, ink);
            look::text_right(c, plate.x + plate.w - 7, mid - 3, &land.seats.to_string(), 1, ink);
        }
    }
    let side = top.min(a.w - list - 120);
    let picture = Area::new(a.x + list + 8, a.y, side, top);
    let owners: Vec<Option<usize>> = (0..seats).map(|i| b.player(i)).collect();
    b.sketch.draw(&mut s.canvas, picture, &starts_of(&owners, b));
    if let Some(land) = b.map() {
        let x = picture.x + picture.w + 10;
        let room = a.x + a.w - x;
        let c = &mut s.canvas;
        let scale = if large { 2 } else { 1 };
        for (i, line) in wrap(land.name[da], room / scale).iter().enumerate() {
            look::carved(c, x, a.y + 2 + i as i32 * 10 * scale, line, scale, look::GOLD);
        }
        let mut y = a.y + 2 + wrap(land.name[da], room / scale).len() as i32 * 10 * scale + 2;
        if b.sketch.wide > 0 {
            c.text(x, y, &format!("{} x {} {}", b.sketch.wide, b.sketch.high, word(da, "tiles")), 1, look::MIST);
            y += 14;
        }
        paragraph(c, x, y, land.about[da], room, look::CREAM);
    }

    // The table: one row for each place.
    let y0 = a.y + top + 6;
    let team = if large { 74 } else { 62 };
    let who = Area::new(a.x + 22, y0, if large { 150 } else { 132 }, row - 2);
    let people = Area::new(who.x + who.w + 4, y0, if large { 128 } else { 112 }, row - 2);
    let team = Area::new(people.x + people.w + 4, y0, team, row - 2);
    for (field, key) in [(who, "who"), (people, "people"), (team, "team")] {
        s.canvas.text(field.x + 3, y0, word(da, key), 1, look::MIST);
    }
    for i in 0..seats {
        let (chair, y) = (b.chairs[i], y0 + 11 + i as i32 * row);
        let at = |f: Area| Area { y, ..f };
        let sits = b.player(i);
        let ink = sits.map_or(look::QUIET, |p| look::PLAYERS[p % 4]);
        s.canvas.rect(Area::new(a.x, y, 18, row - 2), [9, 11, 19, 255]);
        s.canvas.rect(Area::new(a.x + 1, y + 1, 16, row - 4), look::shade(ink, -50));
        s.canvas.rect(Area::new(a.x + 1, y + 1, 16, 1), ink);
        if let Some(p) = sits {
            s.canvas.text(a.x + 7, y + (row - 9) / 2, &(p + 1).to_string(), 1, [255, 255, 255, 255]);
        }
        let (label, sign) = match chair.who {
            Who::Person => ("person", "crowd"),
            Who::Computer(skill) => skill_words(skill),
            Who::Nobody => ("nobody", ""),
        };
        let nr = i as u8;
        turner(s, at(who), Act::Who, nr, word(da, label), sign, sits.is_none());
        if sits.is_none() {
            continue;
        }
        let sign = chair.people.map_or("chance", look::people_sign);
        turner(s, at(people), Act::People, nr, people_name(chair.people, da), sign, false);
        turner(s, at(team), Act::Team, nr, &format!("{} {}", word(da, "team"), chair.team + 1), "", false);
        let (x, about) = (
            team.x + team.w + 8,
            match chair.people {
                Some(People::Rig) => "Rig.short",
                Some(People::Brine) => "Brine.short",
                Some(People::Vit) => "Vit.short",
                None => "chance.about",
            },
        );
        let room = a.x + a.w - x;
        let ink = chair.people.map_or(look::MIST, look::of_people);
        let lines = wrap(word(da, about), room);
        let n = if room < 130 { 0 } else { lines.len().min(if row > 20 { 2 } else { 1 }) as i32 };
        for (k, line) in lines.iter().take(n as usize).enumerate() {
            let line = if k as i32 + 1 == n && lines.len() as i32 > n { cut(&format!("{line} …"), room) } else { line.clone() };
            s.canvas.text(x, y + (row - 2 - 10 * n) / 2 + 2 + 10 * k as i32, &line, 1, ink);
        }
    }

    // The last row: back, the number of the game, begin.
    back(s, b, a);
    let y = a.y + a.h - 20;
    let start = Area::new(a.x + a.w - if large { 150 } else { 110 }, y - 3, if large { 150 } else { 110 }, 24);
    let field = Area::new(a.x + 100, y + 1, if large { 150 } else { 128 }, 17);
    let lit = s.hit(field, Some(Act::Seed), None, Tip::default());
    look::pool(&mut s.canvas, field);
    if lit {
        s.canvas.frame(field, look::SAND);
    }
    s.canvas.text(field.x + 5, field.y + 5, word(da, "seed"), 1, look::MIST);
    let number = format!("{}{}", b.seed, if lit { "_" } else { "" });
    look::text_right(&mut s.canvas, field.x + field.w - 6, field.y + 5, &number, 1, look::GOLD);
    let other = Area::new(field.x + field.w + 4, y + 1, if large { 74 } else { 20 }, 17);
    button(s, other, Some(Act::Another), if large { word(da, "another") } else { "" }, "chance", 1);
    let hindered = b.hindered();
    let (note, ink) = match hindered {
        Some(why) => (word(da, why), look::BAD),
        None if lit => (word(da, "seed.note"), look::MIST),
        None if b.chairs[0].who != Who::Person => (word(da, "looking-on"), look::GOLD),
        None => ("", look::MIST),
    };
    let x = other.x + other.w + 8;
    let lines = wrap(note, start.x - x - 6);
    for (i, line) in lines.iter().take(2).enumerate() {
        s.canvas.text(x, y + 7 - 5 * (lines.len().min(2) as i32 - 1) + 10 * i as i32, line, 1, ink);
    }
    button(s, start, hindered.is_none().then_some(Act::Begin), word(da, "begin"), "flag", 2);
}

/// Players take the starts in order; who does not sit leaves the last ones free.
fn starts_of(owners: &[Option<usize>], b: &Book) -> Vec<Option<usize>> {
    let sitting = owners.iter().flatten().count();
    (0..b.sketch.starts.len()).map(|i| (i < sitting).then_some(i)).collect()
}

pub fn missions(s: &mut Paper, b: &Book) {
    let da = b.da();
    let a = board(s, 604, 330, word(da, "missions"));
    let gap = 8;
    let wide = (a.w - 2 * gap) / 3;
    let high = a.h - 28;
    // Large names only when all three fit.
    let fits = |l: &Land| !MISSIONS.iter().any(|m| m.0 == l.key) || width(l.name[da]) * 2 <= wide - 12;
    let scale = if high > 240 && b.lands.iter().all(fits) { 2 } else { 1 };
    for (i, ((key, people), (shown_by, task))) in MISSIONS.iter().zip(&lore::MISSIONS).enumerate() {
        let Some(land) = b.lands.iter().find(|l| l.key == *key) else { continue };
        let name = land.name[da];
        let card = Area::new(a.x + i as i32 * (wide + gap), a.y, wide, high);
        let lit = s.hit(card, Some(Act::Mission(i)), None, Tip::default());
        let ink = look::of_people(*people);
        let c = &mut s.canvas;
        look::pool(c, card);
        c.frame(card, if lit { look::SAND_LIGHT } else { look::shade(ink, -90) });
        if lit {
            c.frame(Area::new(card.x + 1, card.y + 1, card.w - 2, card.h - 2), ink);
        }
        let side = if high > 240 { 108 } else { 56 };
        let face = Area::new(card.x + (card.w - side) / 2, card.y + 8, side, side);
        look::portrait(c, face, shown_by, *people, ink);
        look::sign(c, card.x + 6, card.y + 6, look::people_sign(*people));
        let mut y = face.y + face.h + 7;
        look::text_mid(
            c,
            card.x + card.w / 2,
            y,
            &format!("{} {} · {}", word(da, "mission"), i + 1, people_name(Some(*people), da)),
            1,
            ink,
        );
        y += 12;
        look::text_mid(c, card.x + card.w / 2, y, name, scale, look::GOLD);
        y += 10 * scale + 3;
        // Whose mission it is stands above already.
        let about = land.about[da].split_once(". ").map_or(land.about[da], |t| t.1);
        y = paragraph(c, card.x + 8, y, about, card.w - 16, look::CREAM);
        // The task stands last, when there is room for it.
        if y + 28 + wrap(task[da], card.w - 16).len() as i32 * 10 < card.y + card.h {
            paragraph(c, card.x + 8, y + 5, task[da], card.w - 16, look::SAND);
        }
        let start = Area::new(card.x + 6, card.y + card.h - 21, card.w - 12, 17);
        look::plate(c, start, if lit { State::Lit } else { State::Idle });
        label_on(c, start, word(da, "start"), "play", 1, if lit { State::Lit } else { State::Idle });
    }
    back(s, b, a);
    let field = Area::new(a.x + a.w - 160, a.y + a.h - 20, 160, 20);
    let (label, sign) = skill_words(b.skill);
    turner(s, field, |_, by| Act::Skill(by), 0, word(da, label), sign, false);
}
fn skill_words(s: Skill) -> (&'static str, &'static str) {
    match s {
        Skill::Calm => ("skill.0", "clock"),
        Skill::Even => ("skill.1", "cog"),
        Skill::Sharp => ("skill.2", "blow"),
    }
}
