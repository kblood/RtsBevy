# Balance

The numbers live in `crates/sg-rules/src/rig.rs`, `brine.rs`, `vit.rs`, `upgrades.rs`, `abilities.rs`; this page says why. The tables below are printed by

    cargo test -p sg-rules --offline table -- --ignored --nocapture

Copy them here when you have changed something that matters. The tests hold the promises: who comes when (`tests/opening.rs`), who beats whom (`tests/duel.rs`).

## Rules of thumb
- 1 room is about 50 to 60 salt of army. A fight of equal price lasts 10 to 20 seconds: time enough to do something clever.
- **Bodies.** The Rigfolk are mostly Hard, with four Soft crew. The Brine are mostly Soft. The Vitrine have Soft shards and Hard pairs. Giants are Huge.
  A weapon has at most one bonus, so what somebody is good against can be said in one sentence, and the tooltip says it.
- **Armour** is taken off each hit, so it stops many small hits (Rivet, Nipper) and hardly notices one large one (Lookout, Sunlance, Angler).
  Every hit does at least 1.
- **Glow** is not worth the same to all. One vent brings the Rigfolk about 200 a minute with three Mules, the Vitrine 92 with one Gleaner, the
  Brine 74 with nobody. So the same sort of thing costs the Brine and the Vitrine about half as much Glow. Whoever changes `sg-harvest` changes this.
- **The Vitrine** pay for shards only. A pair is worth its two shards and a bit more, because the health is in one body and it leaves a shard behind.
  An Aurora is the cheapest giant and the weakest, and needs the dearest building.
- **The Brine** look a little weak in the tables: the tables know no wet ground, no healing at high tide and no Elders (+80 % health, +45 % damage).
  Their buildings cost 50 less because each one uses up a Siphon.
- **The Rigfolk** look a little dear: the tables know neither the crew that climbs out nor the wreck that starts again.
- **Flyers** are weak for their price against whoever can shoot up, and nobody can shoot up with everything.
- **Siege** (Piledriver 12 tiles, Nautilus 10, Sunlance 8.5) stands at least 2 tiles further off than any tower shoots (6 to 6.5). The Piledriver is nothing
  without legs down, and nothing nearer than 3 tiles.

## Who comes when
Straight for it, without any other fighter, from 5 workers and 50 salt; with a real army beside it, one to two minutes later.

| | Rigfolk | Brine | Vitrine |
|---|---|---|---|
| First fighter | Rivet 1:18 | Nipper 1:00, if nothing goes wrong; the next tide is at 1:50 | Flint 1:13 |
| Siege | Piledriver 4:29 | Nautilus 4:00 | Sunlance 3:02 |
| Flyer | Gull 4:10 | Puffer 4:00 | Flare 3:02 |
| Giant | Old Bertha 7:09 | Leviathan 6:25 | Aurora 4:26, Rose Window 5:51 |

## Tech
```
Rigfolk   Yard - Crew Hall (Rivet, Torcher) -+- Garage (Skipjack, Dozer, Boxcar) -+- Slipway (Piledriver, Kettle; Old Bertha: Foundry + Signal Wagon)
                                             |                                    +- Air Mast (Gull; Dredger: Foundry)
                                             +- Foundry (upgrades; Lookout, Hoist) +- Signal Wagon (Bosun) +- Nailpost
Brine     Wellspring - Brood Pool (Nipper, Snapper, Urchin) -+- Grotto (Volteel, Courser, Bulwark; Angler: Altar) -+- Abyss (Nautilus; Inkweaver: Altar)
                                                             |                                                     +- Drift Nest (Puffer, Manta, Lantern)
                                                             +- Moon Altar (upgrades)  +- Stinger                  Leviathan: Abyss + Altar + Drift Nest
Vitrine   Great Lens - Kiln (Flint, Glint, Gloss) -+- Crucible (Pyre, Bastion, Viridian, Amaranth; upgrades) - Atelier (Facet, Kaleido; Sunlance, Flare)
                                                   +- Oculus                                                 - Basilica (Rose Window, Aurora)
```
Hidden ones never come before an answer to them can stand: Signal Wagon, Stinger and Oculus need only the first army building.

## The net of counters
| | Beats | Fears |
|---|---|---|
| **Rivet** | Glint, Volteel, Puffer: cheap and shoots at everything | Nipper swarms, Urchin, Bulwark, Pyre |
| **Torcher** | everything Soft and near: Nipper, Snapper, Flint | Bulwark, Pyre, flyers |
| **Lookout** | everything Hard: Bulwark, Courser, Bastion, Sunlance | whoever reaches her: Nipper, Urchin, Flint |
| **Skipjack** | workers, Volteel, Glint | Bulwark, Gloss, Snapper |
| **Dozer** | Nipper, Courser, Gloss; stands in front of the others | Snapper, Glint, flyers |
| **Hoist** | one dear unit in the back row, once a minute | an honest fight |
| **Piledriver** | buildings, groups that stand still | Courser, Amaranth, everything near |
| **Kettle** | every flyer | everything on the ground |
| **Gull** | lonely siege, whoever cannot shoot up | Snapper, Volteel, Glint |
| **Dredger** | buildings, crowds, whoever cannot shoot up | every flyer that fights, Snapper, Glint |
| **Old Bertha** | Leviathan, groups | Angler, Sunlance, flyers |
| **Nipper** | Rivet, Lookout, Glint, Gloss | Torcher, Pyre, Dozer |
| **Snapper** | everything Hard and slow: Dozer, Gloss, Sunlance; flyers | Torcher, Flint, Lookout |
| **Urchin** | crowds of Soft ones: Rivet, Flint, Glint | Pyre, Bastion, a single brave Rivet in front |
| **Volteel** | groups, Gull, Kettle | Torcher, Skipjack, Flint |
| **Courser** | archers, siege, casters: it leaps to the back row | Dozer, Lookout, Pyre |
| **Bulwark** | Rivet, Torcher, Skipjack, Flint | Lookout, flyers, being walked past |
| **Angler** | Old Bertha, Aurora, anything dear, once | detectors, Pyre, flyers |
| **Inkweaver** | makes long arms short: Lookout, Glint, Piledriver | an honest fight |
| **Nautilus** | towers, buildings, Rivets that stand still | Dozer, Flint, flyers |
| **Puffer** | those who cannot shoot up; the cloud also flyers | Rivet, Kettle, Glint |
| **Manta** | those who cannot shoot up, other Soft flyers | Kettle, Gull, Aurora |
| **Leviathan** | groups; swallows one dear enemy that is not Huge | Sunlance, Old Bertha, flyers |
| **Flint** | Rivet, Lookout, Snapper, Volteel: Soft shooters once it is near | Torcher, Urchin, Bulwark |
| **Glint** | Hard ones and flyers: Dozer, Gull, Dredger | Nipper, Skipjack, Rivet |
| **Gloss** | Skipjack, Courser; whoever is slowed cannot flee | Torcher, Snapper, Lookout |
| **Pyre** | swarms: Nipper, Rivet, Urchin, Courser | flyers, distance; the Bulwark holds it up |
| **Sunlance** | giants, whole columns in a line | Lookout, Snapper, everything quick |
| **Bastion** | Rivet, Torcher, Nipper; and all shots while open | Lookout, Dozer, Bulwark: walk in and hit |
| **Flare** | workers, whoever cannot shoot up | Kettle, Volteel, towers |
| **Viridian** | nobody, but its friends beat everybody | everybody |
| **Amaranth** | lonely siege, workers, casters | detectors, Rivet groups, Angler |
| **Aurora** | crowds of shooters and swarms | Angler, Old Bertha, many small targets far apart |
| **Rose Window** | the ground, small flyers | Kettle, Snapper, Lookout |

## Upgrades
Seven for each people: damage (+17 % a level) and armour (+1 a level) for ground and air, three levels, each further level half as dear again; and three with
a character of their own.

| Rigfolk (Foundry) | Brine (Moon Altar) | Vitrine (Crucible) |
|---|---|---|
| Longer Cables: the Hook reaches 10 tiles instead of 7 | Deeper Tides: high tide 30 s instead of 20, for everybody | Thicker Lead Lines: a shard keeps 70 % instead of 40 % |
| Greased Hinges: buildings fold in half the time | Deeper Springs: wet ground 2 tiles further | Quick Shutters: Focus changes in 1 s instead of 4 |
| Taller Tower: Piledriver +1.5 tiles | Sideways Is Faster: Nipper +15 % speed | Wider Rings: Glint +1 tile |

## Tables
Damage a second is before armour; in brackets against the body named. Reach and speed in tiles (2 m). Price and room of fused ones are those of their shards.
The speed of a building is that of its wagon. An Urchin strikes only once.

### Rigfolk
| | Salt / Glow | Room | Time | Body | Health | Armour | Damage a second, reach | Speed | Needs |
|---|---|---|---|---|---|---|---|---|---|
| Mule | 50 / 0 | 1 | 12 s | Hard | 60 | 0 | 5.0, 0.3 tiles, ground | 2.8 |  |
| Rivet | 50 / 0 | 1 | 14 s | Soft | 55 | 0 | 8.5, 4.0 tiles, both | 2.3 |  |
| Torcher | 50 / 20 | 1 | 16 s | Soft | 75 | 1 | 10.0 (17.7 Soft), 1.7 tiles, ground splash | 2.4 |  |
| Lookout | 75 / 30 | 2 | 22 s | Soft | 55 | 0 | 13.0 (23.4 Hard), 8.0 tiles, both | 2.2 | Foundry |
| Skipjack | 75 / 0 | 2 | 18 s | Hard | 85 | 0 | 7.7 (14.4 Soft), 3.5 tiles, ground | 4.8 |  |
| Dozer | 150 / 25 | 3 | 28 s | Hard | 260 | 3 | 14.2 (22.8 Hard), 0.4 tiles, ground splash | 2.2 |  |
| Hoist | 100 / 60 | 2 | 24 s | Hard | 200 | 1 | 11.2, 0.8 tiles, ground splash | 2.6 | Foundry |
| Piledriver | 150 / 100 | 3 | 40 s | Hard | 150 | 1 | 14.6 (30.0 Building), 12.0 tiles, ground splash set | 2.1 |  |
| Boxcar | 100 / 25 | 2 | 24 s | Hard | 210 | 2 | - | 3.3 |  |
| Kettle | 125 / 50 | 3 | 28 s | Hard | 230 | 2 | 15.4, 6.5 tiles, air splash<br>6.8, 0.3 tiles, ground | 2.3 |  |
| Gull | 90 / 40 | 2 | 22 s | Hard | 105 | 0 | 10.0 (15.0 Soft), 3.5 tiles, both | 4.5 |  |
| Dredger | 200 / 125 | 4 | 38 s | Hard | 280 | 2 | 17.6 (32.9 Building), 0.3 tiles, ground splash | 2.0 | Foundry |
| Bosun | 100 / 75 | 2 | 28 s | Soft | 110 | 1 | 5.3, 2.5 tiles, ground | 2.4 | Signal Wagon |
| Old Bertha | 450 / 325 | 8 | 110 s | Huge | 760 | 4 | 17.8 (32.1 Huge), 8.0 tiles, ground splash<br>15.0, 5.0 tiles, ground<br>15.0, 5.0 tiles, ground | 1.6 | Foundry, Signal Wagon |
| Yard | 400 / 0 | 0 | 70 s | 4x4 | 1500 | 2 | - | 0.9 |  |
| Bunkhouse | 100 / 0 | 0 | 20 s | 2x2 | 400 | 1 | - | 1.5 |  |
| Crew Hall | 150 / 0 | 0 | 32 s | 3x3 | 900 | 1 | - | 1.3 |  |
| Garage | 175 / 50 | 0 | 48 s | 3x3 | 1000 | 1 | - | 1.3 | Crew Hall |
| Glow Pump | 75 / 0 | 0 | 20 s | 2x2 | 450 | 1 | - | 1.4 |  |
| Nailpost | 100 / 0 | 0 | 20 s | 1x1 | 300 | 1 | 16.0, 6.5 tiles, both | 1.8 | Crew Hall |
| Foundry | 150 / 25 | 0 | 40 s | 3x3 | 850 | 1 | - | 1.2 | Crew Hall |
| Slipway | 200 / 125 | 0 | 62 s | 3x4 | 1100 | 1 | - | 1.1 | Garage |
| Air Mast | 175 / 100 | 0 | 60 s | 3x3 | 850 | 1 | - | 1.2 | Garage |
| Signal Wagon | 125 / 50 | 0 | 32 s | 2x2 | 450 | 1 | - | 1.6 | Crew Hall |

### Brine
| | Salt / Glow | Room | Time | Body | Health | Armour | Damage a second, reach | Speed | Needs |
|---|---|---|---|---|---|---|---|---|---|
| Siphon | 50 / 0 | 1 | 12 s | Soft | 45 | 0 | 4.0, 2.0 tiles, ground | 2.6 |  |
| Nipper | 25 / 0 each | 1 | 10 s | Soft | 32 | 0 | 6.3, 0.2 tiles, ground | 3.5 |  |
| Snapper | 75 / 0 | 2 | 18 s | Soft | 88 | 0 | 9.0 (15.4 Hard), 4.5 tiles, both | 2.5 |  |
| Urchin | 50 / 15 | 1 | 14 s | Soft | 60 | 1 | 35.0 (55.0 Soft), 0.3 tiles, ground splash | 3.6 |  |
| Volteel | 100 / 25 | 2 | 22 s | Soft | 115 | 0 | 10.8, 4.2 tiles, both jumps | 3.2 |  |
| Courser | 100 / 15 | 2 | 22 s | Hard | 135 | 1 | 12.7 (20.9 Soft), 0.3 tiles, ground | 4.2 |  |
| Bulwark | 125 / 15 | 3 | 28 s | Hard | 310 | 2 | 11.4, 0.5 tiles, ground splash<br>6.2, 0.3 tiles, ground set | 2.0 |  |
| Angler | 75 / 35 | 2 | 24 s | Soft | 140 | 1 | 22.2 (38.8 Huge), 1.0 tiles, ground set<br>13.6, 0.3 tiles, ground | 2.6 | Moon Altar |
| Inkweaver | 100 / 65 | 3 | 30 s | Soft | 150 | 1 | 13.6, 1.4 tiles, ground | 2.3 | Moon Altar |
| Nautilus | 150 / 55 | 3 | 32 s | Hard | 145 | 1 | 10.0 (22.6 Building), 10.0 tiles, ground splash | 1.8 |  |
| Puffer | 75 / 25 | 2 | 22 s | Soft | 115 | 0 | 6.6, 3.0 tiles, ground | 2.9 |  |
| Manta | 125 / 30 | 3 | 26 s | Soft | 130 | 0 | 14.5 (20.9 Soft), 1.5 tiles, both splash | 4.5 |  |
| Lantern | 100 / 35 | 2 | 26 s | Soft | 155 | 0 | - | 3.0 |  |
| Leviathan | 400 / 240 | 8 | 110 s | Huge | 820 | 3 | 24.2, 0.9 tiles, ground splash | 1.8 | Moon Altar, Drift Nest |
| Wellspring | 350 / 0 | 0 | 70 s | 4x4 | 1400 | 1 | - | - |  |
| Kelp Bed | 75 / 0 | 0 | 18 s | 2x2 | 350 | 0 | - | - |  |
| Reef | 0 / 0 | 0 | 8 s | 1x1 | 180 | 0 | - | - |  |
| Brood Pool | 100 / 0 | 0 | 26 s | 3x3 | 750 | 0 | - | - |  |
| Grotto | 125 / 30 | 0 | 46 s | 3x3 | 900 | 1 | - | - | Brood Pool |
| Abyss | 150 / 75 | 0 | 60 s | 3x3 | 900 | 1 | - | - | Grotto |
| Drift Nest | 125 / 60 | 0 | 56 s | 3x3 | 700 | 0 | - | - | Grotto |
| Vent Bloom | 50 / 0 | 0 | 18 s | 2x2 | 400 | 0 | - | - |  |
| Tidespire | 40 / 0 | 0 | 16 s | 1x1 | 240 | 0 | - | - |  |
| Stinger | 60 / 0 | 0 | 20 s | 1x1 | 270 | 1 | 13.6, 6.0 tiles, both | - | Brood Pool |
| Moon Altar | 100 / 30 | 0 | 40 s | 3x3 | 700 | 0 | - | - | Brood Pool |

### Vitrine
| | Salt / Glow | Room | Time | Body | Health | Armour | Damage a second, reach | Speed | Needs |
|---|---|---|---|---|---|---|---|---|---|
| Gleaner | 50 / 0 | 1 | 12 s | Soft | 30 + 20 | 0 | 4.5, 2.2 tiles, ground | 2.8 |  |
| Flint | 75 / 0 | 2 | 20 s | Soft | 60 + 32 | 0 | 12.6 (16.8 Soft), 0.3 tiles, ground | 3.2 |  |
| Glint | 75 / 15 | 2 | 20 s | Soft | 42 + 32 | 0 | 10.0 (19.1 Hard), 5.5 tiles, both | 2.7 |  |
| Gloss | 75 / 15 | 2 | 20 s | Hard | 90 + 65 | 2 | 8.1, 0.4 tiles, ground | 2.5 |  |
| Pyre | 150 / 0 | 4 | fused | Hard | 160 + 72 | 1 | 11.2 (16.8 Soft), 0.5 tiles, ground splash | 2.6 | Crucible |
| Sunlance | 150 / 30 | 4 | fused | Hard | 95 + 65 | 0 | 12.8 (25.0 Huge), 8.5 tiles, ground line | 2.2 | Crucible, Atelier |
| Bastion | 150 / 30 | 4 | fused | Hard | 190 + 140 | 3 | 8.6, 0.9 tiles, ground splash<br>5.2, 1.2 tiles, ground splash set | 2.0 | Crucible |
| Flare | 150 / 15 | 4 | fused | Soft | 85 + 45 | 0 | 13.5 (20.0 Soft), 1.2 tiles, both splash | 4.5 | Crucible, Atelier |
| Viridian | 150 / 30 | 4 | fused | Soft | 110 + 65 | 0 | 9.0, 4.5 tiles, ground | 2.7 | Crucible |
| Amaranth | 150 / 15 | 4 | fused | Soft | 90 + 50 | 0 | 21.8 (36.3 Soft), 0.3 tiles, ground | 3.5 | Crucible |
| Aurora | 225 / 30 | 6 | fused | Huge | 235 + 130 | 2 | 15.3, 6.0 tiles, both line | 2.2 | Crucible, Basilica |
| Facet | 40 / 10 | 1 | 16 s | Soft | 28 + 22 | 0 | 5.4, 3.5 tiles, ground | 4.6 |  |
| Kaleido | 75 / 55 | 2 | 28 s | Soft | 70 + 60 | 0 | 9.1, 5.5 tiles, ground | 2.5 |  |
| Rose Window | 375 / 230 | 8 | 110 s | Huge | 370 + 220 | 2 | 23.3, 5.5 tiles, both splash jumps | 1.7 |  |
| Great Lens | 400 / 0 | 0 | 70 s | 4x4 | 850 + 550 | 1 | - | - |  |
| Heliostat | 100 / 0 | 0 | 18 s | 2x2 | 220 + 180 | 0 | - | - |  |
| Kiln | 150 / 0 | 0 | 40 s | 3x3 | 500 + 350 | 1 | - | - |  |
| Mirror | 75 / 0 | 0 | 14 s | 1x1 | 160 + 140 | 0 | - | - |  |
| Still | 75 / 0 | 0 | 20 s | 2x2 | 260 + 200 | 0 | - | - |  |
| Oculus | 125 / 0 | 0 | 22 s | 1x1 | 140 + 140 | 1 | 16.3, 6.5 tiles, both | - | Kiln |
| Crucible | 150 / 45 | 0 | 52 s | 3x3 | 550 + 350 | 1 | - | - | Kiln |
| Atelier | 150 / 60 | 0 | 56 s | 3x3 | 500 + 330 | 1 | - | - | Crucible |
| Basilica | 275 / 180 | 0 | 110 s | 4x4 | 750 + 550 | 1 | - | - | Crucible, Atelier |

## Paper fights
Two groups of the same price (900) meet on an open field: what the winner has left, in percent; negative when the column wins. No abilities, tide, wet ground,
shells, leaps, domes, retreats or wrecks. Whoever cannot shoot up loses to every flyer, so read those columns with that in mind.

```
           nipper snappe urchin   volt course bulwar angler inkwea nautil puffer  manta leviat   mean
     rivet    -39     37    -46     42     39    -61     42     92    -59     79    -22    -48      4
   torcher     89     64    -11     52     48    -40     36     94      6   -100   -100    -45      7
   lookout    -80    -57    -45    -22     47     36    -39     84     12     37    -23     -1     -4
  skipjack    -24    -41      0     51     18    -61     33     92     19   -100   -100    -56    -14
     dozer     60    -50     27      1     59    -18    -39     76     71   -100   -100      9      0
     hoist     13    -59      7    -47    -12    -61    -71     70     59   -100   -100    -41    -28
piledriver    -11     15     15     12    -55    -65    -16      0     49   -100   -100    -70    -27
    kettle    -86    -91     17    -78    -60    -83    -87     40     66     80     65    -61    -23
      gull    100    -78    100    -44    100    100    100    100    100    100     18    100     66
   dredger    100    -71    100    -28    100    100    100    100    100      0   -100    100     50
  landship     77     48     55     75     52     14    -79     82     48   -100   -100     61     19
      mean     18    -25     19      1     30    -12     -1     75     42    -27    -60     -4

            flint  glint  gloss   pyre sunlan bastio  flare viridi amaran aurora rosewi   mean
     rivet    -36     66     45    -74     41    -67    -26     83     69    -50    -31      1
   torcher     69     68     58    -63     18    -43   -100     86     81    -64   -100      0
   lookout    -61    -19     78    -46     62     44    -34     64    -17    -43    -14      1
  skipjack     26     49    -31    -71     25    -66   -100     87     85    -46   -100    -12
     dozer      6    -13     61     -2     39     38   -100     74     53    -11   -100      4
     hoist    -40    -52    -21    -57     30    -29   -100     56     -9    -57   -100    -34
piledriver    -48     42    -41    -58     43    -65   -100     64    -48    -24   -100    -30
    kettle    -83    -81    -73    -82    -38    -69     66     13    -50    -70     33    -39
      gull    100    -58    100    100    100    100      3    100    100    -57    -51     48
   dredger    100    -84    100    100    100    100   -100    100    100    -57   -100     32
  landship     41     45     58     16    -68     50   -100     80     57     20   -100      9
      mean      6     -3     30    -21     32      0    -62     73     38    -41    -69

            flint  glint  gloss   pyre sunlan bastio  flare viridi amaran aurora rosewi   mean
    nipper    -27     70     66    -91    -72    -76   -100     86     72    -87   -100    -23
   snapper    -49     61     70    -49     59     25      3     81     66     -1     12     25
    urchin     37     36    -14    -34     -2    -43   -100     25     50    -39   -100    -16
      volt    -46     47      7    -53     37    -15     33     73     19     -7    -42      4
   courser    -39      6    -37    -70     14    -45   -100     75     60    -44   -100    -25
   bulwark     41     30     56      8     64     41   -100     81     67      3   -100     17
    angler    -26     65     57    -39     55     14   -100     80     77     72   -100     14
 inkweaver    -89    -74    -79    -90    -69    -77   -100    -46    -78    -75   -100    -79
  nautilus    -64    -29    -61    -71     -6    -77   -100     33    -65    -50   -100    -53
    puffer    100    -19    100    100    100    100   -100    100    100    -59   -100     38
     manta    100     46    100    100    100    100     -1    100    100    -62    -35     58
 leviathan     25     40     36     -8    -46     23   -100     55     12    -24   -100     -7
      mean     -3     23     25    -24     19     -2    -72     61     40    -31    -80
```
