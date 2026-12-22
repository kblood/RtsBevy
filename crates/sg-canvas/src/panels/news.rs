//! What has happened: seals at the left edge; why something can't be done; and the words beside the mouse.

use crate::{Area, LINE, Sheet, Tip, skin, width, wrap};

#[derive(Clone, Debug, PartialEq)]
pub struct Report<A> {
    pub icon: String,
    pub text: String,
    pub urgent: bool,
    /// The bright half of a beat, for what is urgent and new.
    pub beat: bool,
    pub act: Option<A>,
    pub alt: Option<A>,
    pub tip: Tip,
}
#[derive(Clone, Debug, PartialEq)]
pub struct NewsList<A> {
    pub rows: Vec<Report<A>>,
}
const ROW: i32 = 24;
const WORDS: i32 = 150;

impl<A: Clone> NewsList<A> {
    pub fn draw(&self, s: &mut Sheet<A>) {
        let look = s.skin;
        let lines = |r: &Report<A>| wrap(&r.text, WORDS);
        let long = |r: &Report<A>| lines(r).iter().map(|l| width(l)).max().unwrap_or(0) + ROW + 8;
        s.begin(self.rows.iter().map(long).max().unwrap_or(1), self.rows.len().max(1) as i32 * (ROW + 2));
        for (i, r) in self.rows.iter().enumerate() {
            let a = Area::new(0, i as i32 * (ROW + 2), long(r), ROW);
            let lit = s.hit(a, r.act.clone(), r.alt.clone(), r.tip.clone());
            let c = &mut s.canvas;
            skin::well(c, a, look);
            let edge = match () {
                _ if r.urgent && r.beat => [255, 220, 200, 255],
                _ if r.urgent => skin::BAD,
                _ if lit => look.tones().title,
                _ => skin::mix(look.tones().trim, look.tones().well, 1, 2),
            };
            c.frame(Area::new(a.x + 1, a.y + 1, a.w - 2, a.h - 2), edge);
            skin::put(c, 2, a.y + 2, &r.icon);
            let lines = lines(r);
            let first = a.y + if lines.len() > 1 { 3 } else { 9 };
            let ink = if r.urgent { skin::mix(skin::BAD, [255; 4], 1, 2) } else { look.tones().text };
            for (k, l) in lines.iter().take(2).enumerate() {
                c.text(ROW + 1, first + k as i32 * LINE, l, 1, ink);
            }
        }
    }
}

/// A line over the lower boards: not enough salt, or what the next click does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Said {
    pub text: String,
    pub bad: bool,
}
impl Said {
    pub fn draw<A>(&self, s: &mut Sheet<A>) {
        s.begin(width(&self.text) + 14, 15);
        let (all, look) = (s.canvas.whole(), s.skin);
        skin::well(&mut s.canvas, all, look);
        let ink = if self.bad { skin::BAD } else { look.tones().title };
        s.canvas.edged(7, 4, &self.text, 1, ink);
    }
}

/// The words beside the mouse.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bubble(pub Tip);
impl Bubble {
    pub fn draw<A>(&self, s: &mut Sheet<A>) {
        let (t, look) = (&self.0, s.skin);
        let tones = look.tones();
        let room = 200;
        let parts = [(&t.title, tones.title), (&t.foot, tones.trim), (&t.body, tones.text), (&t.warn, skin::BAD)];
        let rows: Vec<(String, crate::Ink)> = parts
            .into_iter()
            .flat_map(|(text, ink)| wrap(text, room).into_iter().map(move |l| (l, ink)))
            .filter(|r| !r.0.is_empty())
            .collect();
        let wide = rows.iter().map(|r| width(&r.0)).max().unwrap_or(0);
        s.begin(wide + 14, rows.len() as i32 * LINE + 11);
        let all = s.canvas.whole();
        let c = &mut s.canvas;
        skin::well(c, all, look);
        c.frame(Area::new(1, 1, all.w - 2, all.h - 2), tones.trim);
        for (i, (line, ink)) in rows.iter().enumerate() {
            skin::carved(c, 7, 6 + i as i32 * LINE, line, 1, *ink);
        }
    }
}
