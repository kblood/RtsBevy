//! One lesson for each people. The opponent sleeps; what comes, comes by waves. Each step asks for one thing of the people's own rule.

use crate::{Face::*, *};

pub static LESSONS: [Chapter; 3] = [
    Chapter {
        key: "lesson-rig",
        lesson: true,
        people: People::Rig,
        name: ["Lesson: Nothing Is Thrown Away", "Lektion: Intet smides ud"],
        about: [
            "Start old wrecks again, and drive your whole base to better ground. With Captain Gerda Bolt, who shouts a little.",
            "Start gamle vrag igen, og kør hele basen til et bedre sted. Med kaptajn Gerda Bolt, der råber en smule.",
        ],
        minutes: 7,
        opening: [
            "The salt in this hollow lasts until about lunch. But look beyond the gate: six machines that only need a kind word and a kick.",
            "Saltet her i lavningen rækker til omkring frokost. Men se uden for porten: seks maskiner, der kun mangler et venligt ord og et spark.",
        ],
        ending: [
            "You start what is broken and move what stands still. That is all there is to being Rigfolk. The rest is soup.",
            "Du starter det, der er gået i stykker, og flytter det, der står stille. Mere er der ikke ved at være Rigfolk. Resten er suppe.",
        ],
        level: "m1rig",
        seats: &[seat(People::Rig, 0, None), seat(People::Vit, 1, Some(Skill::Calm))],
        goals: &[
            goal(0, Want::Make(&["mule"], 2), ["Make 2 Mules in the Yard", "Lav 2 Muldyr på Skrotpladsen"]),
            goal(
                1,
                Want::Restart(1),
                ["Send a Rivet to a wreck beyond the gate and start it", "Send en Nitte hen til et vrag uden for porten, og start det"],
            ),
            goal(2, Want::Restart(4), ["Start 4 wrecks in all", "Start 4 vrag i alt"]),
            goal(
                2,
                Want::Slay { much: 2, wet: false },
                ["Chase away the two Flints in the graveyard", "Jag de to Flinter væk fra skrotkirkegården"],
            ),
            goal(
                3,
                Want::Bring { who: Who::Kind("yard"), much: 1, at: (60, 48), near: 6 },
                [
                    "Pack up the Yard, drive it to the mark in the east and unfold it",
                    "Pak Skrotpladsen sammen, kør den til mærket mod øst, og fold den ud",
                ],
            ),
            goal(
                4,
                Want::Stand("gluepump", 1),
                ["Let a Mule build a Glow Pump on a vent", "Lad et Muldyr bygge en Glødepumpe på en kilde"],
            ),
            goal(5, Want::Raze(&["kiln"], 1), ["Bring down the Kiln on the heights in the north", "Riv Glasovnen på højen mod nord ned"]),
        ],
        cues: &[
            cue(
                When::Start,
                Gerda,
                [
                    "Morning! I'm Gerda. That is our Yard. Click it and make two Mules, somebody has to carry all this.",
                    "Godmorgen! Jeg er Gerda. Det der er vores Skrotplads. Klik på den, og lav to Muldyr. Nogen skal jo slæbe.",
                ],
            ),
            cue(
                When::Step(1),
                Gerda,
                [
                    "Good. Now take a Rivet through the gate in the east and right-click a wreck. She climbs in, and off it goes.",
                    "Godt. Tag nu en Nitte gennem porten mod øst, og højreklik på et vrag. Hun kravler ind, og så kører den.",
                ],
            ),
            cue(
                When::Still(1, 60),
                Gerda,
                [
                    "Any crew can do it: Rivets, Torchers, Lookouts. Mules only take wrecks apart. Mules have no romance in them.",
                    "Alt mandskab kan: Nitter, Svejsere, Udkig. Muldyr skiller bare vragene ad. Muldyr har ingen romantik i sig.",
                ],
            ),
            cue(
                When::Reached(1),
                Gerda,
                [
                    "Hear that cough? That is the sound of not paying.",
                    "Kan du høre den hoste? Sådan lyder det, når man slipper for at betale.",
                ],
            ),
            cue(
                When::Step(2),
                Gerda,
                [
                    "Send the whole crew to one wreck and they share out the others by themselves. Two glass folk are poking about there. Be firm.",
                    "Send hele mandskabet til ét vrag, så deler de selv de andre imellem sig. To glasfolk går og roder derude. Vær bestemt.",
                ],
            ),
            cue(
                When::Step(3),
                Gerda,
                [
                    "Now the big one. Our salt is running out, so we take the house along. Select the Yard and pack it. Yes, all of it.",
                    "Nu kommer det store. Vores salt slipper op, så vi tager huset med. Vælg Skrotpladsen, og pak den sammen. Ja, det hele.",
                ],
            ),
            cue(
                When::Still(3, 40),
                Gerda,
                [
                    "A packed house drives like a cow and breaks like an egg. Send the machines ahead, and unfold it at the mark.",
                    "Et pakket hus kører som en ko og går i stykker som et æg. Send maskinerne i forvejen, og fold det ud ved mærket.",
                ],
            ),
            cue(
                When::Step(4),
                Gerda,
                [
                    "Lovely view. Fresh salt, and that shining hole is a Glow vent. Put a pump on it.",
                    "Dejlig udsigt. Frisk salt, og det lysende hul er en Glødkilde. Sæt en pumpe på den.",
                ],
            ),
            cue(
                When::Step(5),
                Gerda,
                [
                    "Last thing. That Kiln up north makes the people who keep poking me with swords. Take everything that rolls.",
                    "En sidste ting. Glasovnen deroppe mod nord laver dem, der hele tiden prikker til mig med sværd. Tag alt, der kan rulle.",
                ],
            ),
            cue(
                When::FirstLoss,
                Gerda,
                [
                    "Don't cry over it. When a machine falls, the crew climbs out, and the wreck waits a minute. Start it again!",
                    "Ikke græde. Når en maskine falder, kravler mandskabet ud, og vraget venter et minut. Start det igen!",
                ],
            ),
            cue(
                When::Won,
                Gerda,
                [
                    "Look at you. You'll have oil under your nails for life. Welcome aboard!",
                    "Se bare dig. Olie under neglene for livet. Velkommen om bord!",
                ],
            ),
            cue(
                When::Lost,
                Gerda,
                [
                    "Well. Now WE are the wreck. Up you get, we start again.",
                    "Nå. Nu er det OS, der er vraget. Op med dig, vi starter igen.",
                ],
            ),
        ],
        waves: &[
            wave(When::Step(4), Deed::Make(&[("flint", 2)])),
            wave(When::Still(4, 45), attack(60, 48)),
            wave(When::Step(5), Deed::Make(&[("flint", 1), ("gloss", 1)])),
        ],
        hero: None,
        stage: |s| {
            s.bare();
            s.asleep();
            s.goods(ME, 250, 0);
            s.building(ME, "bunkhouse", (20, 42));
            s.building(ME, "crewhall", (10, 39));
            s.troop(ME, &[("rivet", 6), ("torcher", 2)], (22, 47));
            s.goods(FOE, 450, 40);
            s.building(FOE, "heliostat", (55, 12));
            s.building(FOE, "kiln", (57, 19));
            s.troop(FOE, &[("flint", 2)], (47, 47));
        },
    },
    Chapter {
        key: "lesson-brine",
        lesson: true,
        people: People::Brine,
        name: ["Lesson: When the Sea Comes In", "Lektion: Når havet kommer ind"],
        about: [
            "Lay eggs, wait for the tide, hunt on wet ground. With Murmur, who is a whole reef and never quite agrees with itself.",
            "Læg æg, vent på tidevandet, jag på våd jord. Med Mumlen, der er et helt rev og aldrig er helt enig med sig selv.",
        ],
        minutes: 8,
        opening: [
            "We are Murmur. We are many, but we take turns. The dry ones over there think that water is weather. Let us show them it is a friend.",
            "Vi er Mumlen. Vi er mange, men vi skiftes. De tørre derovre tror, at vand er vejr. Lad os vise dem, at det er en ven.",
        ],
        ending: [
            "You waited, and then you were everywhere. We voted: you may stay in the pool. It was almost unanimous.",
            "Du ventede, og så var du overalt. Vi har stemt: Du må gerne blive i dammen. Det var næsten enstemmigt.",
        ],
        level: "m2brine",
        seats: &[seat(People::Brine, 0, None), seat(People::Rig, 1, Some(Skill::Calm))],
        goals: &[
            goal(
                0,
                Want::Stand("reef", 3),
                ["Send 3 Siphons to the salt: they become Reefs", "Send 3 Sugesnegle til saltet: de bliver til Rev"],
            ),
            goal(
                1,
                Want::Hatch(10),
                [
                    "Lay eggs in the Brood Pool. 10 young shall hatch at high tide",
                    "Læg æg i Yngledammen. 10 unger skal klækkes ved højvande",
                ],
            ),
            goal(
                2,
                Want::Stand("tidespire", 1),
                [
                    "Let a Siphon build a Tidespire at the edge of the wet ground",
                    "Lad en Sugesnegl bygge et Tidespir ved kanten af den våde jord",
                ],
            ),
            goal(
                3,
                Want::Slay { much: 4, wet: true },
                ["Fell 4 enemies on wet ground, or in the pan at high tide", "Fæld 4 fjender på våd jord eller på sandbanken ved højvande"],
            ),
            goal(
                4,
                Want::Bring { who: Who::Any, much: 4, at: (62, 14), near: 7 },
                [
                    "Bring 4 to the beach in the north-east, where there is no gate",
                    "Bring 4 til stranden mod nordøst, hvor der ingen port er",
                ],
            ),
            goal(5, Want::Raze(&["crewhall"], 1), ["Bring down the Crew Hall", "Riv Messen ned"]),
        ],
        cues: &[
            cue(
                When::Start,
                Murmur,
                [
                    "The snails first. Send three of them to the salt. They sit down, they become a Reef, they are never bored again.",
                    "Sneglene først. Send tre af dem hen til saltet. De sætter sig, bliver til et Rev og keder sig aldrig mere.",
                ],
            ),
            cue(
                When::Tide(1),
                Murmur,
                [
                    "The sea! Wet ground doubles, we heal, we are quick. Whoever has legs and boots is slow now.",
                    "Havet! Den våde jord bliver dobbelt så stor, vi heler, vi er hurtige. De, der har ben og støvler, er langsomme nu.",
                ],
            ),
            cue(
                When::Step(1),
                Murmur,
                [
                    "Eggs may be laid at any time, but all hatch together when the sea comes in. So lay many while it is out.",
                    "Æg kan lægges når som helst, men alle klækkes på én gang, når havet kommer ind. Så læg mange, mens det er ude.",
                ],
            ),
            cue(
                When::Still(1, 50),
                Murmur,
                [
                    "The clock of the tide is on your screen. An egg that is not ripe waits for the next one. We were all late once.",
                    "Tidevandsuret står på din skærm. Et æg, der ikke er modent, venter til næste gang. Vi har alle været sent på den.",
                ],
            ),
            cue(
                When::Step(2),
                Murmur,
                [
                    "We build only on wet ground. A Tidespire carries it further. The Siphon is used up, but it says it always wanted to be a tower.",
                    "Vi bygger kun på våd jord. Et Tidespir bærer den længere ud. Sneglen bliver brugt op, men den siger, at den altid har villet være et tårn.",
                ],
            ),
            cue(
                When::Step(3),
                Murmur,
                [
                    "Boots. We hear boots on the pan. Do not run to them. Wait here, where the ground is wet, and let them come.",
                    "Støvler. Vi hører støvler på sandbanken. Løb dem ikke i møde. Vent her, hvor jorden er våd, og lad dem komme.",
                ],
            ),
            cue(
                When::Step(4),
                Murmur,
                [
                    "They have a gate. How sweet. Go round by the beach in the north: Nippers and Volteels swim, the others walk over the pan.",
                    "De har en port. Hvor sødt. Gå udenom ad stranden mod nord: Nivere og Strømål svømmer, de andre går over sandbanken.",
                ],
            ),
            cue(
                When::Step(5),
                Murmur,
                [
                    "Behind the gate is their Crew Hall. It smells of soup without fish. Come with the tide, and with everybody.",
                    "Bag porten ligger deres Messe. Den lugter af suppe uden fisk. Kom med tidevandet, og kom alle sammen.",
                ],
            ),
            cue(
                When::FirstLoss,
                Murmur,
                [
                    "One voice less. We will sing its part. Whoever lives long on wet ground grows large, so bring the wounded home.",
                    "Én stemme mindre. Vi synger dens del. Den, der lever længe på våd jord, bliver stor, så hent de sårede hjem.",
                ],
            ),
            cue(
                When::Won,
                Murmur,
                [
                    "Quiet now. Hear it? That is the sea, being pleased with you.",
                    "Stille nu. Hører du det? Det er havet, der er glad for dig.",
                ],
            ),
            cue(
                When::Lost,
                Murmur,
                [
                    "We are out. So is the tide, now and then. It always comes back.",
                    "Vi er ude. Det er tidevandet også en gang imellem. Det kommer altid igen.",
                ],
            ),
        ],
        waves: &[
            wave(When::Step(2), Deed::Make(&[("rivet", 3)])),
            wave(When::Step(3), attack(24, 33)),
            wave(When::Still(3, 5), Deed::Make(&[("rivet", 4)])),
            wave(When::Still(3, 75), attack(24, 33)),
            wave(When::Still(3, 80), Deed::Make(&[("rivet", 4)])),
            wave(When::Still(3, 150), attack(24, 33)),
            wave(When::Still(3, 155), Deed::Make(&[("rivet", 4)])),
            wave(When::Still(3, 230), attack(24, 33)),
        ],
        hero: None,
        stage: |s| {
            s.bare();
            s.asleep();
            s.goods(ME, 300, 0);
            s.building(ME, "broodpool", (19, 35));
            s.building(ME, "kelpbed", (20, 29));
            s.building(ME, "kelpbed", (15, 38));
            s.troop(ME, &[("nipper", 4), ("volt", 1)], (25, 32));
            s.goods(FOE, 700, 0);
            s.building(FOE, "crewhall", (65, 45));
            s.building(FOE, "bunkhouse", (70, 31));
            s.building(FOE, "bunkhouse", (75, 30));
            s.building(FOE, "nailpost", (63, 36));
            s.troop(FOE, &[("rivet", 3)], (66, 38));
        },
    },
    Chapter {
        key: "lesson-vit",
        lesson: true,
        people: People::Vit,
        name: ["Lesson: Red, Yellow, Blue", "Lektion: Rød, gul, blå"],
        about: [
            "Fuse colours, turn the light, step through mirrors. With Keeper Wick, who would like you to wipe your feet first.",
            "Smelt farver sammen, drej lyset, og gå gennem spejle. Med Vogter Væge, der gerne vil have, at du tørrer fødderne først.",
        ],
        minutes: 7,
        opening: [
            "Good evening. I am Wick, and I keep the lamps. We have three colours and one light. Everything else is a matter of arrangement.",
            "Godaften. Jeg er Væge, og jeg passer lamperne. Vi har tre farver og ét lys. Alt andet er et spørgsmål om opstilling.",
        ],
        ending: [
            "Correct in every colour. I have polished a small place for you on the shelf. You need not stand on it.",
            "Korrekt i alle farver. Jeg har pudset en lille plads til dig på hylden. Du behøver ikke at stå på den.",
        ],
        level: "m3vit",
        seats: &[seat(People::Vit, 0, None), seat(People::Brine, 1, Some(Skill::Calm))],
        goals: &[
            goal(0, Want::Fuse(&["pyre"], 1), ["Fuse two red Flints into a Pyre", "Smelt to røde Flinter sammen til et Bål"]),
            goal(
                1,
                Want::Fuse(&["viridian"], 1),
                ["Fuse a yellow Glint and a blue Gloss into a Viridian", "Smelt et gult Glimt og en blå Glans sammen til en Viridian"],
            ),
            goal(2, Want::Focus(Focus::Ward), ["Turn all light to the Ward", "Drej alt lyset hen på Værnet"]),
            goal(
                3,
                Want::Slay { much: 6, wet: false },
                ["Fell 6 of those who come over the ramp", "Fæld 6 af dem, der kommer over rampen"],
            ),
            goal(
                4,
                Want::Bring { who: Who::Any, much: 2, at: (20, 20), near: 9 },
                ["Send 2 through the Mirror to the shelf in the north", "Send 2 gennem Spejlet til hylden mod nord"],
            ),
            goal(5, Want::Focus(Focus::Kiln), ["Turn the light to the Kiln", "Drej lyset hen på Ovnen"]),
            goal(5, Want::Make(&["flint", "glint", "gloss"], 3), ["Make 3 new shards", "Lav 3 nye skår"]),
            goal(6, Want::Focus(Focus::Edge), ["Turn the light to the Edge", "Drej lyset hen på Klingen"]),
            goal(6, Want::Raze(&["broodpool"], 1), ["Bring down the Brood Pool", "Riv Yngledammen ned"]),
        ],
        cues: &[
            cue(
                When::Start,
                Wick,
                [
                    "Select two of the red ones, the Flints, and fuse them. Red and red makes a Pyre. Kindly stand back.",
                    "Vælg to af de røde, Flinterne, og smelt dem sammen. Rød og rød giver et Bål. Træd venligst et skridt tilbage.",
                ],
            ),
            cue(
                When::Step(1),
                Wick,
                [
                    "Tidy. Now yellow and blue. That is green, a Viridian: her light mends friends and slows the ill-mannered.",
                    "Nydeligt. Nu gul og blå. Det giver grøn, en Viridian: Hendes lys heler venner og sinker de uopdragne.",
                ],
            ),
            cue(
                When::Step(2),
                Wick,
                [
                    "We have one light and three uses for it. Somebody wet is coming. Turn it to the Ward, and our shields return at once.",
                    "Vi har ét lys og tre ting at bruge det til. Der kommer nogen, der er våde. Drej det hen på Værnet, så vender skjoldene straks tilbage.",
                ],
            ),
            cue(
                When::Step(3),
                Wick,
                [
                    "Here they come. Keep together inside the green light. What breaks, breaks into a smaller piece, and can be fused again.",
                    "Nu kommer de. Bliv sammen i det grønne lys. Det, der går i stykker, bliver til et mindre stykke og kan smeltes om.",
                ],
            ),
            cue(
                When::Step(4),
                Wick,
                [
                    "No path leads to the shelf in the north. We do not need one. Send two into the Mirror at home; they come out of the other.",
                    "Ingen sti fører op på hylden mod nord. Den har vi ikke brug for. Send to ind i Spejlet herhjemme, så kommer de ud af det andet.",
                ],
            ),
            cue(
                When::Still(4, 45),
                Wick,
                [
                    "Select them, choose the mirror step, and point at the Mirror on the shelf. Mind the frame.",
                    "Vælg dem, tag spejlskridtet, og peg på Spejlet på hylden. Pas på rammen.",
                ],
            ),
            cue(
                When::Step(5),
                Wick,
                [
                    "A quiet moment is a moment for work. Turn the light to the Kiln and everything is made a third faster.",
                    "Et stille øjeblik er et øjeblik til arbejde. Drej lyset hen på Ovnen, så bliver alt lavet en tredjedel hurtigere.",
                ],
            ),
            cue(
                When::Step(6),
                Wick,
                [
                    "And now the Edge: a quarter more damage. Their pool is in the north-east. Fuse first, then walk. Never the other way round.",
                    "Og nu Klingen: en fjerdedel mere skade. Deres dam ligger mod nordøst. Smelt først, gå bagefter. Aldrig omvendt.",
                ],
            ),
            cue(
                When::FirstLoss,
                Wick,
                ["Please do not step on the pieces. We need those.", "Træd venligst ikke på skårene. Dem skal vi bruge."],
            ),
            cue(
                When::Won,
                Wick,
                [
                    "Splendid. I would clap, but one has to be careful with that.",
                    "Fremragende. Jeg ville klappe, men det skal man være forsigtig med.",
                ],
            ),
            cue(
                When::Lost,
                Wick,
                [
                    "Oh dear. Somebody fetch a broom. And then the glue. Again, please.",
                    "Uha. Er der nogen, der henter en kost? Og så limen. En gang til, tak.",
                ],
            ),
        ],
        waves: &[
            wave(When::Step(1), Deed::Make(&[("nipper", 2)])),
            wave(When::Step(3), attack(25, 55)),
            wave(When::Still(3, 5), Deed::Make(&[("nipper", 3), ("snapper", 1)])),
            wave(When::Still(3, 80), attack(25, 55)),
            wave(When::Still(3, 85), Deed::Make(&[("nipper", 4)])),
            wave(When::Still(3, 165), attack(25, 55)),
        ],
        hero: None,
        stage: |s| {
            s.bare();
            s.asleep();
            s.goods(ME, 300, 60);
            s.vitrine_home();
            s.troop(ME, &[("gloss", 3), ("flint", 3), ("glint", 3)], (26, 55));
            s.goods(FOE, 700, 0);
            s.building(FOE, "broodpool", (52, 20));
            s.building(FOE, "kelpbed", (61, 20));
            s.building(FOE, "kelpbed", (57, 21));
            s.troop(FOE, &[("nipper", 4)], (47, 23));
        },
    },
];
