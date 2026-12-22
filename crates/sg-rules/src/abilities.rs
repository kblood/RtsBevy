//! What abilities cost and how they aim. Energy comes back at 0.7 a second and a new unit has half of its own, so most can do their trick once at
//! once and then every one to two minutes; only the Sweep of a new Aurora has to wait. Hotkeys: see `keys.rs`.

use crate::row::len;
use sg_contract::{Ability::*, *};

/// Energy, seconds of rest, reach in hundredths of a tile.
#[rustfmt::skip]
fn a(ability: Ability, hotkey: char, energy: i32, rest: u32, reach: i32, aim: Aim, name: Words, about: Words) -> AbilityRule {
    AbilityRule { ability, name, about, hotkey, energy, rest: secs(rest), reach: len(reach), aim }
}

#[rustfmt::skip]
pub fn abilities() -> Vec<AbilityRule> {
    vec![
        a(Set, 'D', 0, 1, 0, Aim::None, ["Settle in", "Slå sig ned"],
            ["Digs in, folds out or shuts the door; and the other way round.", "Graver sig ned, folder sig ud eller lukker døren; og omvendt."]),
        // Rigfolk
        a(Hook, 'G', 50, 6, 700, Aim::Unit, ["Hook", "Krog"],
            ["Drags one enemy over here for a serious talk.", "Haler én fjende herover til en alvorlig snak."]),
        a(Overtime, 'O', 50, 2, 0, Aim::None, ["Overtime", "Overarbejde"],
            ["Friends within 3 tiles work, walk and shoot twice as fast for 10 seconds. It wears on them.",
             "Venner inden for 3 felter arbejder, går og skyder dobbelt så hurtigt i 10 sekunder. Det slider på dem."]),
        a(Flare, 'F', 40, 4, 1600, Aim::Place, ["Flare", "Nødblus"],
            ["Lights up a far place for 12 seconds. Nothing hides under it.", "Lyser et fjernt sted op i 12 sekunder. Intet kan gemme sig under det."]),
        // Never a letter of the workers' list of houses: whoever still has the Yard in the hand would fold up the whole base.
        a(Pack, 'Z', 0, 2, 0, Aim::None, ["Pack up", "Pak sammen"],
            ["Folds the building on to its wheels. Unfold it wherever you like better.",
             "Folder bygningen sammen på hjul. Fold den ud, hvor du hellere vil bo."]),
        // Brine
        a(Ink, 'I', 75, 3, 650, Aim::Place, ["Ink cloud", "Blæksky"],
            ["Enemies inside see only two tiles far for 10 seconds.", "Fjender i skyen ser kun to felter frem i 10 sekunder."]),
        a(Grab, 'G', 50, 6, 200, Aim::Unit, ["Embrace", "Kram"],
            ["Holds one enemy for 5 seconds. They rarely hug back.", "Holder én fjende fast i 5 sekunder. De krammer sjældent tilbage."]),
        a(Puff, 'F', 50, 8, 0, Aim::None, ["Deep breath", "Dyb indånding"],
            ["Leaves a poison cloud right here, for flyers too.", "Efterlader en giftsky lige her, også for flyvere."]),
        a(Swallow, 'W', 75, 12, 120, Aim::Unit, ["Swallow", "Slug"],
            ["One enemy goes in whole. Gone in 15 seconds, unless the Leviathan falls first.",
             "Én fjende ryger hel ned. Væk efter 15 sekunder, medmindre Leviatanen falder først."]),
        a(CallTide, 'T', 100, 90, 0, Aim::None, ["Call the tide", "Kald på havet"],
            ["High tide now, for everybody. Eggs hatch, basins fill.", "Højvande nu, for alle. Æg klækkes, lavninger fyldes."]),
        // Vitrine
        a(Blink, 'K', 35, 2, 600, Aim::Place, ["Step through", "Træd igennem"],
            ["Is here, then is there. Up to 6 tiles.", "Er her, og så er hun der. Op til 6 felter."]),
        a(MirrorStep, 'Q', 0, 5, 150, Aim::Unit, ["Mirror step", "Spejltrin"],
            ["Steps into the Mirror nearby and comes out of the one you choose.", "Går ind i Spejlet ved siden af og kommer ud af det, du vælger."]),
        a(Images, 'I', 75, 3, 600, Aim::Unit, ["False images", "Falske billeder"],
            ["Two false ones for 20 seconds. They cannot hurt a fly, but look as if they could.",
             "To falske i 20 sekunder. De kan ikke gøre en flue fortræd, men ser ud, som om de kan."]),
        a(Sweep, 'W', 110, 20, 600, Aim::Place, ["Sweep", "Fejesving"],
            ["The beam sweeps a quarter circle and everybody in it.", "Strålen fejer en kvart cirkel og alle i den."]),
    ]
}
