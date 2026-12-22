//! Lessons and chapters: what is asked for, at the right edge; and whoever speaks, below the clock of the tide.

use crate::{Area, LINE, Sheet, Tip, icon, skin, width, wrap};

/// One thing to do.
#[derive(Clone, Debug, PartialEq)]
pub struct Aim<A> {
    pub text: String,
    /// `2/4` or `0:45`; empty when there is nothing to count.
    pub count: String,
    pub done: bool,
    /// Not needed for winning: drawn quieter.
    pub extra: bool,
    pub act: Option<A>,
    pub tip: Tip,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Aims<A> {
    pub title: String,
    pub rows: Vec<Aim<A>>,
}
const WORDS: i32 = 142;
/// For the count at the right.
const COUNT: i32 = 30;

impl<A: Clone> Aims<A> {
    pub fn draw(&self, s: &mut Sheet<A>) {
        let look = s.skin;
        let tones = look.tones();
        let lines: Vec<Vec<String>> = self.rows.iter().map(|r| wrap(&r.text, WORDS)).collect();
        let high = |l: &Vec<String>| l.len().max(1) as i32 * LINE + 4;
        s.begin(14 + WORDS + COUNT + 6, 19 + lines.iter().map(high).sum::<i32>());
        let all = s.canvas.whole();
        skin::well(&mut s.canvas, all, look);
        s.canvas.frame(Area::new(1, 1, all.w - 2, all.h - 2), skin::mix(tones.trim, tones.well, 1, 2));
        skin::carved(&mut s.canvas, 6, 5, &self.title, 1, tones.title);
        let mut y = 17;
        for (r, lines) in self.rows.iter().zip(&lines) {
            let a = Area::new(2, y, all.w - 4, high(lines));
            let lit = s.hit(a, r.act.clone(), None, r.tip.clone()) && r.act.is_some();
            let c = &mut s.canvas;
            if lit {
                c.rect(a, [255, 255, 255, 26]);
            }
            let ink = if r.done || r.extra { tones.quiet } else { tones.text };
            if r.done {
                skin::put_small(c, 4, y, "ui.done");
            } else {
                c.frame(Area::new(6, y + 1, 7, 7), ink);
            }
            for (k, l) in lines.iter().enumerate() {
                c.text(17, y + 1 + k as i32 * LINE, l, 1, ink);
            }
            skin::text_right(c, all.w - 6, y + 1, &r.count, 1, if r.done { skin::GOOD } else { tones.title });
            y += high(lines);
        }
    }
}

/// Somebody says something; a click lets him stop.
#[derive(Clone, Debug, PartialEq)]
pub struct Speech<A> {
    pub icon: String,
    pub name: String,
    pub text: String,
    pub act: Option<A>,
    pub tip: Tip,
}
impl<A: Clone> Speech<A> {
    pub fn draw(&self, s: &mut Sheet<A>) {
        let look = s.skin;
        let tones = look.tones();
        let lines = wrap(&self.text, 206);
        let wide = lines.iter().map(|l| width(l)).max().unwrap_or(0).max(width(&self.name));
        s.begin(54 + wide, (lines.len() as i32 * LINE + 21).max(48));
        let all = s.canvas.whole();
        let lit = s.hit(all, self.act.clone(), self.act.clone(), self.tip.clone());
        let c = &mut s.canvas;
        skin::well(c, all, look);
        c.frame(Area::new(1, 1, all.w - 2, all.h - 2), if lit { tones.title } else { tones.trim });
        c.picture(4, 4, &skin::twice(&icon(&self.icon)));
        skin::carved(c, 48, 5, &self.name, 1, tones.title);
        for (k, l) in lines.iter().enumerate() {
            c.text(48, 17 + k as i32 * LINE, l, 1, tones.text);
        }
    }
}
