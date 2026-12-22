//! Paper openings: how early can somebody have this if he does nothing else? Prints and checks the times that docs/BALANCE.md promises.

use super::*;

/// A minute, by `sg-harvest`: salt for each worker; Glow for each vent and the workers that belong to it.
fn earns(p: People) -> (i32, i32, i32) {
    match p {
        People::Rig => (80, 200, 3),
        People::Brine => (96, 74, 0),
        People::Vit => (89, 92, 1),
    }
}
/// By `sg-maps`.
const WORKERS: i32 = 5;
const BEGIN: i32 = 50;
/// Until the first command, and for each walk to a building place.
const WALK: u32 = 6;

/// Seconds at which the last of `steps` is finished, each begun as soon as it can be, in this order; the main building makes workers all the time.
fn opening(p: People, steps: &[&str]) -> u32 {
    let r = rules();
    let main = r.main_of(p);
    let worker = r.worker_of(p);
    let (mut salt, mut glow, mut workers) = (BEGIN * 60, 0, WORKERS);
    let mut room = r.kind(main).gives_room;
    let mut used = WORKERS;
    let (salts, glows, hands) = earns(p);
    // What comes, and when.
    let mut coming: Vec<(u32, KindId)> = Vec::new();
    let mut busy: Vec<(KindId, u32)> = Vec::new();
    let mut have = vec![main];
    let mut next = 0;
    // The Vitrine begin with all light on the Kiln.
    let pace = if p == People::Vit { 135 } else { 100 };
    for now in WALK..1200 {
        let ripe: Vec<KindId> = coming.extract_if(.., |c| c.0 <= now).map(|c| c.1).collect();
        for k in ripe {
            have.push(k);
            room += r.kind(k).gives_room;
            workers += i32::from(k == worker);
            // The Mule that built goes back to work.
            workers += i32::from(p == People::Rig && r.kind(k).size.is_some());
        }
        if next == steps.len() && coming.iter().all(|c| c.1 == worker) {
            return now;
        }
        let pumps = have.iter().filter(|k| r.kind(**k).on_vent).count() as i32;
        salt += (workers - hands * pumps).clamp(0, 16) * salts;
        glow += pumps * glows;
        let free = |busy: &[(KindId, u32)], k: KindId| !busy.iter().any(|b| b.0 == k && b.1 > now);
        let mut buy = |id: KindId, used: &mut i32| {
            let k = r.kind(id);
            let need = k.room * i32::from(k.brood);
            let ok = salt >= k.salt * 60 && glow >= k.glow * 60 && (need == 0 || *used + need <= room);
            if ok {
                (salt, glow, *used) = (salt - k.salt * 60, glow - k.glow * 60, *used + need);
            }
            ok
        };
        if let Some(step) = steps.get(next) {
            let id = r.named(step);
            let k = r.kind(id);
            let maker = k.made_by.unwrap_or(main);
            let is_unit = k.size.is_none();
            if k.needs.iter().all(|n| have.contains(n)) && (!is_unit || have.contains(&maker) && free(&busy, maker)) && buy(id, &mut used) {
                next += 1;
                let mut ready = now + k.time * 100 / pace / HZ + if is_unit { 0 } else { WALK };
                if is_unit && p != People::Brine {
                    busy.push((maker, ready));
                } else if is_unit {
                    // Eggs wait for the sea: 45 s out, 20 s in.
                    ready = if ready % 65 >= 45 { ready } else { ready / 65 * 65 + 45 };
                }
                // Mules stay while they build, Siphons are used up.
                workers -= i32::from(!is_unit && p != People::Vit);
                used -= i32::from(!is_unit && p == People::Brine);
                coming.push((ready, id));
            }
        }
        // One more worker at once, then the first house, then workers all the time; but there must be room for what is to come.
        let keep: i32 = steps[next..].iter().map(|s| r.kind(r.named(s)).room).sum();
        if (next > 0 || workers + coming.len() as i32 <= WORKERS)
            && workers < 20
            && used + keep < room
            && free(&busy, main)
            && buy(worker, &mut used)
        {
            let ready = now + r.kind(worker).time * 100 / pace / HZ;
            busy.push((main, ready));
            coming.push((ready, worker));
        }
    }
    1200
}

const OPENINGS: [(People, &[&str], u32, u32); 12] = [
    // first fighter: about 1:15 (Brine: with the first high tide)
    (People::Rig, &["crewhall", "rivet"], 60, 85),
    (People::Brine, &["broodpool", "nipper"], 45, 85),
    (People::Vit, &["kiln", "flint"], 60, 90),
    // siege and flyers, if there is nothing else: from about 4:00 with a few defenders
    (People::Rig, &["crewhall", "gluepump", "bunkhouse", "garage", "bunkhouse", "slip", "piledriver"], 190, 270),
    (People::Rig, &["crewhall", "gluepump", "bunkhouse", "garage", "bunkhouse", "airmast", "gull"], 170, 270),
    (People::Brine, &["broodpool", "ventbloom", "kelpbed", "grotto", "kelpbed", "abyss", "nautilus"], 190, 270),
    (People::Brine, &["broodpool", "ventbloom", "kelpbed", "grotto", "kelpbed", "driftnest", "puffer"], 170, 270),
    (People::Vit, &["kiln", "still", "heliostat", "crucible", "heliostat", "atelier", "glint", "glint"], 175, 270),
    // giants, straight for them
    (
        People::Rig,
        &["crewhall", "gluepump", "bunkhouse", "garage", "foundry", "bunkhouse", "gluepump", "signal", "slip", "landship"],
        330,
        480,
    ),
    (
        People::Brine,
        &["broodpool", "ventbloom", "kelpbed", "grotto", "moonaltar", "kelpbed", "ventbloom", "driftnest", "abyss", "leviathan"],
        330,
        480,
    ),
    (People::Vit, &["kiln", "still", "heliostat", "crucible", "heliostat", "still", "atelier", "basilica", "rosewindow"], 330, 480),
    (
        People::Vit,
        &["kiln", "still", "heliostat", "crucible", "heliostat", "still", "atelier", "basilica", "flint", "glint", "gloss"],
        255,
        480,
    ),
];

#[test]
fn everything_comes_at_its_time() {
    let mut wrong = 0;
    for (p, steps, early, late) in OPENINGS {
        let at = opening(p, steps);
        let what = steps[steps.len() - 1];
        println!("{p:?} {what}: {}:{:02}", at / 60, at % 60);
        wrong += i32::from(!(early..=late).contains(&at));
    }
    assert_eq!(wrong, 0, "too early or too late, see above");
}
