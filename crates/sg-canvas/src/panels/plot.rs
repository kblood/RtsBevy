//! Left below: the map, and on top of it a strip with the clock and who stands idle.

use super::{Choice, HIGH};
use crate::{Area, Picture, Sheet, Tip, skin};

#[derive(Clone, Debug, PartialEq)]
pub struct Plot<A> {
    /// At most [`Plot::SIDE`] dots each way.
    pub picture: Picture,
    pub act: Option<A>,
    pub alt: Option<A>,
    pub tip: Tip,
    pub clock: String,
    pub clock_tip: Tip,
    /// Beside the clock: idle workers.
    pub buttons: Vec<Choice<A>>,
}
const STRIP: i32 = 17;
impl<A: Clone> Plot<A> {
    pub const SIDE: i32 = 96;
    /// Where the map lies on the panel. The first hit is this area.
    pub const MAP: Area = Area::new(skin::EDGE, STRIP + skin::EDGE, Self::SIDE, Self::SIDE);

    pub fn draw(&self, s: &mut Sheet<A>) {
        let side = Self::SIDE;
        s.begin(side + 2 * skin::EDGE, HIGH + STRIP);
        let look = s.skin;
        skin::board(&mut s.canvas, Area::new(0, STRIP, side + 2 * skin::EDGE, HIGH), look);
        s.hit(Self::MAP, self.act.clone(), self.alt.clone(), self.tip.clone());
        let c = &mut s.canvas;
        c.rect(Self::MAP, [8, 9, 18, 255]);
        let (dx, dy) = ((side - self.picture.wide as i32) / 2, (side - self.picture.high as i32) / 2);
        c.picture(Self::MAP.x + dx, Self::MAP.y + dy, &self.picture);
        let clock = Area::new(0, 0, crate::width(&self.clock) + 12, STRIP - 2);
        skin::well(c, clock, look);
        c.text(6, 4, &self.clock, 1, look.tones().text);
        s.hit(clock, None, None, self.clock_tip.clone());
        let mut x = clock.w + 2;
        for b in &self.buttons {
            let wide = b.wide_room();
            b.wide(s, Area::new(x, 0, wide, STRIP - 1));
            x += wide + 2;
        }
    }
}
