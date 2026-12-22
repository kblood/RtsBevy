//! Who works where, counted once a tick.

use crate::{AT_CRYSTAL, SLACK};
use sg_contract::*;

/// A building goods can go to.
pub struct Home {
    pub id: UnitId,
    pub player: PlayerId,
    pub at: Pos,
    /// Half its side.
    pub half: i32,
    /// Boxes only go to main buildings, beams to Mirrors as well.
    pub main: bool,
}
pub struct Board {
    pub reef: Option<KindId>,
    pub homes: Vec<Home>,
    /// Workers and Reefs by field.
    crowd: Vec<(FieldId, i32)>,
    /// Who stands at work at which field or pump.
    pub at_work: Vec<(UnitId, FieldId)>,
    pub in_pump: Vec<UnitId>,
    /// Where Gleaners stand or want to stand.
    pub spots: Vec<(UnitId, Pos)>,
}

/// Can goods be brought here?
pub fn receives(rules: &Rules, u: &Unit) -> bool {
    let k = rules.kind(u.kind);
    (k.main || k.relay) && u.finished() && u.here() && !u.rig.packed && u.rig.folding.is_none() && !u.rig.closing
}
/// The field a worker or a Reef lives on.
pub fn field_of(reef: Option<KindId>, u: &Unit) -> Option<FieldId> {
    match u.order() {
        Some(Order::Harvest(f)) => Some(*f),
        _ if Some(u.kind) == reef => u.harvest.field,
        _ => None,
    }
}
pub fn reef_kind(rules: &Rules) -> Option<KindId> {
    rules.ids().find(|k| rules.kind(*k).key == "reef")
}

impl Board {
    pub fn new(w: &World, rules: &Rules) -> Board {
        let reef = reef_kind(rules);
        let mut b = Board { reef, homes: Vec::new(), crowd: Vec::new(), at_work: Vec::new(), in_pump: Vec::new(), spots: Vec::new() };
        for (id, u) in w.units.iter().filter(|(_, u)| u.gone.is_none()) {
            if receives(rules, u) {
                let k = rules.kind(u.kind);
                b.homes.push(Home { id, player: u.player, at: u.at, half: k.radius, main: k.main });
            }
            let Some(f) = field_of(reef, u) else { continue };
            b.add(f, 1);
            if u.harvest.working {
                b.at_work.push((id, f));
            }
            if let Some(p) = u.inside
                && u.harvest.home == Some(p)
            {
                b.in_pump.push(p);
            }
            if let Some(at) = u.harvest.spot {
                b.spots.push((id, at));
            }
        }
        b
    }
    pub fn add(&mut self, f: FieldId, n: i32) {
        match self.crowd.iter_mut().find(|c| c.0 == f) {
            Some(c) => c.1 += n,
            None => self.crowd.push((f, n)),
        }
    }
    /// Those at this field without `u` itself.
    pub fn others(&self, u: &Unit, f: FieldId) -> i32 {
        let all = self.crowd.iter().find(|c| c.0 == f).map_or(0, |c| c.1);
        all - i32::from(field_of(self.reef, u) == Some(f))
    }
    /// Others who are lifting or burning there at this moment.
    pub fn busy(&self, me: UnitId, f: FieldId) -> usize {
        self.at_work.iter().filter(|a| a.1 == f && a.0 != me).count()
    }
    pub fn starts(&mut self, me: UnitId, f: FieldId) {
        if !self.at_work.contains(&(me, f)) {
            self.at_work.push((me, f));
        }
    }
    pub fn stops(&mut self, me: UnitId) {
        self.at_work.retain(|a| a.0 != me);
    }
    /// The nearest main building.
    pub fn main(&self, player: PlayerId, at: Pos) -> Option<&Home> {
        self.homes.iter().filter(|h| h.main && h.player == player).min_by_key(|h| h.at.dist2(at))
    }
    /// The best crystal within `far` of `around` that has fewer than `most` others: those with room first, then the nearest.
    pub fn next(&self, w: &World, id: UnitId, around: Option<Pos>, far: i32, most: i32) -> Option<FieldId> {
        let u = w.units.get(id)?;
        let around = around.or(u.harvest.near).unwrap_or(u.at);
        let avoid = u.harvest.avoid.filter(|a| a.1 > w.tick).map(|a| a.0);
        let far2 = i64::from(far) * i64::from(far);
        w.fields
            .iter()
            .filter(|(f, x)| x.good == Good::Salt && x.left > 0 && Some(*f) != avoid)
            .map(|(f, x)| (self.others(u, f), x.middle(), f))
            .filter(|(n, at, _)| *n < most && at.dist2(around) <= far2)
            .min_by_key(|(n, at, f)| ((*n + 1 - AT_CRYSTAL).max(0), at.dist2(around) + at.dist2(u.at) / 4, *f))
            .map(|(_, _, f)| f)
    }
    /// Keeps `f` unless two others are there already and another crystal near it has room. `None`: `most` others are there and nobody has room.
    pub fn settle(&self, w: &World, id: UnitId, f: FieldId, most: i32) -> Option<FieldId> {
        let u = w.units.get(id)?;
        let here = self.others(u, f);
        if here < AT_CRYSTAL {
            return Some(f);
        }
        let near = w.fields.get(f).map(Field::middle);
        self.next(w, id, near, crate::NEXT, AT_CRYSTAL)
            .or_else(|| (here < most).then_some(f))
            .or_else(|| self.next(w, id, near, crate::NEXT, most))
    }
}

/// How near a worker goes to a crystal: past its corners.
pub fn beside(u: &Unit) -> i32 {
    ONE * 3 / 4 + u.radius
}
pub fn is_beside(u: &Unit, at: Pos) -> bool {
    u.at.dist(at) <= beside(u) + SLACK
}
