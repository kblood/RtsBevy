//! The longer texts of the menu: how to play, the rule of each people in five sentences, and the missions. English, Danish.

use sg_contract::People;

type Words = [&'static str; 2];

/// Sign, heading, text.
pub const BASICS: [(&str, Words, Words); 6] = [
    (
        "salt",
        ["Gather", "Saml"],
        [
            "Salt lies in crystals, Glow rises from vents. Two workers on each crystal are enough; the vent needs a building first.",
            "Salt ligger i krystaller, Glød stiger op af kilder. To arbejdere pr. krystal er nok; en Glødkilde skal først have en bygning oven på.",
        ],
    ),
    (
        "hammer",
        ["Build", "Byg"],
        [
            "Choose a worker, a building and a place. Never stop making workers in the first five minutes.",
            "Vælg en arbejder, en bygning og et sted. Lav arbejdere hele tiden de første fem minutter.",
        ],
    ),
    (
        "crowd",
        ["Make room", "Skaf plads"],
        [
            "Every unit needs a place: bunks, food or light. Build the next one before the last place is taken.",
            "Hver enhed kræver en plads: køjer, føde eller lys. Byg den næste, før den sidste plads er brugt.",
        ],
    ),
    (
        "eye",
        ["Scout", "Spejd"],
        [
            "You only see what your own see, and nobody sees up a cliff. Send somebody quick to see what they are up to.",
            "Du ser kun det, dine egne ser, og ingen kan se op ad en klippe. Send en hurtig spejder ud, og se, hvad de andre har gang i.",
        ],
    ),
    (
        "wave",
        ["Mind the tide", "Hold øje med tidevandet"],
        [
            "At high tide the basins fill: most wade slowly, the Brine swim fast. At low tide the short cuts lie open.",
            "Ved højvande fyldes lavningerne: de fleste vader langsomt, havfolket svømmer hurtigt. Ved lavvande er genvejene åbne.",
        ],
    ),
    ("flag", ["Win", "Vind"], ["A player is out when their last building falls.", "En spiller er ude, når den sidste bygning er væk."]),
];

/// Name of the rule, five sentences, and three who show it.
pub struct Rule {
    pub name: Words,
    pub text: [Words; 5],
    pub shown_by: [&'static str; 3],
}
pub fn rule(p: People) -> Rule {
    match p {
        People::Rig => Rule {
            name: ["Nothing is thrown away", "Intet smides ud"],
            text: [
                [
                    "When one of their machines falls, it leaves a wreck, and the crew climbs out alive.",
                    "Når en af deres maskiner falder, efterlader den et vrag, og mandskabet kravler levende ud.",
                ],
                [
                    "Any crew member can climb into a wreck and start it again, so hold the ground on which you fought.",
                    "Alle fra et mandskab kan kravle ind i et vrag og få det i gang, så hold slagmarken bagefter.",
                ],
                [
                    "Mules also cut up the wrecks of anybody for salt: a lost battle still feeds whoever stands there last.",
                    "Muldyr skærer også alle andres vrag op til salt: selv et tabt slag mætter den, der står der til sidst.",
                ],
                [
                    "Every building folds up, drives away and unfolds elsewhere, but while it is packed it can do nothing at all.",
                    "Hver bygning kan pakkes sammen, køre væk og foldes ud et andet sted, men så længe den er pakket, kan den ingenting.",
                ],
                [
                    "Overtime doubles the pace of a building and wears it down; keep Torchers near, or it falls apart on its own.",
                    "Overarbejde fordobler en bygnings tempo og slider den ned; hav Svejsere i nærheden, ellers falder den selv fra hinanden.",
                ],
            ],
            shown_by: ["hoist", "bosun", "yard"],
        },
        People::Brine => Rule {
            name: ["The tide and the years", "Tidevandet og årene"],
            text: [
                [
                    "The sea is low for forty-five seconds and high for twenty, and with it everything of the Brine rises and falls.",
                    "Havet står lavt i femogfyrre sekunder og højt i tyve, og med det stiger og falder alt hos havfolket.",
                ],
                [
                    "Eggs can be laid at any time, but they all hatch together when the water comes: that is when an attack begins.",
                    "Æg kan lægges når som helst, men de klækkes alle på én gang, når vandet kommer: dér begynder et angreb.",
                ],
                [
                    "They heal and hurry on wet ground, which springs and spires spread, twice as far at high tide.",
                    "På våd jord heler de og er hurtigere. Kilder og spir breder den ud, dobbelt så langt ved højvande.",
                ],
                [
                    "Whoever lives long and wins fights moults twice, from Young to Grown to Elder: larger, tougher and stronger each time.",
                    "Den, der lever længe og vinder kampe, skifter ham to gange, fra ung til voksen til gammel: større, sejere og stærkere hver gang.",
                ],
                [
                    "So bring your old ones home alive, and let the Moon Altar call the sea when you cannot wait for it.",
                    "Så få dine gamle hjem i live, og lad Månealteret kalde på havet, når du ikke kan vente på det.",
                ],
            ],
            shown_by: ["leviathan", "broodpool", "moonaltar"],
        },
        People::Vit => Rule {
            name: ["Three colours", "Tre farver"],
            text: [
                [
                    "The Kiln makes only three shards: red Flint strikes, yellow Glint shoots, blue Gloss protects.",
                    "Ovnen laver kun tre skår: rød Flint slår, gul Glimt skyder, blå Glans beskytter.",
                ],
                [
                    "Two shards that stand together fuse into something new, six pairs in all, and all three colours make white: Aurora.",
                    "To skår, der står sammen, smelter til noget nyt. Der er seks slags par, og alle tre farver giver hvidt: Aurora.",
                ],
                [
                    "What was fused does not die at once: it shatters into one of its shards, and that one can fuse again.",
                    "Det, der er smeltet sammen, dør ikke med det samme: Det splintres til et af sine skår, som kan smeltes sammen igen.",
                ],
                [
                    "All their light goes to one place, the Kiln to make faster, the Ward for shields or the Edge for sharper weapons.",
                    "Alt deres lys går ét sted hen: Ovnen giver mere fart, Værnet giver skjolde, og Klingen giver skarpere våben.",
                ],
                [
                    "Moving the light takes four seconds, so decide before the fight begins, and fuse before you walk into it.",
                    "Det tager fire sekunder at flytte lyset, så bestem dig før kampen, og smelt farverne sammen, inden den begynder.",
                ],
            ],
            shown_by: ["flint", "glint", "gloss"],
        },
    }
}

/// Who stands on the card of each mission, and what to think of.
pub const MISSIONS: [(&str, Words); 3] = [
    ("bosun", ["Mend what falls. Win the shore.", "Reparér det, der falder. Vind kysten."]),
    ("leviathan", ["Strike when the water is high.", "Slå til, når vandet står højt."]),
    ("viridian", ["Fuse first, then fight.", "Smelt først, kæmp bagefter."]),
];
