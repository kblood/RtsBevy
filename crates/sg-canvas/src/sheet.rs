//! A drawn panel with the areas on it that do something.

use crate::{Area, Canvas, Skin};

/// The words shown beside the mouse.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tip {
    pub title: String,
    pub body: String,
    /// Price, key: in brass.
    pub foot: String,
    /// Why it can't be done now: in red.
    pub warn: String,
}
impl Tip {
    pub fn new(title: impl Into<String>, body: impl Into<String>) -> Tip {
        Tip { title: title.into(), body: body.into(), ..Tip::default() }
    }
    pub fn is_empty(&self) -> bool {
        self.title.is_empty() && self.body.is_empty()
    }
}

/// `act` is for the left button, `alt` for the right one.
#[derive(Clone, Debug, PartialEq)]
pub struct Hit<A> {
    pub area: Area,
    pub act: Option<A>,
    pub alt: Option<A>,
    pub tip: Tip,
}

#[derive(Clone, Debug)]
pub struct Sheet<A> {
    pub canvas: Canvas,
    pub hits: Vec<Hit<A>>,
    /// The hit under the mouse, as numbered by the last drawing.
    pub lit: Option<usize>,
    /// Whose HUD it is.
    pub skin: Skin,
}
impl<A> Default for Sheet<A> {
    fn default() -> Self {
        Sheet { canvas: Canvas::default(), hits: Vec::new(), lit: None, skin: Skin::default() }
    }
}
impl<A> Sheet<A> {
    pub fn begin(&mut self, w: i32, h: i32) {
        let (w, h) = (w.max(1) as usize, h.max(1) as usize);
        if (self.canvas.width, self.canvas.height) == (w, h) {
            self.canvas.wipe(self.canvas.whole());
        } else {
            self.canvas = Canvas::new(w, h);
        }
        self.hits.clear();
    }
    /// True when the mouse is on it: draw it brighter.
    pub fn hit(&mut self, area: Area, act: Option<A>, alt: Option<A>, tip: Tip) -> bool {
        self.hits.push(Hit { area, act, alt, tip });
        self.lit == Some(self.hits.len() - 1)
    }
    /// What lies on top there.
    pub fn at(&self, x: i32, y: i32) -> Option<usize> {
        self.hits.iter().rposition(|h| h.area.holds(x, y))
    }
    /// Whether something is painted there: only that takes the mouse from the world.
    pub fn solid(&self, x: i32, y: i32) -> bool {
        self.canvas.whole().holds(x, y) && self.canvas.dots[(y as usize * self.canvas.width + x as usize) * 4 + 3] > 40
    }
}
