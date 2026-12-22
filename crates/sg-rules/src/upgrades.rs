//! What can be studied: seven for each people. Four are plain (damage and armour, ground and air, three levels), three have a character of their own.
//!
//! The Special ones, asked for by their lanes with `Player::knows(rules, key)`:
//!
//! | Key | Lane | Does |
//! |---|---|---|
//! | `long_cables` | rig | Hoist: the Hook reaches 3 tiles further (7 -> 10) |
//! | `greased_hinges` | rig | buildings fold up and unfold in half the time |
//! | `deep_tide` | brine | while anybody knows it, high tide lasts 10 s longer (20 -> 30) |
//! | `deep_springs` | brine | wet ground reaches 2 tiles further |
//! | `thick_lead` | vit | what shatters leaves its shard with 70 % of its health instead of 40 % |
//! | `quick_shutters` | vit | changing the Focus takes 1 s instead of 4 |
//!
//! The rest need no lane: `Rules::damage_of`, `armour_of`, `reach_of`. Only `quick_claws` (`Gain::Speed`) is for `walk`.

use crate::row::len;
use sg_contract::*;

/// Percent for each level: large enough that even the smallest weapon (6) feels each one.
const SHARPER: i32 = 17;

struct Row {
    key: &'static str,
    people: People,
    hotkey: char,
    at: &'static str,
    needs: &'static [&'static str],
    /// Salt, Glow, seconds, levels.
    price: (i32, i32, u32, u8),
    /// Reach and Speed name their unit here.
    of: &'static str,
    gain: Gain,
    name: Words,
    about: Words,
}

const DAMAGE: Gain = Gain::Damage { air: false, percent: SHARPER };
const DAMAGE_AIR: Gain = Gain::Damage { air: true, percent: SHARPER };
const ARMOUR: Gain = Gain::Armour { air: false, points: 1 };
const ARMOUR_AIR: Gain = Gain::Armour { air: true, points: 1 };
/// Two of three peoples get about half as much Glow out of a vent as the Rigfolk, who send three Mules there; so they pay less of it.
const GROUND_RIG: (i32, i32, u32, u8) = (100, 80, 60, 3);
const GROUND: (i32, i32, u32, u8) = (100, 45, 60, 3);
const AIR_RIG: (i32, i32, u32, u8) = (100, 95, 65, 3);
const AIR: (i32, i32, u32, u8) = (100, 55, 65, 3);

#[rustfmt::skip]
const ROWS: &[Row] = &[
    // Rigfolk
    Row { key: "longer_nails", people: People::Rig, hotkey: 'D', at: "foundry", needs: &[], price: GROUND_RIG, of: "", gain: DAMAGE,
        name: ["Longer Nails", "Længere søm"],
        about: ["Everybody on the ground hits harder.", "Alle på jorden slår hårdere."] },
    Row { key: "spare_plates", people: People::Rig, hotkey: 'A', at: "foundry", needs: &[], price: GROUND_RIG, of: "", gain: ARMOUR,
        name: ["Spare Plates", "Ekstra plader"],
        about: ["There is always room for one more sheet of steel.", "Der er altid plads til én stålplade mere."] },
    Row { key: "heavier_scrap", people: People::Rig, hotkey: 'F', at: "foundry", needs: &["airmast"], price: AIR_RIG, of: "", gain: DAMAGE_AIR,
        name: ["Heavier Scrap", "Tungere skrot"],
        about: ["Gulls and Dredgers hit harder. Somebody gave them the anvils.", "Måger og Mudderpramme slår hårdere. Nogen gav dem amboltene."] },
    Row { key: "double_canvas", people: People::Rig, hotkey: 'G', at: "foundry", needs: &["airmast"], price: AIR_RIG, of: "", gain: ARMOUR_AIR,
        name: ["Double Canvas", "Dobbelt sejldug"],
        about: ["Flyers get a second skin and only a few holes.", "Flyvere får en ekstra hud og kun få huller."] },
    Row { key: "long_cables", people: People::Rig, hotkey: 'C', at: "foundry", needs: &["garage"], price: (100, 75, 45, 1), of: "", gain: Gain::Special,
        name: ["Longer Cables", "Længere kabler"],
        about: ["The Hoist's hook reaches three tiles further.", "Krogen når tre felter længere."] },
    Row { key: "greased_hinges", people: People::Rig, hotkey: 'H', at: "foundry", needs: &[], price: (75, 50, 40, 1), of: "", gain: Gain::Special,
        name: ["Greased Hinges", "Smurte hængsler"],
        about: ["Buildings fold and unfold in half the time, without the squeaking.", "Bygninger folder sig på den halve tid, og uden at hvine."] },
    Row { key: "taller_tower", people: People::Rig, hotkey: 'T', at: "foundry", needs: &["slip"], price: (150, 125, 60, 1), of: "piledriver", gain: Gain::Reach { kind: KindId(0), parts: len(150) },
        name: ["Taller Tower", "Højere tårn"],
        about: ["The Piledriver reaches a tile and a half further.", "Rambukken når halvandet felt længere."] },
    // Brine
    Row { key: "sharp_claws", people: People::Brine, hotkey: 'D', at: "moonaltar", needs: &[], price: GROUND, of: "", gain: DAMAGE,
        name: ["Sharper Claws", "Skarpere kløer"],
        about: ["Everything that walks, rolls or slithers bites harder.", "Alt, der går, triller eller sno'r sig, bider hårdere."] },
    Row { key: "thick_shells", people: People::Brine, hotkey: 'A', at: "moonaltar", needs: &[], price: GROUND, of: "", gain: ARMOUR,
        name: ["Thicker Shells", "Tykkere skaller"],
        about: ["Another ring of shell, another year of peace.", "En ring mere på skallen, et år mere i fred."] },
    Row { key: "long_barbs", people: People::Brine, hotkey: 'F', at: "moonaltar", needs: &["driftnest"], price: AIR, of: "", gain: DAMAGE_AIR,
        name: ["Longer Barbs", "Længere brodde"],
        about: ["Flyers sting harder.", "Flyvere stikker hårdere."] },
    Row { key: "slick_skin", people: People::Brine, hotkey: 'G', at: "moonaltar", needs: &["driftnest"], price: AIR, of: "", gain: ARMOUR_AIR,
        name: ["Slick Skin", "Glat hud"],
        about: ["Shots slide off flyers. So does everything else.", "Skud glider af flyvere. Det gør alt andet også."] },
    Row { key: "deep_tide", people: People::Brine, hotkey: 'E', at: "moonaltar", needs: &["grotto"], price: (150, 75, 60, 1), of: "", gain: Gain::Special,
        name: ["Deeper Tides", "Dybere tidevand"],
        about: ["High tide stays ten seconds longer, for everybody. The sea likes it here.", "Højvandet bliver ti sekunder længere, for alle. Havet kan lide at være her."] },
    Row { key: "deep_springs", people: People::Brine, hotkey: 'M', at: "moonaltar", needs: &[], price: (100, 45, 45, 1), of: "", gain: Gain::Special,
        name: ["Deeper Springs", "Dybere kilder"],
        about: ["Wet ground reaches two tiles further round every spring and spire.", "Våd jord når to felter længere ud om hver kilde og hvert spir."] },
    Row { key: "quick_claws", people: People::Brine, hotkey: 'N', at: "moonaltar", needs: &[], price: (75, 40, 45, 1), of: "nipper", gain: Gain::Speed { kind: KindId(0), percent: 15 },
        name: ["Sideways Is Faster", "Sidelæns går hurtigst"],
        about: ["Nippers run 15 % faster.", "Nivere løber 15 % hurtigere."] },
    // Vitrine
    Row { key: "keen_edges", people: People::Vit, hotkey: 'D', at: "crucible", needs: &[], price: GROUND, of: "", gain: DAMAGE,
        name: ["Keener Edges", "Skarpere kanter"],
        about: ["Blades, rays and fire on the ground do more damage.", "Klinger, stråler og ild på jorden gør mere skade."] },
    Row { key: "tempered_glass", people: People::Vit, hotkey: 'A', at: "crucible", needs: &[], price: GROUND, of: "", gain: ARMOUR,
        name: ["Tempered Glass", "Hærdet glas"],
        about: ["Heated, cooled, heated again. It holds a grudge and a blow.", "Varmet, kølet, varmet igen. Det kan tåle et slag og husker det."] },
    Row { key: "hot_panes", people: People::Vit, hotkey: 'F', at: "crucible", needs: &["atelier"], price: AIR, of: "", gain: DAMAGE_AIR,
        name: ["Hotter Panes", "Varmere ruder"],
        about: ["Flares and Rose Windows do more damage.", "Ildfugle og Rosevinduer gør mere skade."] },
    Row { key: "double_glazing", people: People::Vit, hotkey: 'G', at: "crucible", needs: &["atelier"], price: AIR, of: "", gain: ARMOUR_AIR,
        name: ["Double Glazing", "Termoruder"],
        about: ["Flyers take more, and it is no longer draughty up there.", "Flyvere kan tåle mere, og det trækker ikke længere deroppe."] },
    Row { key: "thick_lead", people: People::Vit, hotkey: 'L', at: "crucible", needs: &[], price: (125, 60, 60, 1), of: "", gain: Gain::Special,
        name: ["Thicker Lead Lines", "Tykkere blykanter"],
        about: ["Whoever shatters leaves a shard with 70 % of its health.", "Den, der går i stykker, efterlader et skår med 70 % af sin styrke."] },
    Row { key: "quick_shutters", people: People::Vit, hotkey: 'Q', at: "crucible", needs: &[], price: (75, 40, 40, 1), of: "", gain: Gain::Special,
        name: ["Quick Shutters", "Kvikke skodder"],
        about: ["Changing the Focus takes one second instead of four.", "Det tager ét sekund i stedet for fire at flytte lyset."] },
    Row { key: "wide_rings", people: People::Vit, hotkey: 'R', at: "crucible", needs: &[], price: (125, 60, 60, 1), of: "glint", gain: Gain::Reach { kind: KindId(0), parts: len(100) },
        name: ["Wider Rings", "Videre ringe"],
        about: ["Glints shoot one tile further.", "Glimt skyder ét felt længere."] },
];

pub fn upgrades(rules: &Rules) -> Vec<Upgrade> {
    let made = |r: &Row| {
        let (salt, glow, time, levels) = r.price;
        let gain = match r.gain {
            Gain::Reach { parts, .. } => Gain::Reach { kind: rules.named(r.of), parts },
            Gain::Speed { percent, .. } => Gain::Speed { kind: rules.named(r.of), percent },
            other => other,
        };
        Upgrade {
            key: r.key,
            people: r.people,
            name: r.name,
            about: r.about,
            hotkey: r.hotkey,
            at: rules.named(r.at),
            needs: r.needs.iter().map(|n| rules.named(n)).collect(),
            salt,
            glow,
            time: secs(time),
            levels,
            gain,
        }
    };
    ROWS.iter().map(made).collect()
}
