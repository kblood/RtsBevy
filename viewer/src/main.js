// The page: where one is (after the # in the address), the language, the player's colour.
import { Stage } from './stage.js';
import { CLIPS } from './text.js';
import { facts, h, kinds, link, name, num, pic, state, t, w } from './dom.js';
import { unit } from './unit.js';
import { people } from './people.js';

const $ = id => document.getElementById(id), keep = { get: k => { try { return localStorage.getItem(`sg.${k}`); } catch { return null; } }, set: (k, v) => { try { localStorage.setItem(`sg.${k}`, v); } catch { /* a page from the disk may not */ } } };
let stage = null, where = {}, actor = null, colour = keep.get('colour') || 0; state.l = (keep.get('l') ?? +/^(da|nb|nn|no)/.test(navigator.language || '')) * 1;
try { stage = new Stage($('canvas')); } catch (e) { console.error(e); document.body.dataset.flat = ''; }

const hex = c => '#' + c.map(x => Math.round(x * 255).toString(16).padStart(2, '0')).join(''), rgb = s => [1, 3, 5].map(i => parseInt(s.slice(i, i + 2), 16) / 255);
function paint(c) { colour = c; keep.set('colour', c); const own = String(c).startsWith('#'), v = own ? rgb(c) : facts.colours[c] || facts.colours[0]; document.body.style.setProperty('--team', hex(v)); stage?.colour(v); for (const b of document.querySelectorAll('.swatch')) b.setAttribute('aria-pressed', b.dataset.c === String(c) || (b.dataset.c === 'own' && own)); }

/** '#/mule', '#/sizes/Brine/units', '#/people/Vit' */
function parse() {
  const [a, b, c] = location.hash.replace(/^#\/?/, '').split('/').map(decodeURIComponent), known = p => facts.peoples.some(x => x.key === p);
  if (a === 'sizes') return { view: 'sizes', people: known(b) ? b : 'all', what: ['units', 'buildings', 'both'].includes(c) ? c : 'units' }; if (a === 'people') return { view: 'people', people: known(b) ? b : 'Rig' };
  const k = kinds.get(a) || kinds.get('landship'); return { view: 'codex', id: k.key, people: k.people };
}
const tabs = (label, list) => h('div.tabs', { role: 'group', 'aria-label': label }, list.map(([href, text, on]) => h('a', { href, 'aria-current': on ? 'true' : null }, text)));
const byPeople = (all, href) => [...facts.peoples.map(p => [href(p.key), w(p.name), where.people === p.key]), ...(all ? [[href('all'), t('all'), where.people === 'all']] : [])];

function head() {
  const at = p => (p === 'all' ? 'Rig' : p), first = p => (where.people === p && where.id) || { Rig: 'landship', Brine: 'leviathan', Vit: 'aurora' }[p];
  $('top').replaceChildren(h('a.brand', { href: link('landship') }, h('i'), h('span', 'Salt & Glow')),
    h('nav.views', [['codex', link(first(at(where.people))), 'codex'], ['sizes', `#/sizes/${where.people}/units`, 'sizes'], ['people', `#/people/${at(where.people)}`, 'peoples']].map(([v, href, text]) => h('a', { href, 'aria-current': where.view === v ? 'page' : null }, t(text)))),
    h('div.lang', { role: 'group', 'aria-label': 'Language / Sprog' }, ['English', 'Dansk'].map((n, i) => h('button', { type: 'button', lang: ['en', 'da'][i], 'aria-pressed': String(state.l === i), onclick: () => { state.l = i; keep.set('l', i); draw(true); } }, n))));
  $('foot').replaceChildren(h('p', t('made')), h('details', h('summary', t('licences')), h('pre', $('licence').textContent)));
}
function swatches() {
  const own = String(colour).startsWith('#'), pick = h('input', { type: 'color', value: own ? colour : '#b06cf0', 'aria-label': t('own_colour'), oninput: e => paint(e.target.value) });
  return h('div.swatches', { role: 'group', 'aria-label': t('colour') }, facts.colours.map((c, i) => h('button.swatch', { type: 'button', 'data-c': i, style: { '--c': hex(c) }, 'aria-label': `${t('colour')} ${i + 1}`, onclick: () => paint(i) })), h('label.swatch.own', { 'data-c': 'own', title: t('own_colour') }, pick));
}
function roster() {
  const cell = k => h('a.cell', { href: link(k.key), 'aria-current': k.key === where.id ? 'true' : null }, pic(k.key), h('span', w(k.name))), own = facts.kinds.filter(k => k.people === where.people);
  $('roster').replaceChildren(tabs(t('peoples'), byPeople(false, p => link({ Rig: 'landship', Brine: 'leviathan', Vit: 'aurora' }[p]))), h('div.cells', h('h2', t('units')), own.filter(k => !k.size).map(cell), h('h2', t('buildings')), own.filter(k => k.size).map(cell)));
  const now = $('roster').querySelector('[aria-current=true].cell'), box = $('roster').querySelector('.cells'); if (now) { box.scrollLeft = now.offsetLeft - box.clientWidth / 2 + 40; box.scrollTop = now.offsetTop - box.clientHeight / 2; }
}
const wait = (text, part) => { const e = $('wait'); e.hidden = !text; if (text) e.replaceChildren(h('span', text), part !== undefined && h('span.bar', { style: { '--part': `${part * 100}%` } })); };

async function showOne(k) {
  const clips = k.clips, buttons = new Map(), press = n => buttons.forEach((b, c) => b.setAttribute('aria-pressed', String(c === n)));
  for (const c of Object.keys(CLIPS)) if (clips.includes(c)) buttons.set(c, h('button', { type: 'button', 'aria-pressed': String(c === 'idle'), onclick: () => { actor?.play(c); press(c); } }, w(CLIPS[c])));
  const turn = h('button.icon', { type: 'button', 'aria-pressed': String(!!stage?.spin), onclick: e => { stage.spin = !stage.spin; e.currentTarget.setAttribute('aria-pressed', String(stage.spin)); } }, t('turn'));
  const slow = h('button.icon', { type: 'button', 'aria-pressed': String((stage?.rate || 1) < 1), onclick: e => { stage.rate = (stage.rate || 1) < 1 ? 1 : .25; if (actor) actor.rate = stage.rate; e.currentTarget.setAttribute('aria-pressed', String(stage.rate < 1)); } }, t('slow'));
  $('tools').replaceChildren(h('div.clips', [...buttons.values()]), h('div.side', swatches(), turn, slow)); $('canvas').setAttribute('aria-label', `${w(k.name)}. ${t('hint')}`); $('labels').replaceChildren(h('p.hint', t('hint'))); stage && (stage.after = null); if (!stage) return;
  const slowly = setTimeout(() => wait(t('loading')), 250); try { const a = await stage.one(k.key, k.people, k.moves === 'Flies'); if (a) { actor = a; a.after = press; press('idle'); } wait(''); } catch (e) { console.error(e); wait(t('failed')); } clearTimeout(slowly);
}
async function showRow() {
  const list = facts.kinds.filter(k => (where.people === 'all' || k.people === where.people) && (where.what === 'both' || !!k.size === (where.what === 'buildings')));
  $('tools').replaceChildren(h('div.side', tabs(t('peoples'), byPeople(true, p => `#/sizes/${p}/${where.what}`)), tabs(t('sizes'), ['units', 'buildings', 'both'].map(x => [`#/sizes/${where.people}/${x}`, t(x), where.what === x])), swatches()));
  $('canvas').setAttribute('aria-label', t('hint_row')); $('labels').replaceChildren(); if (!stage) return; stage.after = null; wait(t('loading'), 0);
  const row = await stage.row(list.map(k => ({ id: k.key, flies: k.moves === 'Flies' })), where.people, part => wait(t('loading'), part)); if (!row) return; wait('');
  const tags = row.map(a => { const k = kinds.get(a.id); return h('a', { href: link(a.id), tabindex: -1 }, h('b', w(k.name)), h('small', `${num(k.height)} m`)); }); $('labels').replaceChildren(h('p.hint', t('hint_row')), ...tags); let wide = [];
  stage.after = () => { // names under the feet; where two would touch, the one behind steps down a line
    if (wide.length !== tags.length) wide = tags.map(e => e.offsetWidth); const ends = [-1e9, -1e9, -1e9], full = stage.canvas.clientWidth;
    row.forEach((a, i) => { const [x, y] = stage.spot(a.root.position.x, 0, a.deep / 2), half = wide[i] / 2 + 5, e = tags[i], line = ends.findIndex(v => v < x - half), on = line >= 0 && x > -half && x < full + half; e.style.visibility = on ? 'visible' : 'hidden'; if (on) { ends[line] = x + half; e.style.transform = `translate(${x}px, ${y + 8 + line * 36}px) translateX(-50%)`; } });
  };
}
function draw(again) {
  const old = where; where = parse(); state.people = where.people === 'all' ? 'Rig' : where.people; document.documentElement.lang = ['en', 'da'][state.l]; Object.assign(document.body.dataset, { view: where.view, people: where.people }); head();
  if (where.view === 'codex') { const k = kinds.get(where.id); roster(); $('page').replaceChildren(...unit(k)); $('page').scrollTop = 0; showOne(k); document.title = `${name(k.key)} - Salt & Glow`; }
  else if (where.view === 'sizes') { $('roster').replaceChildren(); $('page').replaceChildren(); showRow(); document.title = `${t('sizes')} - Salt & Glow`; }
  else { $('roster').replaceChildren(tabs(t('peoples'), byPeople(false, p => `#/people/${p}`))); const p = facts.peoples.find(x => x.key === where.people); $('page').replaceChildren(...people(p)); document.title = `${w(p.name)} - Salt & Glow`; }
  paint(colour); if (!again && (where.view !== old.view || where.view === 'people')) scrollTo(0, 0);
}
addEventListener('hashchange', () => draw(false)); draw(true);
globalThis.viewer = { stage, get actor() { return actor; }, facts };
