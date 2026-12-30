# Multiplayer: the plan

Status 2026-12-29: **a plan; nothing of the net is built.** On main since 2026-12-30, the part of step 0 and 1 that needs no net: the six faults are mended (see [Step 0](#step-0-on-lanemp-faults-2026-12-29)), and three causes of the uneven corners (see [Fair between corners](#fair-between-corners-and-peoples)). The net waits for DungeonBevy's first game between two machines. The owner said yes to building it on the same day (see the end). Numbers marked *measured* come from trials on that day (`trial/net`), the others are estimates
and say so. Written after reading the shared games of our neighbours DungeonBevy, OpenCityBevy and Mare Nox.

## In short
- **Every machine plays the whole war; only orders travel.** The host puts the orders of all people in one row and sends the row to everybody. Machines that
  carry out the same orders in the same ticks have the same war. *Measured*: Windows, Linux and WebAssembly agree to the last bit.
- **We do not write the net ourselves.** DungeonBevy's crate `ug-net` does just this, is on its `main` and has passed its tests. We take its engine out
  into a crate of its own that knows neither dungeon nor war.
- **Two to four people, every mix of people and computers**: one against one, two against two computers, two against two, everybody for themselves. The rules know teams
  already, so these are choices in the room and not different kinds of game.
- **How to reach each other:** straight to the host (same house, an opened port, or a private network like Tailscale), and later through the small relay that Mare Nox
  plans for our web server, so that nobody has to open anything.
- Alone, nothing changes: no waiting, no port, the same clock.

## What we know already

| | *Measured* 2026-12-29 |
|---|---|
| Same war on every machine | 60 of 60 checksums over the whole save are equal, from 20 whole wars: Windows against Linux (12), Windows against WebAssembly (8) |
| Only orders sent | 6 wars on two worlds with 100 to 250 ms between them: equal in every second |
| Orders | 100 to 3200 in a war of 6 to 20 min, 4 to 14 bytes each, 321 bytes in the worst tick (`postcard`) |
| The whole war, packed | 13 to 67 KB of JSON (as saved today), 5 to 35 KB as `postcard`. So somebody who comes back needs a moment, not a download |
| Loading a war / full checksum / playing again from orders | 13 to 400 ms / 5 to 11 ms / 260 to 4900 ticks a second (on a busy PC) |
| Nonsense as orders | 388 000 random orders in 3 maps of 10 min: no panic, no difference between two worlds, no difference after saving and loading |
| The computer takes over a person's side in the middle | works: at once it builds, makes units and fights, and gives the side back |
| Length of a war between equal computers | Rigfolk and Brine about 13 min, Vitrine about 20; 9 of 60 Vitrine wars were still open after 30 |

## Step 0 on `lane/mp-faults` (2026-12-29)
Each fault is mended in its own commit, with a test that fails before it (the `What::Computer` test does not compile before the variant exists).
Then 405 wars were played on the code before and after: 15 maps × 3 sets of peoples (rig+brine, brine+vit, vit+rig) × 9 seeds, a scripted person in the first seat and an even computer in the rest, 20 min cap, `match --brief --threads 2`. The first request asked for 400; the grid gives 405. *Measured*:

| | *Measured* 2026-12-29 |
|---|---|
| 405 wars, checksum and outcome, before (`71ce31c`) against after (`392bcfa`) | **405 of 405 equal** |
| Wars that the checks call BROKEN | 4 (buffet ×2, elbow, fourtides), the same lines in both runs: units that stand still, not one of the six; open |

| Fault | Commit | How it is mended |
|---|---|---|
| 1. A building named twice pays twice | `489d794` | `World::own` counts each unit once (a test pays one teardown for a site named twice) |
| 2. Who is out gives orders | `004acdc` | one intake after `begin` drops the orders of players who are out, for every lane |
| 3. A rally point on a foe | `68e0493` | new units get `Attack` on the foe, as the fight lane does it (in sight, or to where it was seen); before they walked to where the foe stood |
| 4. All out in one tick | `1341ee6` | `DRAW` (`u8::MAX`) in `World::over` and `Event::Over`; the page, the match program and the story read it; old saves load |
| 5. Orders without limit | `843b570` | at intake: the first 400 distinct units of each order; queued orders more than 60 s ahead are dropped |
| 6. `What::Computer { on }` | `392bcfa` | a side goes to the computer (skill Even) or back; its mind starts empty; save and replay carry it; the scripted person says nothing for it |

None of the 405 checksums changed, so in these wars no mended fault changed the outcome. The tests are what show each fault and its repair.
Not done in step 0: the engine of `ug-net` is not lifted into its own crate, the two uneven tables (corners and peoples) are not counted again, the stuck units are not looked at, and the sixth item of the faults list below (single slow ticks) is open.

*Checked again 2026-12-30 (a second reader, not the author):* the 16 test binaries of the engine-free crates pass and clippy is clean on them; GitHub run 52631326065 on `9b67036` is green (`cargo check --workspace`, `cargo sim-test`). Two of the 405 wars were played again with the release `match` of the lane: arena seed 1 and buffet seed 1 (a BROKEN one) give the checksums of the table. With the call of `intake` taken out of `step_with`, `who_is_out_gives_no_orders_at_all` fails ("Stop is not heard"). The other 403 wars were not played again. `rustfmt --check` is not clean on the lane's files, and not on `main` either (dozens of files, the same struct-variant style as the new `What::Computer` line), so that part of the rule is not met by this lane.

## What we learned from the others

| From | We take | We leave |
|---|---|---|
| **DungeonBevy** (`ug-net`, same way of playing as here) | nearly everything: the row of orders, the reserve, checksums, sending the world, the room, UDP of our own, its tests with bad lines | its rooms name dungeons; that part becomes ours |
| **OpenCityBevy** (co-op, another kind of game) | the agreement in one commit before the lanes; hello and refusal in plain words; "port in use" said plainly; last words go out before the goodbye (a fault they had to mend); links inside one program for tests | Lightyear (about 230 more packages, for bytes that we can carry ourselves), puppets, things that change owners |
| **Mare Nox** (`docs/MULTIPLAYER.md` there) | the relay with room codes; marks at once for orders that are still on their way; the list of what a stranger could send | its engine: it is C89 for old machines, waits for *every* player's word in every step and cannot send a world. Ours can |

`ug-net` came out of its tests on GitHub like this (run 52565451644): eight shared games, among them 250 ms with 100 ms of unevenness and 10 % loss, one who
falls out and returns, one who comes late, and one whose world was spoiled on purpose. All ended with equal checksums. It has not yet carried a game between two real
machines with people at them; DungeonBevy does that first, and we begin after it.

## How an order comes about
1. A click makes a `Command`. In a shared war `Game::command` hands `units` and `what` to the table instead of the queue, and the picture answers at once (see below).
2. A guest sends it to the host. **The host sets `by` from the line it came in on**, never from what the message says.
3. Every **turn** (2 ticks, 100 ms) the host closes a bundle: the number of the turn and all orders that have arrived, in one order for everybody. An empty bundle is sent, too:
   it says "go on".
4. Everybody, the host too, runs the two ticks when the bundle is there and puts its orders into `World::queue` only then: the queue is part of the save and of the checksum,
   and `World::begin` runs whatever is due in the sequence it was put in.
5. Guests keep a small reserve of bundles, more when the line is uneven, and play a little slower or faster to hold it.

A late order goes into a later bundle, so an uneven line does not hold up the others. Only when somebody stays more than 3 s behind does the host stop and wait, and the screen says
for whom; after 20 s of that the computer takes their side over until they have caught up. (Times and numbers of this page are `ug-net`'s, unless they are marked *new*.)

### How long an order waits

*Worked out* from the way there and back, turns of 100 ms and the smallest reserve; to be measured in step 2.

| | Straight | Through the relay |
|---|---|---|
| The host's own | 50 ms | 50 ms |
| Guest in the same town | 130 ms | 150 ms |
| Guest in the same country | 155 ms | 195 ms |
| Guest elsewhere in Europe | 200 ms | 280 ms |
| Uneven wireless line | 270 ms | 350 ms |
| Across an ocean | 305 to 400 ms | 465 to 640 ms |

DungeonBevy *measured* 96 to 165 ms in the middle on ordinary lines and 726 ms on the very bad one.

**Fair between people:** the host would be 100 ms ahead of everybody else. So when people of different teams play against each other, the host's own orders are held back as long
as the slowest guest's usually take, 200 ms at most (*new*). Against computers only, they are not.

### The picture answers at once
We expect that up to 300 ms can be borne in a war of this pace *if one sees that the click was heard*; people try it in step 2. Already at once today: the ring on the ground, the voice, refusals.
Missing, all drawn from the table's list of orders on their way (`under_way`), without a change to the rules:

| | Today | Then |
|---|---|---|
| A house is placed | its ghost is gone until the worker begins | a pale ghost stays; the same place cannot be chosen twice |
| Orders put in a row with Shift | the way shows when the order runs | shows at once, paler |
| Making and learning | the button stays as it was | the picture in the queue is there at once, paler, and the price is taken off the shown goods |
| "The building with the shortest queue" | chosen when the order runs | chosen at the click, so that five quick clicks spread as one sees them |
| An ability with an aim | the ring is gone | stays until the order runs |

## The words between machines
From `ug-net` as they are: `Hello` (protocol, program, checksum of the rules, name, pass), `Admit`, `Refuse` with a reason, `Room`, `Orders`, `Bundles`, `Print`, `Lost`,
`World` in parts, `Wish`, `Bye`. `Hello` and `Refuse` never change their form, so that an old program can still read why it was refused.

- **At the door**: the same protocol, the same source and the same checksum of the rules. For the source, `build.rs` shall put the git tree of `crates/`, the version of the compiler and the
  profile into the program, together with the day of the build; DungeonBevy's does the first. Today ours only gives the icon, the version number is 0.1.0 in every build, and the
  stamp of our replays covers the rules but not the code. "Unknown" and a tree with changes that are not committed are refused. The refusal says which day each of the two is from.
- **Checksums**: a short one every 40 ticks (2 s; places, health, goods), the full one (`sg_sim::print_of`) every 400. If one differs, the host sends its world, the guest goes on with that,
  a line on the screen says so, and both write a file with the first thing that differed. A difference is always a fault of ours.
- **Traffic**: *estimate*, below 5 KB/s for each guest. Bundles repeat the last few, so that a lost packet is not noticed.

### Three ways to the host, one `Link`
| | For whom | State |
|---|---|---|
| **UDP** straight to the host, port **47811** (DungeonBevy has 47810) | same house, Tailscale, or a router with an opened port | built in `ug-net` |
| **The relay** on our web server, a line of the kind browsers use, through Apache | everybody else: the host reads out a code of six letters and digits | to be built once for Mare Nox and us |
| A link inside one program, with delay, unevenness and loss | tests | built in `ug-net` |

Mare Nox's relay keeps a journal of orders and knows two seats. We need less: a second kind of room that hands bytes from the host to a guest and back, for one host
and up to three guests, and keeps nothing. That is added to its plan. A TCP line has no loose packets; one that is lost holds up the next ones, and the reserve
grows. What may be lost elsewhere is sent like everything else there, and the link cuts big things into parts of 16 KB. The program needs a WebSocket with TLS; `tungstenite` with `rustls` is the first choice, to be tried on the first day of that lane.

A browser version is not planned, but nothing here stands against it: the rules already run the same as WebAssembly, and the relay's line is the one a browser can use.

## The room
A new page **Together** on the first page: *open a room*, *join* (address or code), your name.

- The host chooses the map and what each chair is: open for a person, a computer (how good), or nobody. Everybody chooses their own people, or chance, and their team.
- Everybody says *ready*; the host begins. What the chairs become is an ordinary `Setup`, with a seed that the host draws once, sent to all. So nothing in the start of a war is new.
- **The corner is drawn by lot.** A player's number is their corner on nine of ten maps, so the host mixes who gets which number before it makes the `Setup`; allies stay next to each other. The
  rules do not change for it. The colour comes with the number, so it is shown when the war begins and not before.
- **After a war** everybody sees the last page and is back in the same room with the same chairs. *Ready* again is the return match, with a new lot.
- A line for each person: name, colour, how long an order takes, ready.

### Kinds of war
| | Maps today | Missing in the rules |
|---|---|---|
| **One against one** | twinbay, saltflats, visiting, elbow, hightable, dice | nothing |
| **Two people against two computers** | neighbours (made for two against two, one gate for both allies); fourtides, buffet and dice with teams | nothing to begin with. Allied computers would be better with some sense for allies |
| **Two against two** | the same | nothing |
| **Three or four, everybody for themselves** | chairs; fourtides, buffet, dice | nothing |
| **Two people, one side** | all | nothing in the rules: both have the same `PlayerId`, and what is said last holds. But a chair of `ug-net` holds one person and shows the first one out when a second comes; it has to hold a list, and is empty only when all of them are gone (step 4) |

What allies have *already*: shared sight, no harm from each other's blasts and clouds, mending, following, helping with sites, winning together. What they do not have: riding in each other's
transports, giving goods. Giving salt and glow is a small new order (step 4); riding along stays as it is.

Missions, chapters and lessons stay for one person. Their scripts put orders straight into the queue (`sg-view/src/game.rs:286`) and know player 0 by name (`ME`).

## Clock, pause, saving, leaving
| | In a shared war |
|---|---|
| Pause (F9) | anybody may, and anybody may go on. The host closes no more bundles but still says that it is there, so nobody counts as silent. The screen says who it was. After the third pause of one person only the host can pause again for them (*new*: the count goes into `Room`) |
| Menu (Esc) | lies over the war, which goes on |
| Speed (F5–F8: 50, 100, 200, 300 %) | the host's, only when all people are on one team (*new*); bundles come faster, nothing else changes. Else always 100 % |
| Save | everybody may, it is their own file. Going on with it: the host opens a room from the save and says again for each side who has it: a person, a computer or nobody. A save in the middle of a turn is first run to its end by the host |
| Load, start again, parade | off |
| Surrender | an order as today (`What::Surrender`). The side leaves the map at once, allies fight on. Whoever is out keeps their picture and the sight of their allies; when none of the team is left, they see everything |
| Leaving, closing the window | asks first; says goodbye, and the computer takes the side over |
| Somebody is silent | after 5 s the screen says so; after 20 s the computer takes the side over; whoever comes back gets the world and their side again |
| The host is gone | after 10 s of silence, or at once with a goodbye, the war stops for everybody else, and the relay's room ends. Everybody has the whole war: "Go on alone" puts it back on this machine's own clock with computers for the others, or one opens a new room with it. Handing over by itself comes later, if ever |
| Replay | written from the row, with everybody's orders. Today `Game::command` notes only one's own, and `sg-story/src/replay.rs:74` refuses the orders of anybody but player 0 |

## What stands in the way today
| Where | What | Then |
|---|---|---|
| `sg-contract/src/orders.rs:64` | no order gave a side to the computer or back | **Done on the lane** (`392bcfa`): `What::Computer { on }` exists and the old `Mind` is emptied. Still to do: only the host makes it, and drops it when a guest sends it (the room, step 2) |
| `sg-view/src/game.rs:51` | `me` is always player 0 | from the table |
| `sg-view/src/game.rs:67` | an order runs in the next tick, straight into the queue | `Alone` as today, or the table |
| `sg-view/src/game.rs:271-274` | the clock of this machine makes ticks, and a stall is forgotten | `Table::frame` makes them |
| `sg-view/src/game.rs:175-258` | loading, starting and replays at any time | not in a shared war |
| `sg-control/src/keys.rs:95-104`, `153-166`; `sg-menu/src/lib.rs:432-449` | speed, pause, surrender and leaving set the clock directly | as wishes to the table |
| `sg-menu/src/book.rs:398` (and the words in `table.rs:172`) | only the first chair can be a person | the room has chairs of its own |
| `sg-menu` | no field for text, only the number of a map, and only under the mouse; `lib.rs` has 500 lines | a field with a cursor in `sg-canvas`; the room in files of its own |
| `sg-sight/src/minimap.rs:9`, `sg-view/src/shared.rs:104` | colours by player only | stay so; the small map gets a mark for friends, as the rings on the ground have |
| `sg-mind` | a computer counts each foe alone and does nothing for an ally | step 4 |

### Faults found on the way
They do no harm to somebody who plays alone; with others they matter. Step 0 mends them.
1. **The same building twice in one `TearDown` pays twice** (75 becomes 150 salt; *measured*). `World::own` shall drop doubles (`sg-contract/src/world.rs:149`). *Mended, `489d794`.*
2. **Who is out can still give some orders**: `Focus` and `Fuse` (`sg-vit/src/lib.rs:117`), `Stop` for workers (`sg-harvest/src/idle.rs:22`). *Mended, `004acdc`. `Focus` was already refused in `sg-vit`'s `turn()`; only `Fuse` and `Stop` were heard (the commit message says `Focus` was heard too, which is wrong).*
3. **A rally point on a foe's unit follows it through the fog** (`sg-base/src/exit.rs:99`). *Mended, `68e0493`.*
4. **All out in the same tick**: the team of the first player who still stood wins (`sg-maps/src/out.rs:42`). It shall be a draw, with a value of its own in `World::over` that the last page
   and `sg-menu/src/report.rs:55` know. *Mended, `1341ee6`: `DRAW` (`u8::MAX`) in `World::over`; old saves load.*
5. **Nothing limits an order**: thousands of units in a list, orders for a far tick that lie in the queue for ever. The tick is the host's, `ug-net` takes 200 orders of a person
   in a turn, and the game gets a word in it (*new*, in the trait): at most 400 units, none twice. *Mended, `843b570`, in the simulation's intake; the trait's word comes with step 0's engine.*
6. **Single slow ticks** of 35 to 52 ms on this busy PC with hardly any orders. Two of them in a row are a visible jerk for everybody. To be found with
   `match --times`, and mended or written down with a limit in the build.
   *Found 2026-12-30:* `match --times` over five maps (two games each, 20 min): the mean tick is 0.3 to 1.0 ms, and `walk` is the largest part
   (0.13 to 0.49 ms, 99th percentile 0.8 to 5 ms). But the peaks of 15 to 90 ms come in every part, `begin` included (0.001 ms on average), so no part
   makes them. Written down as a limit: they come from the machine, not from one part of the tick.

### Stuck units in computer wars (30 December, `lane/mp-stuck`)
The check `stands` (a unit that is told to go, has not moved for 40 s, and is not busy) and `dead order` (a unit keeps an order for a dead foe) print `BROKEN` lines in `match`. The grid: 10 maps, 6 pairs of peoples (rig, brine, vit, each with itself and the other two), seeds 1 to 9, 20 minutes, `--skills even`, `--threads 4`, on `7c0fda5`. That is 540 wars. 15 games printed a `BROKEN` line (13 `stands`, 2 `dead order`). Each line names the map, peoples, seed, kind, unit, tick, order, `go`, and a 7 by 7 picture round the unit (added in `8a3933e`; `#` blocked, letters buildings, digits units, `.` open).

Mended, one commit each:
- `a953f93` **dead order of a moulting or busy snapper** (neighbours brine,brine seed 7; twinbay brine,brine seed 9). The check was wrong: a snapper in its moult, or busy, keeps its order on purpose. Test `a_moulting_snapper_keeps_an_order_for_a_dead_foe_without_a_fault` fails without the fix.
- `9caab61` **a Mule with no way on foot to its Yard** (twinbay rig,rig seed 2: a Yard rebuilt across deep water, the Mule with a box walks on for ever). Once it has given up on the way (`walk.stuck` past 4 s) and no Yard is reachable, the box stays with the Mule and the Mule stands; an idle loaded worker pushes `Return` only to a reachable Yard. Test `a_mule_cut_off_from_its_yard_puts_nothing_down_and_stands_instead_of_trying_forever` fails without the fix.

Rerun of the 15 games with the fixes (same map, peoples, seed, 20 minutes): neighbours brine seed 7, twinbay brine seed 9 and twinbay rig seed 2 print no `BROKEN`. The other 12 still do (all `stands`):
- chairs brine,brine 6: Siphon 607 (`57,117`) cannot leave its planting spot.
- chairs brine,vit 2 and 3, chairs vit,vit 2 and 3: Gleaners 33, 44, 14, 34 (Idle, `Move` by the scout) wedged between busy Gleaners that do not give way. Traced for chairs brine,vit 2: the scout's `Move` target changes about every 40 ticks and its `walk.stuck` counter cycles 19, 39, 59. This is a cause seen in the trace; the other four are a guess of the same kind.
- dice rig,rig 7: Mule 715 (Walk). Not traced.
- dice vit,vit 2: Gleaner 447 oscillates between two tiles, its way alternating between the corner and the direct target (`sg-walk` `plan.rs`, a line-of-sight flip-flop). Seen in the trace, not mended: the planner is shared with the other lanes.
- dice vit,vit 6: Gleaner 1627 (Harvest, `go` near a crystal). Not traced.
- hightable vit,vit 9: Gleaner 155 (AttackMove). Not traced.
- saltflats vit,rig 5: Gleaner 372. Not traced. saltflats vit,vit 3: Flint 331. Not traced.
- visiting rig,rig 1: Skipjack 95 (AttackMove) with buildings on both sides. Not traced.

Not done: the full 540-war grid was not run again after the fixes; only the 15 games above. The 12 open lines are not explained beyond the notes above.

Speed (`match --times`, rig,brine, seed 1, 20 minutes, `--brief`). The base is `7c0fda5` built from `git archive`. The changes do not alter the games where they are not hit (the game hash is the same on visiting and fourtides). The timings were noisy on this busy PC: the same build gave 0.42, 0.75 and 0.74 ms a tick on visiting, and 1.03, 1.75 and 2.21 ms on fourtides. Single runs, base to new in ms a tick: twinbay 0.915 to 0.943, saltflats 0.416 to 0.377, fourtides 1.027 to 1.282, visiting 0.423 to 1.002, elbow 0.917 to 0.947. Interleaved repeats on visiting (0.753 to 0.887, 0.741 to 0.760) and fourtides (1.749 to 1.999, 2.210 to 1.980) show no steady slowdown, but this does not prove the 5 % limit: the machine was too busy for that. A quiet-machine rerun is still open.

### Second pass on other seeds (30 December, `lane/stuck-review`)
The first pass counted seeds 1 to 9. This pass counts seeds 10 to 15, which the fixes were not chosen from: 10 maps × 6 pairs of peoples × 6 seeds = 360 wars each, 20 minutes, `--skills even --brief`, four at a time, on the base `7c0fda5` and on the head `5a9f3fd` (the two fixes below and the `Return` check).
- Base: 10 games printed `BROKEN` (1 `dead order`, 8 `stands`, 1 `wall`).
- Head: 9 games printed `BROKEN` (8 `stands`, 1 `wall`). The `dead order` of hightable brine,vit seed 12 (a volt on `Special`, 2 ticks) is gone: a busy unit may keep its order (`a953f93`).
- All 360 games are the same game on both builds (the same hash on the last line). The changes alter what the check reports, not the games. So no war on seeds 10 to 15 reached the Mule fix (`391f4c2`).
- Lines on the head, none traced yet:
  - buffet vit,vit seed 11 and 15: gleaner 204 and 167 of player 3 on a `Build` order, 4 to 5 tiles from the site, with its own buildings and units round it.
  - chairs vit,vit seed 10, 11 and 15: gleaners 26, 26 and 18 (Idle or Move), with gleaners of their own side round them. Same kind as the open chairs games above.
  - elbow rig,vit seed 13: boxcar 963 (`AttackMove`) with buildings round it.
  - hightable brine,brine seed 11: snapper 543 (`Move`).
  - neighbours rig,brine seed 15: rivet 604 on a blocked tile (`wall`, 98 times), `Man` order to wreck 83. The base has it too.
  - visiting brine,vit seed 15: gleaner 118 (`Harvest`, `go` to a field).

*The Mule case:* a Mule with `Return` that is given its way when a moat already lies between it and its Yard is asked for a way at once, and drops the order (`391f4c2`; its test fails on the base of that commit, where the Mule goes Near the Yard). A Mule already walking into the moat has its walk counter grow (one probe in `sg-sim`, not kept: 12, 32 and 52 ticks of stuck at tick 41, 61 and 81), so the give-up of `9caab61` does come for that case. Not settled: a probe of a walking Mule ran into a Yard that folded itself in the probe world (no reason found), so it shows nothing about the give-up of a Yard that stays. On twinbay rig,rig seed 2 the game changes with `391f4c2` (hash `c8ec141d3bf68ecd` on `c49aaee`, `9ea692334f546405` on the head); neither prints `BROKEN`.

*The check:* `Return` was not among the orders `stands` watches, so a Mule walking home that stood still was never reported. `5a9f3fd` watches it. Its test fails without the change.

*Speed:* `match --brief`, rig,brine seed 1, 20 minutes, five maps (twinbay, saltflats, fourtides, visiting, elbow), two runs each, base and head alternately, nothing else running. Game hashes equal on all five maps. Mean ms a tick over the ten runs: base 0.465, head 0.467 (+0.4 %). A single run varies by about 20 %: twinbay on the head gave 0.486 and 0.361.

Still open: a Mule with no way on foot to its Yard keeps its box and stands. That is a choice (parked with the box), not a rule from the owner.

### Crowds: the stands of 30 December (`lane/mp-crowds`)
The 20 BROKEN lines of the list above were played again to the tick with `trial/net/src/bin/stuck.rs` (`stuck <level> <peoples> <seed> <unit> <from s> <to s>`):
the same game as `match`, the unit's order, goal, walk counters and neighbours printed every few ticks, and a summary of its window (how often its order, goal or group changed, the most ticks it could not go on, how far it got). All 20 reproduced on `4a92f2f` with the same unit ids.

Sorted by the summary:
- **A goal the computer changes every 40 ticks: a scout** (group 3). Traced on chairs brine,vit 2 (gleaner 33). The other chairs lines of the list (brine,vit 3; vit,vit 2, 3, 10, 11) were not traced one by one; that they are the same kind is a guess, which the grid below supports (the mend removes every chairs stand of the new seeds). The unit is sent out by `sg-mind` `build.rs` (`look_for_home`) or `work.rs`, its way is blocked by busy gleaners and buildings, and `raid.rs` `scout` gives it a new dark place every time its walk counter reaches 40 ticks. The counter starts again for each new place, so it never grows past the limit and the unit never gives up. *Mended in `9b977c9`, corrected after review*: a scout out for ten seconds since it was sent out, and stopped now (no way on for two seconds), gives the errand up (back to work, `What::Stop`). It is not "stuck for ten seconds": the walk counter restarts with each new place, so the time is counted from the errand. The commit message of `9b977c9` says "stuck for ten seconds", which is wrong. Test `a_scout_out_ten_seconds_with_no_way_on_gives_its_errand_up` fails without the change (checked by the reviewer, panic at `raid.rs` 204) and passes with it.
- **The walk that flips between a corner and the direct goal**: dice vit,vit 2, gleaner 447. Traced: it alternates between 115,23 (goal in sight, way 116,22) and 116,23 (out of sight, corner way = own tile). `plan.rs` `look()` sets `best` to its maximum when the goal goes out of sight, and `steer.rs` `settle()` counts `stuck` only while the least distance left does not improve; so the counter is reset every two ticks and never reaches the limits. *Not mended.* A fix (keep `best` when the sight is lost) would also change every detour around a wall, so it needs its own test and a grid before it goes in. Not done in this round.
- **Gleaners that stand in a crowd of busy gleaners or buildings**: visiting brine,vit 15 (gleaner 118, Harvest, `walk.stuck` up to 979 ticks, 49 s); dice vit,vit 6 (gleaner 1627, stuck up to 304); twinbay seed 902 and 907 on the new seeds (gleaners 43/110/137/269 at 71,28 with a Harvest order, flagged 3531 and 5249 times). Seen, not traced to a cause. The busy gleaners keep their place (mood `Busy`, pushed with weight 1 against 3 for a mover), so a unit with no room to pass waits. *Not mended.*
- **A building set down round units**: visiting rig,rig 1 (skipjack 95 between player 1's buildings, `AttackMove`, no movement); buffet vit,vit 11 and 15 (gleaners 204 and 167 on a `Build` order 4 to 5 tiles from the site with their own buildings round them). `sg-base` `ask.rs` refuses a site only for enemy units in the way; an own unit that a new building closes in is not checked. *Not mended*: a check of "closes in" needs a reachability test per placement, and it has not been written.
- **A unit on a blocked tile**: neighbours rig,brine 15 (rivet 604, `Man` order, `wall` 98 times). *Not traced.*
- **Not classified**: chairs vit,vit 15 (gleaner 18, walked 34 tiles then stood), dice rig,rig 7 (Mule 715), elbow rig,vit 13 (boxcar 963, 16 goal changes), hightable brine,brine 11 (snapper 543, 78 tiles away, 11 goal changes), hightable vit,vit 9 (gleaner 155, AttackMove), saltflats vit,rig 5 (gleaner 372), saltflats vit,vit 3 (flint 331, a scout too at some time, not checked after the mend).

*The grid on new seeds (30 December, `lane/mp-crowds`):* 10 maps with 2 to 4 seats (twinbay, saltflats, fourtides, visiting, elbow, hightable, dice, chairs, neighbours, buffet), six pairs of peoples (rig, brine, vit, rig+brine, rig+vit, brine+vit), seeds 901 to 912, 20 minutes, `--skills even --brief`: 720 wars per build, six at a time, on this PC.
- Base `4a92f2f`: 14 games printed BROKEN (all `stands`), 2 % as the old list said. Head with the scout mend (`9b977c9`): 9 games (all `stands`). Fisher's exact test, two-sided, on 14 of 720 against 9 of 720: **p = 0.40** (recounted from the grid files: 0.401). So the scout mend is not shown to lower the number of BROKEN games overall on these seeds.
- By map (reviewer's count): chairs 9 of 72 wars on the base, 0 of 72 on the head, Fisher two-sided **p = 0.003**. That is one map of the ten, so about 0.03 with a factor of ten for the maps. The other nine maps: 5 of 648 on the base, 9 of 648 on the head, p = 0.42.
- Paired on the same seeds: 4 wars are broken on both builds, 10 only on the base and 5 only on the head; exact McNemar two-sided p about 0.30.
- A head-only line traced by the reviewer: dice vit,vit 906, gleaner 479, group 0 (not a scout), walk counter near zero with a Move order in a crowd of busy gleaners. So at least one of the new head lines is the crowd kind, not caused by the scout give-up.
- Wars that end (someone wins before 20 minutes): 473 of 720 on both builds. Mean length of all 720 wars: 996 s on both. Wins by people, base then head: brine 196 then 190, Rigfolk 170 then 171, Vitrine 107 then 112; chi-square 0.2 on 2 degrees of freedom, p about 0.9. No people gains or loses beyond chance.
- The game hashes are equal in 315 of 720 wars (recounted: 315) and differ in 405. Where the 405 first split is not checked; a guess is that most split at a scout give-up, which is not verified.
- The proof programs on the head: `prove_rig` 0 broken, `prove_brine` 0 promises broken, `prove_vit` 88 promises, 0 broken. `cargo test -p sg-mind -p sg-walk` passes.

*Speed (30 December):* `match --times`, rig,brine seed 1, 20 minutes, five maps, two runs each, base and head alternately, nothing else running (the first try had a background job, so it was run again). Mean ms a tick over the ten runs: base 0.537, head 0.574 (+6.9 %). Single runs vary by a factor of two on this PC (elbow head 1.074 and 0.337; twinbay base 0.377 and 0.838 on the same game), so this does not show the 5 % limit either way. The reviewer took the same numbers from `speed2.txt`: on the six runs where base and head play the same game (elbow, twinbay, visiting), base 0.410 ms and head 0.566 ms a tick on average, with the swings above. Nothing measured yet settles the 5 %. Same games on twinbay, visiting and elbow; saltflats and fourtides play different games on the head (more units, longer wars), so those two cannot be compared as the same work. A quiet-machine rerun is still open.

*What this round does not reach:* on the seven chairs lines of the list, the scout mend removes five (brine,vit 3; vit,vit 2, 3, 10, 11). Chairs brine,vit 2 prints a new line for a Siphon that cannot leave its planting spot (the first pass met the same kind on brine,brine 6), and chairs vit,vit 15 still prints. The other thirteen lines of the list were not run again with the mend. The lane's goal of four of five BROKEN lines gone is not reached: the walk flip, the crowd and the building kinds are traced or named, but not mended.

*Walk flip and standing gleaners (30 December, `lane/walk-stands`), not mended:*
- The flip (dice vit,vit 2, gleaner 447) reproduces tick by tick with `stuck`. Its goal is tile 116,22, where Idle gleaner 57 stands with order `Stay`, so the goal is taken by a unit that does not move. The walker alternates between the corner tile (116,23) and the tile of the goal; `best` is reset to the maximum on each out-of-sight leg (`plan.rs` `look`) and `walk.stuck` never exceeds 4 in 24000 ticks.
- A candidate kept `best` over the legs (no reset when the sight is lost). It changes that game (ticks on the same spot with a goal 3798 to 80, the war ends at tick 23628), but it has no rule test that fails without it, and no grid. It is taken out again, not in the rules.
- The standing gleaners of the other lines (visiting brine,vit 15 and the rest) were not traced in this round.

*Sceptic pass on `lane/walk-stands` (30 December, second look), not mended:*
- Flip: the candidate (no `best` reset in `look`) ends the dice vit,vit 2 war at tick 23628 and cuts the same-spot count from 3798 to 80 in that one game. No unit test was found that fails without it: 55,886 random rock fields with a goal held by a standing unit (single rocks, 3 to 14 rocks, starts 3 to 8 tiles away, 1500 ticks) all reached the goal or gave up through the `near` rule. The candidate is out again; it changes behaviour with no test and no grid.
- Visiting brine,vit 15, gleaner 118 (`stuck` tool, 0 to 1200 s): the same-spot count is 10202 ticks, max `walk.stuck` 1589, furthest 2 tiles, Harvest order with `short` set (no way to the field from its own net label). It stands among its own idle buildings (oculus, kiln, mirror) and idle gleaners. The walker reports `wants = false` and counts `stuck` only, so the order is never dropped. Hypothesis, not verified: a pocket enclosed by own buildings, so the field chosen is not reachable from it. The choice of field (`sg-harvest`, `sg-mind`) and the reachability check are the place to look; not mended.
- `cargo sim-test` passes on this branch (no rule change): every crate ok.
- Not run: the 720-war grid, the fresh-seed grid (1101 to 1108), the timing pairs, clippy, the prove programs.

## Walking: what the docs say now
- A scout out for ten seconds that has stopped (no way on for two seconds) gives its errand up (`sg-mind` `raid.rs`). Other units still keep a goal until the walk counter gives up for them, and the walk counter restarts with each new goal (`sg-walk` `steer.rs` `settle`, `plan.rs` `look`). In the traced case (dice vit,vit 2, gleaner 447) a unit that flips between two plans kept its counter near zero, which is why the flip was not reported as stuck.
- Busy units (working, fighting) move hardly; idle ones step aside (`sg-walk` `body.rs` moods). A unit that stands in a crowd of busy units waits for them.

## Fair between corners and peoples
*Measured* 2026-12-29: two equal computers of the same people, wars won by player 1 and player 2.

| | Five maps with fixed corners, 60 wars | `dice`, where a lot draws the corner |
|---|---|---|
| Rigfolk | **45 : 15** | 37 : 42 |
| Brine | 24 : 36 (saltflats alone 1 : 11) | 38 : 22 |
| Vitrine | 27 : 24, 9 open | 16 : 15, 9 open |

*Measured* 2026-12-30 (lane `mp-corner`, [BALANCE.md](BALANCE.md) "Corners and pairs"): the main building and the new units looked south
for every player, and the computers thought one after the other, the first player always first. Mended, one commit each: the building faces the
middle of the map; units leave towards the middle; the thinking turns between the two players. The first corner of twinbay went from 39 : 19
(60 wars) to 90 : 103 (200 wars); Rigfolk on visiting and elbow are now even; the Brine on twinbay is even (97 : 103). Still open, and not
explained yet: the first corner wins about 58 % of Rigfolk wars on saltflats and hightable; the second corner wins 64 % of the Brine on saltflats;
the west side wins on `dice` (118 of 200). A seeded tie-break in the search for the way out was tried and dropped: it made saltflats and hightable
worse (122 : 78, 118 : 81). A second look on 30 December found one more fault in the turn: with three or four seats, seats 0 and 2 (and 1 and 3)
had the same offset, so they thought at the same ticks for ever. The turn now goes round all the seats; with two seats the numbers stay the same.

- The rule of the faults is clear now: the **mirror test** (`trial/net/src/bin/turn.rs`) plays the north-west player against the south-east one turned
  half round, tick by tick, and names the first difference. Its first differences: the building's face (fixed), the way out (fixed), the turn of
  thinking (fixed); with the thinking shared, the next is a tie in the way out, a tile and its mirror are the same distance from the middle, so the aim makes that tie by construction. A fixed scan order cannot break it; a
  tie-break that looks from the owner's own side might, and is not tried. Without shared thinking the trace differs at tick 3, because the two players think at
  different ticks by design: the trace shows only the first difference and is no proof of symmetry on its own.
- `mirror` checks that the start of every map is a half turn of itself: all tiles, fields and units agree. *Done 2026-12-30:* a start is the middle of its
  building in tiles, so the turn of a start is `wide - x`, `high - y` (it was compared as an anchor, one tile off). All nine maps give 0 differences, and
  `every_map_for_two_or_four_is_a_half_turn_of_itself` in `sg-sim` checks it in the build (`chairs`, three seats, is not a half turn and is left out).
- The **uneven pairs** above (Brine against Vitrine on saltflats and twinbay, Rigfolk against Vitrine on visiting) are the big ones to look at next. On
  hightable the pairs are a corner question: the north-west corner won 52 to 60 of 80 games in each pair, and a count in both seat orders shows that the
  Brine's edge there is the corner (see [BALANCE.md](BALANCE.md)). Not explained yet.
- Between the peoples: the figures of 80 wars for each pair and map are in [BALANCE.md](BALANCE.md). Computers are not people, so they show the big things only.

*Measured* 2026-12-30 (lane `mp-corner2`, details and the tie table in [BALANCE.md](BALANCE.md) "Corners: the steady lead"; the review on fresh seeds
is at the end of that section):
- `turn` can now let both computers think in the same ticks (a switch for the trial only), and `turn grow` measures how far the north-west
  player is ahead of its turned twin every 30 s over 100 seeds. The first difference in all 100 seeds was the way out of a building: the ties of
  the way out went to the lower tile, and a tile and its twin tie by construction. A fix that breaks those ties by the side of the aim line moved
  the first difference to a walker's side step (`sg-walk`, not changed here), but on fresh seeds it made saltflats Rigfolk worse, so it was dropped.
- **The steady lead:** income (salt and glow gathered) is the first quantity that stays ahead for the north-west player on saltflats with Rigfolk,
  from about 6 to 7 minutes (t 9.8 at 7 min with both fixes; t 8.3 at 5.5 min without), then army and buildings. It is still there after the
  north-west start is given to player 1, so the player number is not the cause. Unit ids were not renumbered, so the ids are still open.
- **The counts of 200 wars were chance.** On seeds 201 to 600 the north-west corner wins 63 to 65 % on hightable with Rigfolk in every build,
  the baseline included (p < 0.001); saltflats Rigfolk is 53 % at baseline and 62 % with the way-out fix (p 0.01 between them), so that fix is out.
  The idle look by birth tick had no measured effect and is out too. So nothing in the rules changed in this round. Hightable and saltflats Brine are not explained yet.

### Hightable: the ties of the building place (30 December, `lane/mp-hightable`, review on `hightable-review`)
The north-west corner wins Rigfolk on hightable about 60 % (base; 64 % on seeds 201 to 600, 59.7 % on seeds 1001 to 1800). The search for a free place (`sg-mind/src/land.rs`, `place`) sorted its ties by the lower tile, and reversing that order in a trial moved the corner from 61 % to 37 % (seeds 201 to 400): the tie order matters. A tie order seen from each own start looked like a clear gain on seeds 601 to 1000 (58.9 % to 49.5 %), but on seeds 1001 to 1800 it gives 59.7 % to 56.5 % (p 0.19) and changes every saltflats game. It did not hold, so it is out of the rules. The numbers, the switches and the open causes are in [BALANCE.md](BALANCE.md) "Hightable: the ties of the building place".

What is still open: the first difference of the mirror is at tick 256 (the report's `turn grow` run on base: all 100 seeds; seed 1 traced again in the review), a worker's `Harvest` order that comes one tick later for the twin, from the idle look `(tick + id)` of `sg-harvest/src/idle.rs`; it is a phase per unit and is not mended. `turn` and `corner` gained the trial switches `swap` and `together`; `layout` prints where each side builds.

## What a cheat can do
Every machine has the whole war in memory, so a changed program can see through the fog. That cannot be helped this way, and we say so. It can not order other people's units,
get goods or build what it may not: the host sets `by`, and the rules on every machine check the rest. No ranking and no prizes; friends play friends. Names are cut to 20
letters that our font has. What comes in from the line has a size limit before it is unpacked.

## Steps
Each ends with something that works, on `main`. "Lane" as in [PLAN.md](PLAN.md): one agent, own files.

**0. Clean up and agree** (one agent, who alone may touch the files of other lanes for this). Begins when DungeonBevy has carried a real game between two machines. The six faults above;
`What::Computer`; what gives the better corner; the owners of the new files in [PLAN.md](PLAN.md); the engine of `ug-net` in a repository of its own, where the game is a trait: world,
order, room, `start`, `step`, `save`, `load`, short and full checksum, "the computer takes over". Eight of its files name the dungeon today, most of them in a handful of lines. DungeonBevy may change over to it when it
suits them; nobody touches their repository for this. *Done when* 400 wars between computers give the checksums of before,
except where a mended fault shows, and the two uneven tables above are counted again.

**1. Several wars in one program**, no net. Lanes: *table* (our side of the trait, `sg-net`; the holding back; `company`, the test program, after DungeonBevy's; the nonsense program into the build),
*people* (`sg-view/src/game.rs`, keys, menu: pause, speed, saving, leaving, going on alone; the replay of all), *marks* (orders on their way: `sg-hud`, `sg-effects`).
*Done when* `company` has played every kind of war but "two people, one side" with two to four scripted people over all its lines (0, 80 and 250 ms, uneven, with loss,
falling out, coming late, going on from a save, spoiled world) with equal checksums, on Linux and Windows, and
the host's orders took as long as the slowest guest's, within 50 ms.

**2. Two machines.** Lanes: *room* (pages, a field for text in `sg-canvas`, words in English and Danish, back to the room after a war), *door* (`--host`, `--join`, notices, how to open a port). *Done when* two programs with pictures
on one GitHub machine have found each other through the room with scripted hands and ended alike. After that, by hand and with the programs that GitHub built: Windows against Linux in the house,
and the owner with a friend. **This is the first version to play: one against one, together against computers, and up to four; in one house, over Tailscale or with an opened port.**

**3. The relay**, if the owner wants it, as a third link. Whichever of the two games comes first builds it (`relay/` in Mare Nox). *Done when* a guest behind an ordinary router gets in with six letters.

**4. Better together.** Goods for allies, computers that help allies, two people on one side, watching from outside.

With agents: DungeonBevy went from its plan to a finished step 1 and the UDP link in two and a half hours, with the net crate written new; a round on GitHub takes 10 to 15 minutes and
sets the pace. So steps 0 and 1 in half a day and step 2 in another is an *estimate* that has something to stand on. Step 3 hangs on the relay.

## How it is tested
- `company` in the build: every kind of war, every line, checksums every second instead of every 2 s.
- The nonsense program (`trial/net/src/bin/nonsense.rs`) moves into the build and gets the cases it found missing: the same unit twice, every ability for every kind, lists of thousands.
- Broken and cut messages, wrong lengths, a guest that says it is somebody else.
- Old checksums of wars alone stay what they are, but for the mended faults.
- Bevy is never compiled on the owner's PC: programs for Windows and Linux come from GitHub. The crates without an engine are.

## What can go wrong
| | |
|---|---|
| A difference that shows only after an hour | checksums from the first day, repair by sending the world, a file that names the first difference |
| New code breaks the rule: a float, a clock, a `HashMap`, a `static`, a field that is not saved, a look at `game.me` in the rules | a search for these in the build (two harmless ones are there today: `sg-walk/src/atlas.rs:145` and `World::grid`); `sg-story` and all pictures stay outside |
| Dragging the host's window holds up everybody (*likely*, from reading `winit`; not tried) | tried on Windows in step 2; if so, the table gets a thread of its own, or the frame of the window is ours |
| The host's PC is too slow | ticks cost 0.2 to 0.4 ms on average; the host says so when it cannot keep 20 a second |
| `ug-net` changes while we lift it | we take one commit of it, after its first real game, and bring later repairs over by hand |
| Many routers let nobody in | the relay. Until then a page that says how, and Tailscale |

## Answered by the owner (29 December 2026)
1. **Shall it be built**: yes. Salt & Glow first, once DungeonBevy's network code has carried a real game between two machines; Mare Nox after its 0.2.
2. **The relay on the web server**: yes, a small relay program on the owner's web server, for both games. Without it a friend from outside needs an opened port or Tailscale.
3. **Is it all right between friends that a changed program could see through the fog**: yes, the owner has said so for friends.

The rest is settled as written here unless the owner says otherwise.
