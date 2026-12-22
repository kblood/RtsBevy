// How a people plays, and its tech tree, drawn from the rules.
import { chip, facts, h, kinds, link, name, num, pic, price, state, t, w } from './dom.js';
import { recipe, upgrade } from './unit.js';

/** A paragraph of the manual: [[key|name]] becomes a link. */
const words = text => text.split(/(\[\[.*?\]\])/).map(s => { const m = /^\[\[(.*?)\|(.*?)\]\]$/.exec(s); return m ? h('a', { href: link(m[1]) }, m[2]) : s; });

/** How many buildings must stand one after the other before this one. */
export function depth(id, seen = []) { const k = kinds.get(id); return seen.includes(id) ? 0 : Math.max(0, ...k.needs.map(n => 1 + depth(n, [...seen, id]))); }

function tree(p) {
  const own = facts.kinds.filter(k => k.people === p.key && k.size), rows = []; for (const k of own) (rows[depth(k.key)] ||= []).push(k);
  const box = h('div.tree'), lines = document.createElementNS('http://www.w3.org/2000/svg', 'svg'), card = new Map(); lines.setAttribute('aria-hidden', 'true');
  rows.forEach((list, i) => {
    // main building first; those that neither make units nor open anything stand together in a stack at the end
    const units = k => k.makes.some(m => !kinds.get(m).size), small = k => !units(k) && !own.some(x => x.needs.includes(k.key)); list.sort((a, b) => b.marks.includes('main') - a.marks.includes('main'));
    const make = k => {
      const makes = k.makes.filter(m => !kinds.get(m).size), e = h('div.node', h('a.head', { href: link(k.key) }, pic(k.key), h('span', h('b', name(k.key)), price(k))),
        makes.length > 0 && h('ul', makes.map(m => { const u = kinds.get(m), more = u.needs.filter(n => n !== k.key); return h('li', h('a', { href: link(m) }, pic(m), h('span', name(m), more.length > 0 && h('small', `${t('needs')} ${more.map(name).join(', ')}`)))); })),
        k.key === 'reef' && h('p.quiet', t('becomes')));
      card.set(k.key, e); return e;
    };
    const rest = list.filter(small); box.append(h('div.step', i === 0 && h('p.stepname', t('start')), list.filter(k => !small(k)).map(make), rest.length > 0 && h('div.stack', rest.map(make))));
  });
  box.prepend(lines);
  const draw = () => {
    if (!box.isConnected) return watch.disconnect(); const b = box.getBoundingClientRect(); lines.setAttribute('viewBox', `0 0 ${b.width} ${b.height}`); lines.replaceChildren();
    for (const k of own) for (const n of k.needs) {
      const a = card.get(n)?.getBoundingClientRect(), c = card.get(k.key).getBoundingClientRect(); if (!a) continue;
      const x = a.left + a.width / 2 - b.left, y = a.bottom - b.top, u = c.left + c.width / 2 - b.left, v = c.top - b.top, m = Math.max(18, (v - y) / 2), path = document.createElementNS('http://www.w3.org/2000/svg', 'path');
      path.setAttribute('d', `M${x} ${y}C${x} ${y + m} ${u} ${v - m} ${u} ${v}`); lines.append(path);
    }
  };
  const watch = new ResizeObserver(draw); watch.observe(box); return box;
}

export function people(p) {
  const units = facts.kinds.filter(k => k.people === p.key && !k.size), big = [...units].sort((a, b) => b.height - a.height), crowd = [big[4], big[2], big[0], big[1], big[3]], fused = units.filter(k => k.fused_of.length), ups = facts.upgrades.filter(u => u.people === p.key);
  return [h('header.hero', h('div.crowd', { 'aria-hidden': 'true' }, crowd.map(k => pic(k.key))), h('div', h('p.kicker', t('play_as')), h('h1', w(p.name)), h('p.about', w(p.about)), h('a.button', { href: `#/sizes/${p.key}/units` }, t('look')))),
    p.key === 'Brine' && h('div.tide', { role: 'img', 'aria-label': `${t('tide')}: ${facts.tide.low} ${t('s')} ${t('low')}, ${facts.tide.high} ${t('s')} ${t('high')}` }, h('span', { style: { 'flex-grow': facts.tide.low } }, `${num(facts.tide.low)} ${t('s')} ${t('low')}`), h('span.flood', { style: { 'flex-grow': facts.tide.high } }, `${num(facts.tide.high)} ${t('s')} ${t('high')}`)),
    h('div.manual', p.manual.map(s => h('section', h('h2', w(s.title)), s.text[state.l].map(x => h('p', words(x)))))),
    p.key === 'Vit' && h('section.wide', h('h2', t('focus')), h('div.three', facts.focus.map(f => h('div.ability', h('h4', w(f.name)), h('p', w(f.about)))))),
    fused.length > 0 && h('section.wide', h('h2', t('fusing')), h('div.recipes', fused.map(k => h('div', recipe(k), h('p.quiet', `${t('needs')} ${k.needs.map(name).join(', ')}`))))),
    h('section.wide', h('h2', t('tree')), h('p.quiet', t('tree_note')), tree(p)),
    h('section.wide', h('h2', t('studies')), h('div.studies', [...new Set(ups.map(u => u.at))].map(at => h('div', chip(at), ups.filter(u => u.at === at).map(upgrade)))))].filter(Boolean);
}
