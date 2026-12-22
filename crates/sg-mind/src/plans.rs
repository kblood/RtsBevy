//! What each people sets out to do, as data. Room, pumps before anything that costs glow, and whatever a goal needs first, come by themselves
//! (see `build`), so a plan names only what gives it its face.

use sg_contract::People;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    /// So many workers (Brine: with their reefs).
    Workers(i32),
    /// So many of these, units or buildings. Units are only asked for once, buildings are put up again.
    Have(&'static str, i32),
    /// So many main buildings.
    Bases(i32),
    /// So many upgrades learnt.
    Study(i32),
}
use Goal::{Bases, Have, Study, Workers};

pub struct Plan {
    pub name: &'static str,
    pub goals: &'static [Goal],
    /// What the army should be made of, by weight, while the goals up to `turn` are open, and later. Fused ones stand for their parts.
    pub early: Mix,
    pub late: Mix,
    pub turn: u32,
}
pub type Mix = &'static [(&'static str, i32)];

/// Never more than so many: those that help rather than fight.
pub const FEW: &[(&str, i32)] = &[
    ("bosun", 2),
    ("hoist", 3),
    ("boxcar", 2),
    ("torcher", 6),
    ("inkweaver", 3),
    ("lantern", 3),
    ("puffer", 4),
    ("facet", 2),
    ("kaleido", 2),
    ("viridian", 4),
    ("bastion", 4),
];
/// Good for a raid on workers.
pub const RAIDERS: &[&str] = &["skipjack", "gull", "nipper", "courser", "manta", "flint", "flare", "amaranth"];

pub fn tower(p: People) -> &'static str {
    match p {
        People::Rig => "nailpost",
        People::Brine => "stinger",
        People::Vit => "oculus",
    }
}
pub fn of(p: People) -> &'static [Plan] {
    match p {
        People::Rig => RIG,
        People::Brine => BRINE,
        People::Vit => VIT,
    }
}

const RIG: &[Plan] = &[
    Plan {
        name: "scrap gang",
        goals: &[
            Workers(8),
            Have("crewhall", 1),
            Workers(11),
            Have("rivet", 3),
            Have("gluepump", 1),
            Workers(14),
            Have("garage", 1),
            Have("skipjack", 2),
            Have("nailpost", 1),
            Workers(18),
            Have("torcher", 2),
            Bases(2),
            Have("crewhall", 2),
            Have("foundry", 1),
            Study(1),
            Have("gluepump", 2),
            Have("signal", 1),
            Have("bosun", 1),
            Have("slip", 1),
            Study(3),
            Have("nailpost", 3),
            Have("garage", 2),
            Bases(3),
            Study(6),
            Have("airmast", 1),
        ],
        early: &[("rivet", 6), ("skipjack", 2), ("torcher", 2), ("dozer", 1), ("lookout", 1)],
        late: &[("rivet", 5), ("torcher", 2), ("dozer", 3), ("lookout", 2), ("hoist", 1), ("boxcar", 1), ("piledriver", 2), ("kettle", 1), ("bosun", 1), ("landship", 1)],
        turn: 16,
    },
    Plan {
        name: "iron works",
        goals: &[
            Workers(9),
            Have("crewhall", 1),
            Workers(12),
            Have("gluepump", 1),
            Have("rivet", 2),
            Have("garage", 1),
            Workers(15),
            Have("nailpost", 2),
            Have("dozer", 2),
            Bases(2),
            Have("gluepump", 2),
            Have("slip", 1),
            Have("piledriver", 2),
            Workers(24),
            Have("foundry", 1),
            Study(1),
            Have("airmast", 1),
            Have("garage", 2),
            Have("slip", 2),
            Study(3),
            Have("signal", 1),
            Bases(3),
            Have("gluepump", 4),
            Study(6),
        ],
        early: &[("rivet", 3), ("dozer", 3), ("skipjack", 1), ("lookout", 1), ("torcher", 1)],
        late: &[("rivet", 2), ("torcher", 1), ("dozer", 3), ("piledriver", 3), ("kettle", 2), ("gull", 2), ("dredger", 2), ("hoist", 1), ("landship", 2), ("bosun", 1)],
        turn: 14,
    },
];

const BRINE: &[Plan] = &[
    Plan {
        name: "spring flood",
        goals: &[
            Workers(8),
            Have("broodpool", 1),
            Workers(11),
            Have("nipper", 6),
            Have("tidespire", 1),
            Have("ventbloom", 1),
            Workers(14),
            Have("snapper", 3),
            Have("grotto", 1),
            Have("stinger", 1),
            Bases(2),
            Have("broodpool", 2),
            Have("moonaltar", 1),
            Study(1),
            Have("ventbloom", 2),
            Have("tidespire", 3),
            Have("grotto", 2),
            Study(3),
            Have("stinger", 3),
            Bases(3),
            Have("driftnest", 1),
            Have("tidespire", 5),
            Study(6),
        ],
        early: &[("nipper", 4), ("snapper", 5), ("urchin", 2), ("volt", 1)],
        late: &[("nipper", 3), ("snapper", 3), ("urchin", 2), ("volt", 3), ("courser", 3), ("bulwark", 2), ("angler", 1), ("lantern", 1), ("manta", 1)],
        turn: 11,
    },
    Plan {
        name: "the deep",
        goals: &[
            Workers(8),
            Have("broodpool", 1),
            Workers(11),
            Have("snapper", 3),
            Have("ventbloom", 1),
            Workers(14),
            Have("stinger", 2),
            Have("tidespire", 1),
            Have("grotto", 1),
            Have("bulwark", 1),
            Bases(2),
            Have("driftnest", 1),
            Have("ventbloom", 2),
            Have("moonaltar", 1),
            Have("tidespire", 3),
            Study(1),
            Have("abyss", 1),
            Have("ventbloom", 4),
            Study(3),
            Have("driftnest", 2),
            Bases(3),
            Have("tidespire", 5),
            Have("abyss", 2),
            Study(6),
        ],
        early: &[("snapper", 4), ("bulwark", 1), ("volt", 2), ("nipper", 2)],
        late: &[("snapper", 2), ("bulwark", 2), ("volt", 2), ("angler", 1), ("nautilus", 3), ("manta", 3), ("puffer", 1), ("inkweaver", 1), ("lantern", 1), ("leviathan", 2)],
        turn: 13,
    },
];

const VIT: &[Plan] = &[
    Plan {
        name: "fire and blades",
        goals: &[
            Workers(8),
            Have("kiln", 1),
            Workers(11),
            Have("flint", 2),
            Have("glint", 2),
            Have("still", 1),
            Workers(15),
            Have("crucible", 1),
            Have("kiln", 2),
            Bases(2),
            Have("oculus", 1),
            Have("mirror", 1),
            Study(1),
            Have("still", 2),
            Workers(26),
            Have("kiln", 3),
            Have("atelier", 1),
            Have("mirror", 3),
            Study(3),
            Bases(3),
            Have("basilica", 1),
            Have("kiln", 4),
            Study(6),
        ],
        early: &[("pyre", 3), ("flare", 2), ("sunlance", 1), ("glint", 2)],
        late: &[("pyre", 3), ("flare", 3), ("amaranth", 2), ("sunlance", 2), ("viridian", 1), ("bastion", 1), ("aurora", 1), ("facet", 1), ("rosewindow", 1)],
        turn: 12,
    },
    Plan {
        name: "cathedral",
        goals: &[
            Workers(9),
            Have("kiln", 1),
            Workers(12),
            Have("glint", 2),
            Have("gloss", 2),
            Have("still", 1),
            Have("oculus", 1),
            Workers(16),
            Have("crucible", 1),
            Bases(2),
            Have("kiln", 2),
            Have("still", 2),
            Have("mirror", 2),
            Study(1),
            Workers(28),
            Have("oculus", 3),
            Have("atelier", 1),
            Have("basilica", 1),
            Have("kiln", 3),
            Have("still", 4),
            Study(3),
            Bases(3),
            Have("mirror", 4),
            Study(6),
        ],
        early: &[("sunlance", 2), ("bastion", 1), ("viridian", 1), ("glint", 1), ("gloss", 1)],
        late: &[("sunlance", 3), ("bastion", 2), ("viridian", 2), ("aurora", 3), ("pyre", 1), ("rosewindow", 2), ("facet", 1), ("kaleido", 1)],
        turn: 13,
    },
];
