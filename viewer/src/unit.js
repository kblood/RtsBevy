// What one reads about a unit or a building.
import { AILS, BODY, COUNTS, MARKS, MOVES, SHOTS, VERSUS, WHY } from './text.js';
import { able, chip, facts, good, h, kinds, name, num, pic, price, t, time, w } from './dom.js';

const most = (group, f) => Math.max(...facts.kinds.filter(k => !!k.size === group).map(f));
/** A bar against the largest of all units (or of all buildings). */
const meter = (label, value, top, unit = '') => h('div.meter', h('dt', label), h('dd', h('b', num(value)), unit && h('small', ` ${unit}`)), h('span.bar', { style: { '--part': `${Math.max(value > 0 ? 3 : 0, value / top * 100)}%` } }));

function weapon(x) {
  const facts = [
    x.bonus && [t('more_vs') + ' ' + w(VERSUS[x.bonus.body]), `+${x.bonus.damage}`], [t('reach'), x.reach < .6 ? t('close') : `${num(x.reach)} ${t('tiles')}`], x.least > 0 && [t('least'), `${num(x.least)} ${t('tiles')}`],
    [t('every'), `${num(x.pause)} ${t('s')}`], x.splash > 0 && [t('splash'), `${num(x.splash)} ${t('tiles')}`], x.jumps > 0 && [t('jumps'), `${x.jumps} ${t('more')}`],
  ].filter(Boolean);
  return h('div.weapon', h('header', h('h4', w(SHOTS[x.shot])), h('span.hits', t(x.air && x.ground ? 'hits_both' : x.air ? 'hits_air' : 'hits_ground')), x.when !== 'Always' && h('span.hits', t(x.when))),
    h('p.hurt', h('b', num(x.damage)), ` ${t('damage').toLowerCase()}`, h('small', `${num(Math.round(x.damage / x.pause * 10) / 10)} ${t('per_s')}`)), h('dl', facts.map(([a, b]) => h('div', h('dt', a), h('dd', b)))), x.line && h('p.quiet', t('line')), x.afflicts && h('p.quiet', `${w(AILS[x.afflicts.what])}, ${num(x.afflicts.seconds)} ${t('s')}`));
}
const ability = a => h('div.ability', h('h4', w(a.name)), h('p', w(a.about)), h('p.quiet', [a.energy > 0 && `${a.energy} ${t('energy')}`, a.rest > 1 && `${num(a.rest)} ${t('s')} ${t('rest')}`, a.reach > 0 && `${num(a.reach)} ${t('tiles')}`].filter(Boolean).join(' · ')));
export const upgrade = u => h('div.ability', h('h4', w(u.name), u.levels > 1 && h('small', ` ${u.levels} ${t('levels')}`)), h('p', w(u.about)), h('span.price', good('salt', u.salt), good('glow', u.glow), good('time', time(u.time))), u.needs.length > 0 && h('p.quiet', `${t('needs')}: ${u.needs.map(name).join(', ')}`));
const block = (title, ...kids) => h('section', h('h3', title), ...kids), row = (label, ids) => ids.length > 0 && h('div.row', h('span.label', label), h('div.chips', ids.map(i => chip(i))));

const versus = (k, side) => {
  const list = k[side], fact = side === 'good' ? k.above && k.weapons.length > 0 && t('above') : k.no_air && t('no_air');
  return h(`div.versus.${side === 'good' ? 'pro' : 'con'}`, h('h4', t(side)), fact && h('p.fact', fact), list.length ? h('div.chips', list.map(([id, why]) => chip(id, w(WHY[why])))) : !fact && h('p.quiet', t('none')));
};

export function unit(k) {
  const group = !!k.size, marks = [w(MOVES[k.moves]), w(BODY[k.body]), ...k.marks.map(m => w(MARKS[m]))].slice(group ? 1 : 0), p = facts.peoples.find(x => x.key === k.people);
  const counts = [k.brood > 1 && `${k.brood} ${w(COUNTS.brood)}`, k.holds > 0 && `${w(COUNTS.holds)} ${k.holds}`, k.crewed_by > 0 && `${k.crewed_by} ${w(COUNTS.crewed_by)}`, k.gives_room > 0 && `${t('gives')} ${k.gives_room} ${w(p.room).toLowerCase()}`, k.wets > 0 && `${w(COUNTS.wets)}: ${k.wets} ${t('tiles')}`].filter(Boolean);
  const goes = facts.kinds.filter(x => x.fused_of.includes(k.key)).map(x => x.key), opens = facts.kinds.filter(x => x.needs.includes(k.key)).map(x => x.key), studies = facts.upgrades.filter(u => u.at === k.key), stats = [
    meter(t('hp'), k.hp, most(group, x => x.hp)), k.shield > 0 && meter(t('shield'), k.shield, most(group, x => x.shield)), meter(t('armour'), k.armour, most(false, x => x.armour)),
    k.speed > 0 && meter(t('speed'), k.speed, most(false, x => x.speed), t('tiles_s')), meter(t('sight'), k.sight, most(false, x => x.sight), t('tiles')), meter(t('height'), k.height, most(group, x => x.height), 'm')];
  return [h('header.title', h('p.kicker', w(p.name)), h('h1', w(k.name)), h('p.about', w(k.about)), price(k), h('ul.marks', [...marks, ...counts, group && `${t('footprint')}: ${k.size.join(' × ')} ${t('tiles')}`].filter(Boolean).map(m => h('li', m)))),
    h('dl.meters', stats),
    (!group || k.weapons.length > 0) && block(t('weapons'), k.weapons.length ? h('div.weapons', same(k.weapons).map(weapon)) : h('p.quiet', t('unarmed'))),
    k.weapons.length > 0 && !k.marks.includes('worker') && h('section', versus(k, 'good'), versus(k, 'bad'), h('p.quiet.small', t('odds'))),
    k.abilities.length > 0 && block(t('abilities'), k.energy > 0 && h('p.quiet', `${k.energy} ${t('energy')}`), k.abilities.map(a => ability(able.get(a)))),
    k.fused_of.length > 0 && block(t('fused_of'), recipe(k)),
    block(t('place'), k.made_by ? row(t(group ? 'built_by' : 'made_by'), [k.made_by]) : k.fused_of.length ? null : h('p.quiet', t('becomes')), row(t('needs'), k.needs), row(t('makes'), k.makes.filter(x => group || !kinds.get(x).size)), row(t('opens'), opens), row(t('parts_of'), goes)),
    studies.length > 0 && block(t('studies'), studies.map(upgrade))].filter(Boolean);
}
/** Two equal turrets are shown once. */
function same(list) { const seen = new Set(); return list.filter(x => { const s = JSON.stringify(x); return !seen.has(s) && seen.add(s); }); }
/** Shard + shard. */
export const recipe = k => h('div.recipe', k.fused_of.map((id, i) => [i > 0 && h('span.plus', '+'), h('a', { href: `#/${id}`, title: name(id), 'aria-label': name(id) }, pic(id))]), h('span.plus', '='), h('a.whole', { href: `#/${k.key}` }, pic(k.key), h('span', name(k.key))));
