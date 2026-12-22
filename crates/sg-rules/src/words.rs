//! Names that belong to no unit. English, Danish.

use sg_contract::*;

pub fn people_name(p: People) -> Words {
    match p {
        People::Rig => ["Rigfolk", "Rigfolket"],
        People::Brine => ["Brine", "Havfolket"],
        People::Vit => ["Vitrine", "Vitrinerne"],
    }
}
pub fn people_about(p: People) -> Words {
    match p {
        People::Rig => [
            "Salvage crews with their whole town on wheels. Nothing is thrown away: wrecks are scrap, or start again.",
            "Skrotsamlere med hele byen på hjul. Intet bliver smidt ud: vrag er skrot, eller de starter igen.",
        ],
        People::Brine => [
            "The reef has come ashore. All eggs hatch at high tide, and whoever lives long grows large.",
            "Revet er gået i land. Alle æg klækkes ved højvande, og den, der lever længe, bliver stor.",
        ],
        People::Vit => [
            "Stained glass that decided to walk. Three colours, melted together in the field into whatever is needed.",
            "Glasmosaik, der besluttede at gå selv. Tre farver, der smeltes sammen i felten til det, der er brug for.",
        ],
    }
}
/// What the army supply is called.
pub fn room_name(p: People) -> Words {
    match p {
        People::Rig => ["Bunks", "Køjer"],
        People::Brine => ["Food", "Føde"],
        People::Vit => ["Light", "Lys"],
    }
}
pub fn good_name(g: Good) -> Words {
    match g {
        Good::Salt => ["Salt", "Salt"],
        Good::Glow => ["Glow", "Glød"],
    }
}
/// `Unit::age` of the Brine.
pub fn age_name(age: u8) -> Words {
    match age {
        0 => ["Young", "Ung"],
        1 => ["Grown", "Voksen"],
        _ => ["Elder", "Gammel"],
    }
}
pub fn focus_name(f: Focus) -> Words {
    match f {
        Focus::Kiln => ["Kiln", "Ovnen"],
        Focus::Ward => ["Ward", "Værnet"],
        Focus::Edge => ["Edge", "Æggen"],
    }
}
pub fn focus_about(f: Focus) -> Words {
    match f {
        Focus::Kiln => ["Everything is made a third faster.", "Alt bliver lavet en tredjedel hurtigere."],
        Focus::Ward => ["Shields come back at once and three times as fast.", "Skjolde kommer igen med det samme og tre gange så hurtigt."],
        Focus::Edge => ["All weapons do a quarter more damage.", "Alle våben gør en fjerdedel mere skade."],
    }
}
