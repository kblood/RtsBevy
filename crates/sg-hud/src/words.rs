//! What the HUD says by itself. English, Danish.

use sg_contract::{Affliction, Clip, Order, Refusal, Words};

pub(crate) const HUSH: Words = ["Click: go on", "Klik: videre"];
pub(crate) const EXTRA: Words = ["Not needed for winning.", "Behøves ikke for at vinde."];
pub(crate) const MOVE: [Words; 2] = [["Move", "Gå"], ["Go there without looking round.", "Gå derhen uden at se sig om."]];
pub(crate) const STOP: [Words; 2] = [["Stop", "Stop"], ["Forget all orders.", "Glem alle ordrer."]];
pub(crate) const HOLD: [Words; 2] =
    [["Hold", "Hold stillingen"], ["Stay, and shoot at whoever comes near.", "Bliv stående, og skyd på dem, der kommer nær."]];
pub(crate) const PATROL: [Words; 2] =
    [["Patrol", "Patruljer"], ["To and fro between here and there.", "Frem og tilbage mellem her og der."]];
pub(crate) const ATTACK: [Words; 2] = [
    ["Attack", "Angrib"],
    [
        "Click on somebody, or on the ground: they fight whoever they meet on the way.",
        "Klik på nogen eller på jorden: de slås med alle, de møder på vejen.",
    ],
];
pub(crate) const HARVEST: [Words; 2] = [["Harvest", "Høst"], ["Bring home salt, Glow or a wreck.", "Hent salt, glød eller et vrag hjem."]];
pub(crate) const MEND: [Words; 2] =
    [["Mend", "Reparer"], ["Mends machines and buildings, for a little salt.", "Reparerer maskiner og bygninger for lidt salt."]];
pub(crate) const UNLOAD: [Words; 2] = [["Unload", "Sæt af"], ["Go there and let everybody out.", "Kør derhen, og luk alle ud."]];
pub(crate) const BUILD: [Words; 2] = [["Build", "Byg"], ["Show the buildings.", "Vis bygningerne."]];
pub(crate) const BACK: [Words; 2] = [["Back", "Tilbage"], ["To the orders.", "Til ordrerne."]];
pub(crate) const RALLY: [Words; 2] = [
    ["Meeting place", "Samlingssted"],
    ["New ones go there: to a place, a field or a transport.", "Nye enheder går derhen: til et sted, en krystal eller en transport."],
];
pub(crate) const TEAR_DOWN: [Words; 2] = [["Tear down", "Riv ned"], ["Gives a part of the price back.", "Giver en del af prisen tilbage."]];
pub(crate) const GIVE_UP: [Words; 2] =
    [["Give up", "Opgiv"], ["Three quarters of the price come back.", "Tre fjerdedele af prisen kommer tilbage."]];
pub(crate) const UNFOLD: [Words; 2] =
    [["Unfold", "Slå op"], ["Drive there and become a house again.", "Kør derhen, og bliv en bygning igen."]];
pub(crate) const OVERTIME: [Words; 2] = [
    ["Overtime", "Overarbejde"],
    [
        "Twice as fast, but the house loses 1 % health a second. Again to stop.",
        "Dobbelt så hurtigt, men bygningen mister 1 % helbred i sekundet. Tryk igen for at stoppe.",
    ],
];

pub(crate) const NEEDS: Words = ["Needs", "Kræver"];
pub(crate) const FROM: Words = ["Melts together", "Smeltes af"];
pub(crate) const LEVEL: Words = ["Level", "Trin"];
pub(crate) const LEARNT: Words = ["All learnt.", "Alt er lært."];
pub(crate) const ENERGY: Words = ["energy", "energi"];
pub(crate) const INCOME: Words = ["came in during the last minute", "er kommet ind i det sidste minut"];
pub(crate) const SALT_ABOUT: Words = [
    "Workers bring it home from the white crystals. Wrecks hold some, too.",
    "Arbejderne henter det i de hvide krystaller. Der er også noget i vrag.",
];
pub(crate) const GLOW_ABOUT: Words =
    ["Comes from the vents in the ground, through a building on top.", "Kommer op af Glødkilder. Der skal en bygning oven på kilden."];
pub(crate) const ROOM_ABOUT: [Words; 3] = [
    ["Everybody needs a bunk. Bunkhouses and Yards have more of them.", "Alle skal have en køje. Sovevogne og Skrotpladser giver flere."],
    ["Everybody eats. Kelp and main buildings give more.", "Alle skal spise. Tangskove og Kildevæld giver mere."],
    ["Everybody burns light. Heliostats and Great Lenses give more.", "Alle bruger lys. Solfangere og Store Linser giver mere."],
];
pub(crate) const LOW: Words = ["Low tide", "Lavvande"];
pub(crate) const HIGH: Words = ["High tide", "Højvande"];
pub(crate) const COMES: Words = ["The sea comes!", "Havet kommer!"];
pub(crate) const TIDE_ABOUT: Words = [
    "At high tide the basins fill: Brine are quicker there and all ripe eggs hatch. The wet ground grows.",
    "Ved højvande fyldes lavningerne: Havfolket er hurtigere der, og alle modne æg klækkes. Den våde jord vokser.",
];
pub(crate) const IDLE: [Words; 2] = [["Idle workers", "Ledige arbejdere"], ["Click for the next one (F1).", "Klik for den næste (F1)."]];
pub(crate) const CLOCK: [Words; 2] =
    [["Time played", "Spilletid"], ["F5 to F8 change the pace, F9 stops the clock.", "F5 til F8 ændrer farten, F9 stopper uret."]];
pub(crate) const EGGS: [Words; 2] =
    [["Eggs", "Æg"], ["They hatch when they are ripe and the sea is in.", "De klækkes, når de er modne, og havet er inde."]];
pub(crate) const WRECKS: [Words; 2] = [
    ["Wrecks", "Vrag"],
    ["Take them apart for salt, or let a crew start them again.", "Skil dem ad for salt, eller lad et mandskab starte dem igen."],
];
pub(crate) const WORKS_LATE: Words = ["Houses on overtime lose health.", "Bygninger på overarbejde mister helbred."];
pub(crate) const HEALTH: Words = ["Health", "Helbred"];
pub(crate) const SHIELD: [Words; 2] =
    [["Shield", "Skjold"], ["Comes back by itself after a while without hits.", "Kommer igen af sig selv efter lidt tid i fred."]];
pub(crate) const POWER: Words = ["Energy", "Energi"];
pub(crate) const GROWTH: [Words; 2] = [
    ["Growth", "Vækst"],
    [
        "Grows with time, faster on wet ground and by fighting. Only fighters become Elders.",
        "Vokser med tiden, hurtigere på våd jord og i kamp. Kun de, der har kæmpet, bliver gamle.",
    ],
];
pub(crate) const ARMOUR: [Words; 2] = [["Armour", "Panser"], ["Taken off every hit.", "Trækkes fra hvert slag."]];
pub(crate) const KILLS: Words = ["fallen", "nedlagt"];
pub(crate) const FIELDS: Words = ["tiles", "felter"];
pub(crate) const PACE: Words = ["tiles/s", "felter/s"];
pub(crate) const SIGHT: Words = ["Sight", "Syn"];
pub(crate) const SPEED: Words = ["Speed", "Fart"];
pub(crate) const REACH: Words = ["Reach", "Rækkevidde"];
pub(crate) const PER: Words = ["every", "hvert"];
pub(crate) const AGAINST: [Words; 4] = [["soft", "bløde"], ["hard", "hårde"], ["huge", "store"], ["houses", "huse"]];
pub(crate) const AIMS: [Words; 3] = [["Ground and air", "Jord og luft"], ["Only the ground", "Kun jorden"], ["Only the air", "Kun luften"]];
pub(crate) const MAKING: Words = ["Making", "Laver"];
pub(crate) const GIVE_BACK: Words = ["Click: give it up, the price comes back.", "Klik: opgiv det, prisen kommer tilbage."];
pub(crate) const STUCK: Words = ["Waits: no room, or the door is blocked.", "Venter: ingen plads, eller døren er spærret."];
pub(crate) const SITE: Words = ["Being built", "Bliver bygget"];
pub(crate) const NOBODY: Words = ["Nobody is building here.", "Ingen bygger her."];
pub(crate) const PACKED: Words = ["Packed up", "Pakket sammen"];
pub(crate) const FOLDING: Words = ["Folding", "Folder"];
pub(crate) const HATCH: Words = ["Hatches in", "Klækkes om"];
pub(crate) const INSIDE: Words = ["Inside", "Om bord"];
pub(crate) const LEFT: Words = ["left", "tilbage"];
pub(crate) const FRIEND: Words = ["Ally", "Allieret"];
pub(crate) const FOE: Words = ["Enemy", "Fjende"];
pub(crate) const IMAGE: Words = ["Only an image", "Kun et spejlbillede"];
pub(crate) const PICK: Words = ["Left: only this one. Right: not this one.", "Venstre: kun denne. Højre: ikke denne."];
pub(crate) const PICK_ALL: Words = ["Left: only these. Right: not these.", "Venstre: kun disse. Højre: ikke disse."];
pub(crate) const FIND: Words = ["Click: look there.", "Klik: se derhen."];
pub(crate) const FORGET: Words = ["Left: look there. Right: put away.", "Venstre: se derhen. Højre: læg væk."];
pub(crate) const CLICK: Words = ["click on a target", "klik på et mål"];
pub(crate) const PLACE: Words = ["click where it shall stand", "klik, hvor den skal stå"];

pub(crate) const RAID: Words = ["We are under attack!", "Vi bliver angrebet!"];
pub(crate) const RAID_BASE: Words = ["Our base is under attack!", "Vores base bliver angrebet!"];
pub(crate) const BUILT: Words = ["Finished", "Færdig"];
pub(crate) const MADE: Words = ["Ready", "Klar"];
pub(crate) const LEARNED: Words = ["Learnt", "Lært"];
pub(crate) const FUSED: Words = ["Melted together", "Smeltet sammen"];
pub(crate) const HATCHED: Words = ["eggs have hatched", "æg er klækket"];
pub(crate) const HATCHED_ONE: Words = ["An egg has hatched", "Et æg er klækket"];
pub(crate) const GROWN: Words = ["is now", "er nu"];
pub(crate) const STARTED: Words = ["Runs again", "Kører igen"];
pub(crate) const EMPTY: [Words; 2] =
    [["The salt here is used up.", "Saltet her er brugt op."], ["This vent is empty.", "Denne Glødkilde er tom."]];
pub(crate) const FELL: Words = ["Lost", "Tabt"];
pub(crate) const OUT: Words = ["are out of the game", "er ude af spillet"];
pub(crate) const CALLED: Words = ["Somebody has called the sea!", "Nogen har kaldt på havet!"];

pub(crate) fn refusal(why: Refusal) -> Words {
    match why {
        Refusal::Salt => ["Not enough salt.", "Der mangler salt."],
        Refusal::Glow => ["Not enough Glow.", "Der mangler glød."],
        Refusal::Room => ["No room for more.", "Der er ikke plads til flere."],
        Refusal::Needs => ["Something must be built first.", "Noget skal bygges først."],
        Refusal::Place => ["Not here.", "Ikke her."],
        Refusal::Wet => ["Only on wet ground.", "Kun på våd jord."],
        Refusal::Vent => ["Only on a vent.", "Kun på en Glødkilde."],
        Refusal::Energy => ["Not ready yet.", "Ikke klar endnu."],
        Refusal::Queue => ["The queue is full.", "Køen er fuld."],
        Refusal::Reach => ["Too far away.", "For langt væk."],
        Refusal::Target => ["That is no target for it.", "Det er ikke et mål for den."],
    }
}
pub(crate) fn notice(key: &str) -> Words {
    match key {
        "notice.saved" => ["Saved.", "Gemt."],
        "notice.save-failed" => ["Could not save.", "Kunne ikke gemme."],
        "notice.load-failed" => ["The save is damaged or older than this game.", "Filen er beskadiget eller ældre end spillet."],
        "notice.tale-lost" => ["The story of this save is lost.", "Historien i det gemte spil er gået tabt."],
        "notice.replay-failed" => ["This recording cannot be read.", "Optagelsen kan ikke læses."],
        "notice.replay-older" => ["This recording is from another version of the game.", "Optagelsen er fra en anden version af spillet."],
        "notice.replay-ended" => ["The recording ends here. Play on!", "Optagelsen slutter her. Spil videre!"],
        _ => ["Something happened.", "Der skete noget."],
    }
}
pub(crate) fn ailment(a: Affliction) -> [Words; 2] {
    match a {
        Affliction::Slowed => [["Slowed", "Sinket"], ["Half speed.", "Halv fart."]],
        Affliction::Held => [["Held", "Holdt fast"], ["Can't walk.", "Kan ikke gå."]],
        Affliction::Stunned => [["Stunned", "Lammet"], ["Can do nothing.", "Kan ingenting."]],
        Affliction::Burning => [["Burning", "Brænder"], ["Loses health.", "Taber helbred."]],
        Affliction::Poisoned => [["Poisoned", "Forgiftet"], ["Loses health, whatever the armour.", "Taber helbred uanset panser."]],
        Affliction::Blinded => [["Blinded", "Blændet"], ["Sees only two tiles.", "Ser kun to felter."]],
        Affliction::Overtime => [["Overtime", "Overarbejde"], ["Twice as fast, and loses health.", "Dobbelt så hurtig og taber helbred."]],
        Affliction::Domed => [["Under the dome", "Under kuplen"], ["Shots do no damage.", "Skud gør ingen skade."]],
        Affliction::Revealed => [["Revealed", "Afsløret"], ["Everybody sees it.", "Alle kan se den."]],
        Affliction::Mending => [["Mending", "Heles"], ["Gains health.", "Får helbred igen."]],
    }
}
/// What it is doing.
pub(crate) fn doing(o: Option<&Order>, clip: Clip) -> Words {
    match o {
        None if clip == Clip::Work => ["At work", "Arbejder"],
        None => ["Idle", "Ledig"],
        Some(Order::Move(_)) => ["On the way", "På vej"],
        Some(Order::AttackMove(_) | Order::Attack(_) | Order::AttackGround(_)) => ["Attacking", "Angriber"],
        Some(Order::Patrol(..)) => ["On patrol", "På patrulje"],
        Some(Order::Hold) => ["Holding", "Holder stillingen"],
        Some(Order::Follow(_)) => ["Following", "Følger"],
        Some(Order::Harvest(_)) => ["Harvesting", "Høster"],
        Some(Order::Scrap(_)) => ["Taking a wreck apart", "Skiller et vrag ad"],
        Some(Order::Return) => ["Bringing it home", "Bringer det hjem"],
        Some(Order::Build(..) | Order::Help(_)) => ["Building", "Bygger"],
        Some(Order::Mend(_)) => ["Mending", "Reparerer"],
        Some(Order::Man(_)) => ["Going to a wreck", "På vej til et vrag"],
        Some(Order::Board(_)) => ["Going on board", "Går om bord"],
        Some(Order::Unload(_)) => ["Unloading", "Sætter af"],
        Some(Order::Cast(..)) => ["Busy", "Optaget"],
        Some(Order::Fuse) => ["Melting together", "Smelter sammen"],
    }
}
