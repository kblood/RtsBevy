//! The page with the lessons and the story: a row for each at the left, what the chosen one is about at the right.

use crate::{
    book::{Act, Book, Page},
    look::{self, State},
    lore,
    pages::{Paper, back, board, button, label_on},
    table::people_name,
    words::word,
};
use sg_canvas::{Area, Tip, cut, width, wrap};

pub fn draw(s: &mut Paper, b: &Book) {
    let da = b.da();
    let a = board(s, 604, 330, word(da, "story"));
    let all = sg_story::chapters();
    let wide = (a.w * 42 / 100).min(246);
    let step = ((a.h - 26) / all.len().max(1) as i32).min(28);
    for (i, c) in all.iter().enumerate() {
        let row = Area::new(a.x, a.y + i as i32 * step, wide, step - 2);
        let lit = s.hit(row, Some(Act::Chapter(i)), None, Tip::default());
        let state = match () {
            _ if i == b.chapter => State::On,
            _ if lit => State::Lit,
            _ => State::Idle,
        };
        look::plate(&mut s.canvas, row, state);
        label_on(&mut s.canvas, Area { w: row.w - 14, ..row }, c.name[da], look::people_sign(c.people), 1, state);
        if b.told.iter().any(|t| t == c.key) {
            look::sign_small(&mut s.canvas, row.x + row.w - 15, row.y + (row.h - 10) / 2, "stars");
        }
    }

    if let Some(c) = all.get(b.chapter) {
        let card = Area::new(a.x + wide + 8, a.y, a.w - wide - 8, a.h - 26);
        let ink = look::of_people(c.people);
        let p = &mut s.canvas;
        look::pool(p, card);
        p.frame(card, look::shade(ink, -90));
        let side = if card.h > 220 { 74 } else { 44 };
        // Whoever speaks first stands on the card.
        let shown = c.cues.iter().find_map(|q| q.who.portrait()).unwrap_or(lore::rule(c.people).shown_by[0]);
        look::portrait(p, Area::new(card.x + 8, card.y + 8, side, side), shown, c.people, ink);
        let (x, room) = (card.x + side + 16, card.w - side - 24);
        let mut y = card.y + 9;
        for line in wrap(c.name[da], room) {
            p.text(x, y, &line, 1, look::GOLD);
            y += 10;
        }
        let long = format!("{} · {} {}", people_name(Some(c.people), da), c.minutes, word(da, "minutes"));
        p.text(x, y + 4, &cut(&long, room), 1, look::MIST);
        // First what it is about; the opening only as far as there is room.
        let mut y = card.y + side + 16;
        let (left, room) = (card.x + 8, card.w - 16);
        for (text, ink) in [(c.about[da], look::CREAM), (c.opening[da], look::SAND)] {
            for line in wrap(text, room) {
                if y + 9 > card.y + card.h {
                    break;
                }
                p.text(left, y, &line, 1, ink);
                y += 10;
            }
            y += 7;
        }
        // Then what there is to do, one line each. What is only extra may surprise.
        for goal in c.goals.iter().filter(|g| !g.extra) {
            let lines = wrap(goal.text[da], room - 14);
            if y + 10 * lines.len() as i32 > card.y + card.h - 3 {
                break;
            }
            look::sign_small(p, left, y - 2, "flag");
            for line in lines {
                p.text(left + 14, y, &line, 1, look::MIST);
                y += 10;
            }
            y += 3;
        }
    }

    back(s, b, a);
    let foot = a.y + a.h - 20;
    let label = word(da, "missions");
    button(s, Area::new(a.x + 98, foot, width(label) + 30, 20), Some(Act::Go(Page::Missions)), label, "shield", 1);
    let begin = Area::new(a.x + a.w - 150, foot - 2, 150, 24);
    button(s, begin, b.has_chapter().then_some(Act::Tell), word(da, "begin"), "flag", 2);
}
