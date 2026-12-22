#!/usr/bin/env node
// Builds viewer/dist: index.html with all code and words inside, models/<id>.js (packed) and pictures/<people>.js.
//   node viewer/build.mjs [codex.json] [--page]     look at it: open viewer/dist/index.html, or put the folder on any web server
// --page: only index.html, when no model has changed. Without a file it runs `cargo run -p sg-rules --example codex` (set CARGO_TARGET_DIR and CARGO_HOME as usual). Needs three and esbuild
// in node_modules here or in a neighbouring project. Stops if a model, clip or word is missing.
import fs from 'node:fs'; import path from 'node:path'; import { execFileSync } from 'node:child_process'; import { fileURLToPath, pathToFileURL } from 'node:url';
import { packGlb, repairGlb } from './pack.mjs'; import { thumb } from './thumbs.mjs'; import { matches } from './odds.mjs';
import * as words from './src/text.js';

const here = path.dirname(fileURLToPath(import.meta.url)), root = path.resolve(here, '..'), dev = path.resolve(root, '..'), dist = path.join(here, 'dist'), at = (...p) => path.join(root, ...p), read = f => fs.readFileSync(f, 'utf8');
/** An installed package here or in a neighbouring project (only read); the newest. */
function installed(name, test) {
  const found = [root, ...fs.readdirSync(dev).map(d => path.join(dev, d))].map(d => path.join(d, 'node_modules', name)).filter(p => fs.existsSync(path.join(p, 'package.json')) && fs.existsSync(path.join(p, test)))
    .map(p => ({ p, v: JSON.parse(read(path.join(p, 'package.json'))).version })).sort((a, b) => b.v.localeCompare(a.v, 'en', { numeric: true }));
  if (!found.length) throw new Error(`${name} was not found in any node_modules`); return found[0];
}
const load = async f => { const m = await import(pathToFileURL(f).href); return m.default || m; };

/** What the game says, made ready for the page. Throws with a list of everything that does not fit. */
export function facts() {
  const given = process.argv.slice(2).find(a => a.endsWith('.json'));
  const c = JSON.parse(given ? read(given) : execFileSync('cargo', ['run', '-q', '-p', 'sg-rules', '--example', 'codex', '--offline', '-j', '3'], { cwd: root, stdio: ['ignore', 'pipe', 'inherit'], maxBuffer: 1 << 26 }).toString());
  const wrong = [], word = (table, key, of) => { const w = words[table][key]; if (!w || !w[0] || !w[1]) wrong.push(`no words for ${table}.${key} (${of})`); }, by = new Map(c.kinds.map(k => [k.key, k])), able = new Map(c.abilities.map(a => [a.key, a]));
  const colours = /COLOURS[^=]*=\s*\[([\s\S]*?)\];/.exec(read(at('crates', 'sg-view', 'src', 'shared.rs')))?.[1].match(/srgb\(([^)]*)\)/g)?.map(s => s.slice(5, -1).split(',').map(Number)); if (!colours?.length) wrong.push("no players' colours in sg-view"); c.colours = colours;
  for (const k of c.kinds) {
    for (const f of ['name', 'about']) if (!k[f]?.[0] || !k[f]?.[1]) wrong.push(`${k.key}: no ${f}`); word('MOVES', k.moves, k.key); word('BODY', k.body, k.key); word('VERSUS', k.body, k.key); for (const m of k.marks) word('MARKS', m, k.key); for (const a of k.abilities) if (!able.has(a)) wrong.push(`${k.key}: unknown ability ${a}`);
    for (const w of k.weapons) { word('SHOTS', w.shot, k.key); if (w.afflicts) word('AILS', w.afflicts.what, k.key); if (w.bonus) word('VERSUS', w.bonus.body, k.key); if (w.when !== 'Always') word('T', w.when, k.key); }
    const glb = at('assets', 'models', `${k.key}.glb`), json = glb.replace(/glb$/, 'json'); if (!fs.existsSync(glb) || !fs.existsSync(json)) { wrong.push(`${k.key}: no model`); continue; }
    const s = JSON.parse(read(json)), buf = fs.readFileSync(glb), g = JSON.parse(buf.subarray(20, 20 + buf.readUInt32LE(12)).toString()), real = (g.animations || []).map(a => a.name); k.height = s.height; k.clips = Object.keys(s.clips); k.model = glb;
    for (const n of k.clips) { word('CLIPS', n, k.key); if (!real.includes(n)) wrong.push(`${k.key}: clip ${n} is not in the model`); } for (const n of real) if (!k.clips.includes(n)) wrong.push(`${k.key}: clip ${n} is not in its json`);
    if (!g.materials.some(m => m.name === 'team')) wrong.push(`${k.key}: nothing in the player's colour`);
  }
  for (const f of fs.readdirSync(at('assets', 'models'))) if (f.endsWith('.glb') && !by.has(f.slice(0, -4)) && !f.startsWith('life_')) console.warn(`not in the rules: ${f}`);
  for (const u of c.upgrades) for (const f of ['name', 'about']) if (!u[f]?.[0] || !u[f]?.[1]) wrong.push(`${u.key}: no ${f}`);
  const odds = matches(c.kinds); for (const k of c.kinds) Object.assign(k, odds[k.key]);
  for (const p of c.peoples) p.manual = manual(p.key.toLowerCase(), c, by, able, wrong);
  if (wrong.length) throw new Error('\n  ' + wrong.join('\n  ')); return c;
}

/** docs/manual/<people>.md, see the README there. Gives [{ title: [en, da], text: [[..], [..]] }] with names as [[key|name]]. */
function manual(id, c, by, able, wrong) {
  const out = []; let now;
  const fill = (text, l) => text.replace(/\{([^}]*)\}/g, (_, what) => {
    const [a, b] = what.split('.'), k = by.get(a), num = v => (typeof v === 'number' ? String(v).replace('.', l ? ',' : '.') : undefined);
    const got = !b ? k && `[[${a}|${k.name[l]}]]` : k ? num(k[b]) : a === 'ability' ? able.get(b)?.name[l] : a === 'upgrade' ? c.upgrades.find(u => u.key === b)?.name[l] : a === 'focus' ? c.focus.find(f => f.key === b)?.name[l] : a === 'age' ? c.ages[b]?.[l] : a === 'tide' ? num(c.tide[b]) : undefined;
    if (got === undefined) wrong.push(`docs/manual/${id}.md: {${what}} is unknown`); return got;
  });
  for (const line of read(at('docs', 'manual', `${id}.md`)).split(/\r?\n/)) {
    const h = /^## (.*?) \| (.*)$/.exec(line), t = /^(en|da): (.*)$/.exec(line); if (h) out.push(now = { title: [h[1], h[2]], text: [[], []] }); else if (t && now) now.text[+(t[1] === 'da')].push(fill(t[2], +(t[1] === 'da'))); else if (line.trim()) wrong.push(`docs/manual/${id}.md: "${line.slice(0, 40)}"`);
  }
  for (const s of out) if (!s.text[0].length || s.text[0].length !== s.text[1].length) wrong.push(`docs/manual/${id}.md: "${s.title[0]}" is not in both languages`); return out;
}

async function main() {
  const three = installed('three', 'examples/jsm/loaders/GLTFLoader.js'), esbuild = await load(path.join(installed('esbuild', 'lib/main.js').p, 'lib', 'main.js')), c = facts();
  const THREE = await import(pathToFileURL(path.join(three.p, 'build', 'three.module.js')).href), { GLTFLoader } = await import(pathToFileURL(path.join(three.p, 'examples', 'jsm', 'loaders', 'GLTFLoader.js')).href); globalThis.self = globalThis;
  const quick = process.argv.includes('--page') && fs.existsSync(path.join(dist, 'pictures')); if (!quick) fs.rmSync(dist, { recursive: true, force: true }); for (const d of ['models', 'pictures']) fs.mkdirSync(path.join(dist, d), { recursive: true });
  const pictures = {}; let packed = 0;
  for (const k of c.kinds) {
    if (quick) { delete k.model; continue; }
    const { glb } = repairGlb(fs.readFileSync(k.model)), p = packGlb(glb).packed; delete k.model; fs.writeFileSync(path.join(dist, 'models', `${k.key}.js`), `SG_MODEL(${JSON.stringify(k.key)},"${p.toString('base64')}")`); packed += p.length;
    const gltf = await new Promise((ok, no) => new GLTFLoader().parse(glb.buffer.slice(glb.byteOffset, glb.byteOffset + glb.length), '', ok, no)), t = thumb(THREE, gltf); (pictures[k.people] ||= {})[k.key] = [t.picture.toString('base64'), t.mask.toString('base64')];
  }
  for (const [p, all] of Object.entries(pictures)) fs.writeFileSync(path.join(dist, 'pictures', `${p}.js`), `SG_PICTURES(${JSON.stringify(all)})`);
  const src = path.join(here, 'src'), out = await esbuild.build({ entryPoints: [path.join(src, 'main.js')], bundle: true, minify: true, write: false, format: 'iife', target: 'es2021', legalComments: 'none', charset: 'utf8', logLevel: 'warning',
    plugins: [{ name: 'three', setup(b) { b.onResolve({ filter: /^three($|\/)/ }, a => ({ path: a.path === 'three' ? path.join(three.p, 'build', 'three.module.js') : path.join(three.p, 'examples', 'jsm', a.path.replace(/^three\/addons\//, '')) })); } }] });
  const licence = `three.js ${three.v} (https://threejs.org) and, inside it, fflate (Copyright (c) 2023 Arjun Barrett), both under the MIT licence:\n\n${read(path.join(three.p, 'LICENSE')).trim()}`;
  const parts = { '/*STYLE*/': read(path.join(src, 'style.css')), '/*DATA*/': JSON.stringify(c).replace(/</g, '\\u003c'), '/*LICENCE*/': licence.replace(/&/g, '&amp;').replace(/</g, '&lt;'), '/*CODE*/': out.outputFiles[0].text.replace(/<\/script/gi, '<\\/script').replace(/<!--/g, '<\\!--') };
  let html = read(path.join(src, 'index.html')); for (const [k, v] of Object.entries(parts)) html = html.replace(k, () => v); fs.writeFileSync(path.join(dist, 'index.html'), html);
  const kb = f => Math.round(fs.statSync(path.join(dist, f)).size / 1024); console.log(quick ? `index.html ${kb('index.html')} KiB` : `${c.kinds.length} models (${(packed / 1048576).toFixed(1)} MiB packed, about ${Math.round(packed / c.kinds.length / 1024)} KiB each, fetched one at a time), ${c.kinds.reduce((n, k) => n + k.clips.length, 0)} clips, ${c.upgrades.length} upgrades; index.html ${kb('index.html')} KiB, pictures ${Object.keys(pictures).map(p => kb(`pictures/${p}.js`)).join(' + ')} KiB; three ${three.v}`);
}
if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) await main();
