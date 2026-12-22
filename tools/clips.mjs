#!/usr/bin/env node
// Do the models have what the code asks of them? Reads the rows of sg-rules and every assets/models/<id>.glb with its .json.
//
//   node tools/clips.mjs           what is missing; exit code 1 when something is
//   node tools/clips.mjs --all     also what stands in for a clip that a model could do without
//   node tools/clips.mjs mule yard only these
import { existsSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const args = process.argv.slice(2);
const all = args.includes('--all');
const only = args.filter((a) => !a.startsWith('--'));

/** Every row of the three peoples: `u("mule", ...)` is a unit, `b("yard", ...)` a building. */
function rows() {
  const out = [];
  for (const people of ['rig', 'brine', 'vit']) {
    const text = readFileSync(join(ROOT, 'crates/sg-rules/src', `${people}.rs`), 'utf8');
    const starts = [...text.matchAll(/\b([a-z]+)\(\s*"(\w+)",\s*'/g)];
    starts.forEach((m, i) => {
      const row = text.slice(m.index, starts[i + 1]?.index);
      const can = [...row.matchAll(/\.can\([^[]*\[([^\]]*)\]/g)].flatMap((c) => c[1].split(',').map((a) => a.trim()).filter(Boolean));
      const building = m[1] === 'b';
      // All buildings of the Rigfolk drive.
      if (building && people === 'rig') can.push('Pack');
      out.push({ key: m[2], building, can, armed: row.includes('.arms('), worker: /worker = true/.test(row) });
    });
  }
  return out;
}

function glb(file) {
  const bytes = readFileSync(file);
  if (bytes.toString('latin1', 0, 4) !== 'glTF') throw new Error('not a GLB');
  const model = JSON.parse(bytes.toString('utf8', 20, 20 + bytes.readUInt32LE(12)));
  return {
    clips: new Set((model.animations ?? []).map((a) => a.name)),
    names: new Set((model.nodes ?? []).map((n) => n.name)),
  };
}

/** [name, must it be there, why] */
function wanted(row) {
  const list = [['idle', true], ['death', true]];
  if (row.building) list.push(['build', true, 'being built'], ['work', true, 'at work']);
  else list.push(['walk', true], ['spawn', true]);
  if (row.can.includes('Pack')) list.push(['walk', true, 'packed']);
  if (row.armed) list.push(['attack_a', true, 'armed']);
  if (row.can.includes('Set')) list.push(['set_idle', true, 'Set'], ['set_attack', row.armed, 'Set'], ['special', true, 'Set']);
  if (row.worker) list.push(['work', true, 'worker']);
  // Gestures: sg-figures shows `idle` without them.
  const gestures = row.can.filter((a) => !['Set', 'Pack', 'Flare', 'Grab'].includes(a));
  if (gestures.length) list.push(['special', false, gestures.join(', ')]);
  if (row.can.includes('Flare') || row.can.includes('Grab')) list.push(['attack_b', false, 'Flare or Grab']);
  return list;
}

let bad = 0;
let looked = 0;
const say = (key, what, serious) => {
  if (serious) bad += 1;
  if (serious || all) console.log(`${serious ? 'MISSING ' : 'does without '}${key}: ${what}`);
};
for (const row of rows().filter((r) => !only.length || only.includes(r.key))) {
  looked += 1;
  const file = (end) => join(ROOT, 'assets/models', `${row.key}.${end}`);
  if (!existsSync(file('glb')) || !existsSync(file('json'))) {
    say(row.key, 'the model or its .json', true);
    continue;
  }
  const model = glb(file('glb'));
  const sheet = JSON.parse(readFileSync(file('json'), 'utf8'));
  for (const [clip, must, why] of wanted(row)) {
    if (!model.clips.has(clip)) say(row.key, `clip ${clip}${why ? ` (${why})` : ''}`, must);
  }
  // Both files must speak of the same clips: sg-figures believes the .json.
  for (const clip of Object.keys(sheet.clips ?? {})) if (!model.clips.has(clip)) say(row.key, `clip ${clip} of the .json in the .glb`, true);
  for (const clip of model.clips) if (!sheet.clips?.[clip]) say(row.key, `clip ${clip} of the .glb in the .json`, true);
  for (const [name, attack] of Object.entries(sheet.attacks ?? {})) {
    if (attack.bone && !model.names.has(attack.bone)) say(row.key, `bone ${attack.bone} of ${name}`, true);
    if (!sheet.clips?.[name]) say(row.key, `clip of the attack ${name}`, true);
  }
  if (row.worker && !model.names.has('load')) say(row.key, 'bone load (what a worker carries)', true);
  if (row.building && row.armed && !model.names.has('turret')) say(row.key, 'bone turret (an armed building cannot turn round)', true);
  if (row.building && !model.names.has('lamp')) say(row.key, 'bone lamp', false);
  if (row.key === 'landship') for (const b of ['pawgun_l', 'pawgun_r']) if (!model.names.has(b)) say(row.key, `bone ${b}`, true);
}
console.log(`${looked} kinds, ${bad} missing`);
process.exitCode = bad ? 1 : 0;
