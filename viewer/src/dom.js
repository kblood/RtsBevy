// Small helpers for building the page, and what all its parts share.
import { T } from './text.js';
export const facts = JSON.parse(document.getElementById('facts').textContent), kinds = new Map(facts.kinds.map(k => [k.key, k])), able = new Map(facts.abilities.map(a => [a.key, a]));
export const state = { l: 0, people: 'Rig' };
/** h('p.note', { onclick }, 'text', child, [children]) */
export function h(what, attrs, ...kids) {
  const [tag, ...cls] = what.split('.'), e = document.createElement(tag || 'div'); if (cls.length) e.className = cls.join(' ');
  if (attrs && (typeof attrs !== 'object' || attrs instanceof Node || Array.isArray(attrs))) { kids.unshift(attrs); attrs = null; }
  for (const [k, v] of Object.entries(attrs || {})) if (v === undefined || v === null || v === false) continue; else if (k.startsWith('on')) e.addEventListener(k.slice(2), v); else if (k === 'style') for (const [n, x] of Object.entries(v)) e.style.setProperty(n, x); else e.setAttribute(k, v === true ? '' : v);
  e.append(...kids.flat(9).filter(k => k !== null && k !== undefined && k !== false && k !== '')); return e;
}
export const w = pair => pair[state.l], t = key => T[key][state.l], num = n => String(Math.round(n * 100) / 100).replace('.', state.l ? ',' : '.');
export const time = s => (s < 60 ? `${num(s)} ${t('s')}` : `${Math.floor(s / 60)}:${String(Math.round(s % 60)).padStart(2, '0')} min`);

const pictures = {}, asked = new Set();
globalThis.SG_PICTURES = all => { Object.assign(pictures, all); for (const e of document.querySelectorAll('.pic[data-id]')) if (!e.firstChild) paint(e); };
function paint(e) { const p = pictures[e.dataset.id]; if (!p) return; e.append(h('img', { src: `data:image/png;base64,${p[0]}`, alt: '' }), h('i', { style: { '--mask': `url(data:image/png;base64,${p[1]})` } })); }
/** The small picture of a kind; the mask on top gives it the player's colour. */
export function pic(id) {
  const e = h('span.pic', { 'data-id': id }), p = kinds.get(id).people; if (!asked.has(p)) { asked.add(p); document.head.append(h('script', { src: `pictures/${p}.js` })); } paint(e); return e;
}
export const link = id => `#/${id}`, name = id => w(kinds.get(id).name);
export const chip = (id, note) => h('a.chip', { href: link(id) }, pic(id), h('span', name(id), note && h('small', note)));
/** Icons for the two goods and the army supply. */
export function good(what, n) {
  const shape = { salt: '<path d="M8 1l5 5-2 8H5L3 6z"/><path d="M8 1v13M3 6h10" class="cut"/>', glow: '<circle cx="8" cy="8" r="5.2"/><circle cx="8" cy="8" r="2" class="cut"/>', room: '<path d="M2 13V5l6-3 6 3v8z"/><path d="M6 13V9h4v4" class="cut"/>', time: '<circle cx="8" cy="8" r="6"/><path d="M8 4.5V8l2.5 2" class="cut"/>' }[what];
  const e = h(`span.good.${what}`), title = { salt: w(facts.goods[0]), glow: w(facts.goods[1]), room: w(facts.peoples.find(p => p.key === state.people).room), time: t('time') }[what]; e.innerHTML = `<svg viewBox="0 0 16 16" role="img" aria-label="${title}">${shape}</svg>`; e.title = title; e.append(typeof n === 'number' ? num(n) : n); return e;
}
export function price(k) {
  if (k.fused_of?.length) return h('span.price', h('span.quiet', t('pays_parts')), good('room', k.room));
  return h('span.price', k.salt || k.glow ? [k.salt > 0 && good('salt', k.salt), k.glow > 0 && good('glow', k.glow)] : h('span.quiet', t('free')), k.room > 0 && good('room', k.room), k.time > 0 && good('time', time(k.time)));
}
