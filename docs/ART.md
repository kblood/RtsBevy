# Making models

One Python file for each model: `art/models/<id>.py`, built with `sh art/build.sh <id>`. Read `art/forge.py` first (its head explains
everything), then look at one finished example of the same forge in the neighbour project:
`../DungeonBevy/art/creatures/boltwright.py` (machine), `mirebelly.py` or `skitterloom.py` (animal), `candlewraith.py` (floating, glowing),
with pictures in `../DungeonBevy/art/previews/<id>/sheet.png`. That is the quality to reach. Copy its `Lean` class: it keeps triangles few.
The list with size, look and colours is `docs/ROSTER.md`. Stay inside your people's palette: a player tells the three apart at one glance.

## Rules
1. `Model(id, name, height, side='rig' | 'brine' | 'vit')`. True metres, Z up, front to -Y, feet or wheels on z = 0, middle of the
   footprint at 0, 0. Flyers with their lowest part near z = 0.
2. Seen from above at 25 to 45 m, 30 to 60 dots high. So: ONE strong idea in the silhouette, big head/weapon/shell, few large
   colour fields, light tops and darker sides, thick parts (nothing thinner than 4 cm on small ones, 8 cm on large ones). No fine detail.
3. Triangles: small units (under 2 m) at most 900, middle ones 1500, big ones 2500, `leviathan`, `landship`, `aurora`, `rosewindow` 4000; buildings
   1500 to 3500. Bones: at most 24 (small), 40 (big), 20 (buildings).
4. The player's colour: use the colour `TEAM` for 10 to 20 % of what is seen from above. Blue on the sheets, anything in the game.
   Never paint something in a player's colour yourself.
5. Glowing parts: `glow=2..4`, few and meant.
6. Clips. Each short; loops end as they begin.
   - Units: `idle` (2-3 s), `walk` (loop with `speed=` in m/s of the walk as drawn; wheels and tracks roll, flyers lean and beat),
     `attack_a` (0.5-1.2 s, begins and ends in the idle pose) with `m.attack(...)`: `hit_at`, `kind`, `bone` + `at` = where the shot leaves,
     `color`; `death` (0.8-1.6 s, ends lying, broken or gone: machines slump, animals roll over, glass falls apart into pieces),
     `spawn` (0.6-1.2 s). Those with an own ability `special`. Workers `work` (loop: harvesting) and a hidden bone `load` with the
     load of salt on it, which the game shows by scaling it.
   - Those with `set` in the roster: `set_idle` (loop) and `set_attack`; `special` is the way from idle into set.
   - A weapon that turns by itself (tanks, towers): bone `turret`, upright axis; the game turns it. Clips leave it alone except recoil.
   - Buildings: `idle` (loop, calm), `work` (loop, busy: while it makes something), `build` (3 s: from nothing or packed to finished; the
     game shows it by the progress, so it must look right at any time and end exactly in idle(0)), `death` (1.5 s collapse); Rigfolk also
     `walk`: packed and driving, the same pose as build(0). Towers `attack_a`.
     Bone `exit` (not hidden, no shape on it) on the ground in front (-Y) where units come out. Bone `lamp` where light sits at night.
7. After `m.done()` LOOK at the sheet (`art/previews/<id>/sheet.png`; read the picture) and mend what is wrong: floating parts, feet that slide, a
   walk without weight, an attack one can't read, a silhouette like a neighbour's. `--clips a,b` shows clips larger, `--elev 52` from the
   game's camera: check that view once for each model.
8. First a complete simple version of ALL your models with all clips, so that the game has something; then make each of them good, two or
   three rounds. A build takes 15-30 s; other lanes build too.
9. Write only `art/models/<your id>.py` and what the build makes from it. No git commands. Do not run `ship.mjs`. If the forge itself
   lacks something, subclass it in your file.
