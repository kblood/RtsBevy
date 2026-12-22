//! Right above: salt, glow and room, with what comes in a minute.

use crate::{Area, Ink, Sheet, Tip, skin, width};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gauge {
    pub icon: String,
    pub text: String,
    pub ink: Ink,
    /// Small below it: income.
    pub below: String,
    pub tip: Tip,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Goods {
    pub gauges: Vec<Gauge>,
}
impl Goods {
    pub fn draw<A>(&self, s: &mut Sheet<A>) {
        let room = |g: &Gauge| (width(&g.text)).max(width(&g.below)).max(30) + 30;
        let wide: i32 = self.gauges.iter().map(room).sum();
        s.begin(wide + 2 * skin::EDGE, 22 + 2 * skin::EDGE);
        let (all, look) = (s.canvas.whole(), s.skin);
        skin::board(&mut s.canvas, all, look);
        let mut x = skin::EDGE;
        for g in &self.gauges {
            let wide = room(g);
            let a = Area::new(x + 1, skin::EDGE, wide - 2, 22);
            let c = &mut s.canvas;
            skin::well(c, a, look);
            skin::put(c, a.x + 1, a.y + 1, &g.icon);
            skin::carved(c, a.x + 24, a.y + 3, &g.text, 1, g.ink);
            c.text(a.x + 24, a.y + 12, &g.below, 1, look.tones().quiet);
            s.hit(a, None, None, g.tip.clone());
            x += wide;
        }
    }
}
