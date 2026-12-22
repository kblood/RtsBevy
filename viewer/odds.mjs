// What a unit is good and bad against, worked out from the game's own numbers: two groups of the same price meet in the open.
// Left out: abilities, terrain, tide, upgrades. So it is a hint, not a promise, and the page says so.
const GLOW = 1.5;          // one Glow is worth so many Salt
const CLEAR = .35;         // below this (natural logarithm of the ratio of strength) nobody has a clear advantage
const DIES = 4;            // a weapon that costs its owner's life strikes once; reckoned as one blow in so many seconds

export const price = k => (k.worth[0] + k.worth[1] * GLOW) || 1;
const life = k => k.hp + k.shield * 1.15;

/** The best damage a second of `a` against `b`, and why it is good. */
export function harm(a, b) {
  const air = b.moves === 'Flies'; let best = { dps: 0 };
  for (const w of a.weapons) {
    if (!(air ? w.air : w.ground)) continue;
    const bonus = w.bonus?.body === b.body ? w.bonus.damage : 0, hit = Math.max(1, w.damage + bonus - b.armour);
    const wide = 1 + Math.min(1.5, w.splash) * Math.min(1, .5 / Math.max(.2, b.radius)) * .7 + (w.line ? .5 : 0) + w.jumps * .35;
    const dps = hit * wide / (w.shot === 'Spines' ? DIES : w.pause);
    if (dps > best.dps) best = { dps, w, bonus, wide };
  }
  return best;
}

/** Above 0: `a` wins against the same money in `b`. */
export function duel(a, b) {
  const ab = harm(a, b), ba = harm(b, a), na = 1000 / price(a), nb = 1000 / price(b); if (!ab.dps && !ba.dps) return null;
  const free = (x, y, hx, hy, nx, ny) => { // seconds of shooting before the other one is near enough, as a share of the fight
    if (!hx.dps || !hy.dps) return 1; const more = hx.w.reach - hy.w.reach; if (more <= .4) return 1;
    return 1 + Math.min(1, more / Math.max(.8, y.speed) / (life(y) * ny / (hx.dps * nx)));
  };
  const A = na * na * ab.dps * life(a) * free(a, b, ab, ba, na, nb), B = nb * nb * ba.dps * life(b) * free(b, a, ba, ab, nb, na);
  const score = !ba.dps ? 4 + Math.log(1 + ab.dps * na / life(b)) : !ab.dps ? -4 - Math.log(1 + ba.dps * nb / life(a)) : Math.log(A / B);
  const [w, l, hw, hl] = score > 0 ? [a, b, ab, ba] : [b, a, ba, ab];
  const why = !hl.dps ? 'safe' : hw.bonus ? 'bonus' : hw.wide > 1.45 ? 'wide' : hw.w.reach - hl.w.reach > 1.5 ? 'reach' : l.armour < w.armour && hl.w.damage < 12 ? 'armour' : 'price';
  return { score, why };
}

/**
 * For each kind: up to four good and four bad meetings with fighters of the other two peoples, and two plain facts: `no_air` (cannot hit
 * flyers) and `above` (flies, so that everybody without a weapon against the air is helpless). Meetings where one side cannot answer at all are
 * covered by those facts and left out of the lists. The order favours what is special for this pair, not who is strong or weak against everybody.
 */
export function matches(kinds) {
  const fights = k => k.weapons.length && !k.marks.includes('worker'), units = kinds.filter(k => !k.size && fights(k) && !k.energy), out = {};
  const usual = new Map(units.map(b => { const all = units.filter(a => a.people !== b.people).map(a => duel(a, b)).filter(x => x && x.why !== 'safe'); return [b.key, all.reduce((n, x) => n + x.score, 0) / (all.length || 1)]; }));
  for (const a of kinds) {
    if (!fights(a)) { out[a.key] = { good: [], bad: [], no_air: false, above: a.moves === 'Flies' }; continue; }
    const all = units.filter(b => b.people !== a.people).map(b => ({ key: b.key, ...duel(a, b) })).filter(x => x.score !== undefined && x.why !== 'safe').map(x => ({ ...x, rank: x.score - .6 * usual.get(x.key) })).sort((x, y) => y.rank - x.rank);
    const pick = list => list.slice(0, 4).map(({ key, why }) => [key, why]);
    // dear ones that need others in front of them win no plain duel: then the two their own weapon suits best, and why
    const own = b => { const x = harm(a, b), y = harm(b, a); return x.bonus ? 'bonus' : x.wide > 1.45 ? 'wide' : x.w && x.w.reach - (y.w?.reach ?? 0) > 1.5 ? 'reach' : null; }, byKey = new Map(units.map(b => [b.key, b]));
    let good = pick(all.filter(x => x.score > CLEAR)); if (!good.length) good = all.map(x => ({ key: x.key, why: own(byKey.get(x.key)) })).filter(x => x.why).sort((x, y) => (y.why === 'bonus') - (x.why === 'bonus')).slice(0, 2).map(x => [x.key, x.why]);
    out[a.key] = { good, bad: pick(all.filter(x => x.score < -CLEAR).reverse()), no_air: !a.weapons.some(w => w.air), above: a.moves === 'Flies' };
  }
  return out;
}
