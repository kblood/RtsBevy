//! The page after the game: who won, what everybody did, and how armies and income rose and fell.

use crate::{
    book::{Act, Book, Page, clock},
    look, lore,
    pages::{Paper, button, level_name, paragraph},
    report::{EVERY, End, Row},
    table::people_name,
    words::word,
};
use sg_canvas::{Area, Canvas, Ink, cut, width, wrap};

pub fn draw(s: &mut Paper, b: &Book) {
    let da = b.da();
    let whole = s.canvas.whole();
    let r = &b.report;
    let rows = r.rows.len().clamp(1, 4) as i32;
    let w = 604.min(whole.w - 12);
    // A chapter ends with more words than a battle.
    let story = r.ending.map(|e| wrap(e[da], w - 24 - 52));
    let more = story.as_ref().map_or(0, |s| (s.len() as i32 * 10 - 12).max(0));
    let h = (250 + 18 * rows + more).min(whole.h - 8);
    let a = Area::new((whole.w - w) / 2, (whole.h - h) / 2, w, h);
    let c = &mut s.canvas;
    c.rect(Area::new(a.x + 3, a.y + a.h, a.w - 2, 4), [0, 0, 0, 90]);
    look::board(c, a);
    let a = Area::new(a.x + 12, a.y + 11, a.w - 24, a.h - 22);

    // The heading, with the sign of whoever played.
    let head = word(da, ["won", "lost", "watched", "draw"][r.end as usize]);
    let ink = match r.end {
        End::Won => look::GOLD,
        End::Lost => look::BAD,
        End::Watched | End::Draw => look::CREAM,
    };
    let me = r.rows.iter().find(|r| r.me).or(r.rows.iter().find(|r| r.won));
    let mut x = a.x;
    if let Some(row) = me {
        let shown = lore::rule(row.people).shown_by[usize::from(r.end == End::Lost)];
        look::portrait(c, Area::new(x, a.y, 42, 42), shown, row.people, look::PLAYERS[row.nr % 4]);
        x += 52;
    }
    let place = format!("{} · {}", level_name(b, &r.level), clock(r.seconds));
    look::text_right(c, a.x + a.w, a.y, &place, 1, look::MIST);
    let room = a.x + a.w - x;
    let scale = if width(head) * 3 <= room - width(&place) - 10 { 3 } else { 2 };
    look::carved(c, x, a.y + 2, head, scale, ink);
    let y = a.y + 8 + 8 * scale;
    match story {
        Some(lines) => lines.iter().enumerate().for_each(|(i, line)| c.text(x, y + 10 * i as i32, line, 1, look::CREAM)),
        None => {
            paragraph(c, x, y, word(da, r.note), room, look::CREAM);
        }
    }

    // Who did what.
    let top = a.y + 50 + more;
    let step = if a.h > 260 { 18 } else { 14 };
    let names = (a.w * 34 / 100).min(190);
    let column = (a.w - names) / 7;
    let heads = ["tally.made", "tally.built", "tally.killed", "tally.lost", "tally.razed", "salt", "glow"];
    for (i, key) in heads.iter().enumerate() {
        look::text_right(c, a.x + names + (i as i32 + 1) * column - 4, top, &cut(word(da, key), column - 4), 1, look::MIST);
    }
    let best: Vec<u32> = (0..7).map(|i| r.rows.iter().map(|r| r.counts[i]).max().unwrap_or(0)).collect();
    for (n, row) in r.rows.iter().take(4).enumerate() {
        let line = Area::new(a.x, top + 11 + n as i32 * step, a.w, step - 2);
        look::pool(c, line);
        let ink = look::PLAYERS[row.nr % 4];
        let mid = line.y + (line.h - 7) / 2;
        c.rect(Area::new(line.x + 1, line.y + 1, 4, line.h - 2), ink);
        look::sign_small(c, line.x + 9, line.y + (line.h - 10) / 2, look::people_sign(row.people));
        let name = if row.me { word(da, "person").to_owned() } else { format!("{} {}", word(da, "who"), row.nr + 1) };
        let mut name = format!("{name} · {}", people_name(Some(row.people), da));
        if r.rows.len() > 2 {
            name += &format!(" · {} {}", word(da, "team"), row.team + 1);
        }
        c.text(line.x + 23, mid, &cut(&name, names - 26), 1, if row.won { look::GOLD } else { look::CREAM });
        for (i, value) in row.counts.iter().enumerate() {
            // The largest of each column stands out; for losses that is no honour.
            let ink = if *value > 0 && *value == best[i] && i != 3 { look::SAND_LIGHT } else { look::MIST };
            look::text_right(c, a.x + names + (i as i32 + 1) * column - 4, mid, &value.to_string(), 1, ink);
        }
    }

    // Two pictures of the same hours, one above the other's time.
    let y = top + 14 + rows * step;
    let foot = 28;
    let plots = Area::new(a.x, y, a.w, a.y + a.h - foot - y);
    let half = (plots.w - 10) / 2;
    plot(c, Area::new(plots.x, plots.y, half, plots.h), word(da, "army"), word(da, "no-curve"), &r.rows, |r| &r.army);
    plot(c, Area::new(plots.x + half + 10, plots.y, half, plots.h), word(da, "income"), word(da, "no-curve"), &r.rows, |r| &r.income);

    // After a chapter the next one, after a battle another battle.
    let on =
        if sg_story::chapter(&r.level).is_some() { (Act::Go(Page::Story), "story", "stars") } else { (Act::Go(Page::New), "new", "flag") };
    let list = [(Act::Again, "again", "again"), on, (Act::Go(Page::Aside), "look", "eye"), (Act::Leave, "leave", "door")];
    // Each as wide as its words, and all together as wide as the board.
    let spare = (a.w - 18 - list.iter().map(|b| width(word(da, b.1))).sum::<i32>()) / 4;
    let mut x = a.x;
    for (act, label, sign) in list {
        let wide = width(word(da, label)) + spare;
        button(s, Area::new(x, a.y + a.h - 23, wide, 23), Some(act), word(da, label), sign, 1);
        x += wide + 6;
    }
}

/// A round number a little above `most`, that divides well by two.
fn ceiling(most: u32) -> u32 {
    let mut unit = 1u32;
    loop {
        for n in [2, 4, 6, 10, 16] {
            if n * unit >= most.max(4) {
                return n * unit;
            }
        }
        unit = unit.saturating_mul(10);
        if unit > 100_000_000 {
            return most;
        }
    }
}

/// One line for each player in its colour, all on one scale from nothing.
fn plot(c: &mut Canvas, a: Area, heading: &str, short: &str, rows: &[Row], of: impl Fn(&Row) -> &Vec<u32>) {
    look::pool(c, a);
    c.text(a.x + 6, a.y + 5, heading, 1, look::CREAM);
    let long = rows.iter().map(|r| of(r).len()).max().unwrap_or(0);
    if long < 2 {
        look::text_mid(c, a.x + a.w / 2, a.y + a.h / 2, short, 1, look::MIST);
        return;
    }
    let most = ceiling(rows.iter().flat_map(|r| of(r).iter().copied()).max().unwrap_or(0));
    let label = width(&most.to_string()) + 8;
    let field = Area::new(a.x + label, a.y + 18, a.w - label - 12, a.h - 32);
    let faint: Ink = [120, 132, 160, 60];
    for (part, value) in [(0, most), (1, most / 2), (2, 0)] {
        let y = field.y + field.h * part / 2;
        c.rect(Area::new(field.x, y, field.w, 1), faint);
        look::text_right(c, field.x - 3, y - 3, &value.to_string(), 1, look::QUIET);
    }
    // Whole minutes along the foot, as many as have room.
    let total = (long as u32 - 1) * EVERY;
    let pace = [1, 2, 5, 10, 20, 30, 60].into_iter().find(|m| total / 60 / m <= 5).unwrap_or(120);
    for minute in (0..=total / 60).step_by(pace as usize) {
        let x = field.x + (field.w * (minute * 60) as i32) / total.max(1) as i32;
        c.rect(Area::new(x, field.y + field.h, 1, 3), [120, 132, 160, 120]);
        look::text_mid(c, x, field.y + field.h + 5, &format!("{minute}:00"), 1, look::QUIET);
    }
    let place = |i: usize, v: u32| {
        (
            field.x as f32 + field.w as f32 * i as f32 / (long - 1) as f32,
            field.y as f32 + field.h as f32 * (1.0 - v as f32 / most.max(1) as f32),
        )
    };
    // First a dark edge for all, so that crossing lines stay apart.
    for (thick, dark) in [(4, true), (2, false)] {
        for r in rows {
            let ink = if dark { [9, 11, 19, 255] } else { look::PLAYERS[r.nr % 4] };
            for (i, two) in of(r).windows(2).enumerate() {
                c.line(place(i, two[0]), place(i + 1, two[1]), thick, ink, |x, y| a.holds(x, y));
            }
        }
    }
    // The number of the player at the end of each line.
    for r in rows {
        if let Some(v) = of(r).last() {
            let (x, y) = place(of(r).len() - 1, *v);
            let y = (y as i32 - 3).clamp(field.y - 2, field.y + field.h - 7);
            c.edged(x as i32 + 4, y, &(r.nr + 1).to_string(), 1, look::PLAYERS[r.nr % 4]);
        }
    }
}
