// Makes the creatures' GLBs ready for the game, in place: node art/ship.mjs [id ...]
// Blender writes curves with flipped rotation signs, which whirl for a moment, and many channels that never move.
// Out come straight lines between the keys (15 a second) and neighbours with the same sign. A channel that no clip moves is left out;
// one that any clip moves is in EVERY clip (one key where it rests), because Bevy does not put a bone back by itself.
import fs from 'node:fs';
import path from 'node:path';
import { readGlb, readAccessor } from '../viewer/pack.mjs';
const dir = path.join(import.meta.dirname, '../assets/models'), COMPS = { SCALAR: 1, VEC2: 2, VEC3: 3, VEC4: 4, MAT4: 16 };
const ids = process.argv.slice(2).length ? process.argv.slice(2) : fs.readdirSync(dir).filter(f => f.endsWith('.glb')).map(f => f.slice(0, -4));
let before = 0, after = 0;
for (const id of ids) {
  const file = path.join(dir, id + '.glb'), buf = fs.readFileSync(file), { json, bin } = readGlb(buf); before += buf.length;
  if (json.asset.extras?.shipped) { after += buf.length; continue; }
  const accessors = [], views = [], parts = [], seen = new Map(); let at = 0;
  const put = (meta, data, target) => {
    const bytes = Buffer.from(data.buffer, data.byteOffset, data.byteLength), key = JSON.stringify(meta) + bytes.toString('latin1');
    if (seen.has(key)) return seen.get(key);
    const pad = (4 - bytes.length % 4) % 4; views.push({ buffer: 0, byteOffset: at, byteLength: bytes.length, ...(target && { target }) });
    parts.push(bytes, Buffer.alloc(pad)); at += bytes.length + pad; accessors.push({ bufferView: views.length - 1, ...meta }); seen.set(key, accessors.length - 1); return accessors.length - 1;
  };
  const copy = (i, target) => { const { bufferView, byteOffset, ...meta } = json.accessors[i]; return put(meta, readAccessor(json, bin, i), target); };
  for (const m of json.meshes) for (const p of m.primitives) { for (const k in p.attributes) p.attributes[k] = copy(p.attributes[k], 34962); if (p.indices !== undefined) p.indices = copy(p.indices, 34963); }
  for (const s of json.skins || []) if (s.inverseBindMatrices !== undefined) s.inverseBindMatrices = copy(s.inverseBindMatrices);
  const moved = new Map(), clips = [];
  for (const a of json.animations || []) {
    const have = new Map(); clips.push([a, have]);
    for (const c of a.channels) {
      const s = a.samplers[c.sampler], n = COMPS[json.accessors[s.output].type], t = readAccessor(json, bin, s.input), raw = readAccessor(json, bin, s.output), cubic = s.interpolation === 'CUBICSPLINE';
      let v = new Float32Array(t.length * n); for (let k = 0; k < t.length; k++) for (let j = 0; j < n; j++) v[k * n + j] = raw[(cubic ? (3 * k + 1) : k) * n + j];
      if (n === 4) for (let k = 1; k < t.length; k++) { let d = 0; for (let j = 0; j < 4; j++) d += v[k * 4 + j] * v[k * 4 - 4 + j]; if (d < 0) for (let j = 0; j < 4; j++) v[k * 4 + j] *= -1; }
      const node = json.nodes[c.target.node], rest = node[c.target.path] || { translation: [0, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1] }[c.target.path];
      const eps = 2e-5, still = v.every((x, i) => Math.abs(x - v[i % n]) < eps);
      const sign = n === 4 && rest.reduce((q, x, j) => q + x * v[j], 0) < 0 ? -1 : 1;
      const key = c.target.node + ' ' + c.target.path;
      if (!(still && rest.every((x, j) => Math.abs(x - sign * v[j]) < eps))) moved.set(key, { target: c.target, rest });
      have.set(key, still ? [new Float32Array([0]), v.slice(0, n)] : [t, v]);
    }
  }
  for (const [a, have] of clips) {
    const samplers = [], channels = [];
    for (const [key, { target, rest }] of moved) {
      const [time, v] = have.get(key) || [new Float32Array([0]), new Float32Array(rest)], n = rest.length;
      const input = put({ componentType: 5126, count: time.length, type: 'SCALAR', min: [time[0]], max: [time[time.length - 1]] }, time);
      samplers.push({ input, output: put({ componentType: 5126, count: time.length, type: n === 4 ? 'VEC4' : 'VEC3' }, v), interpolation: 'LINEAR' }); channels.push({ sampler: samplers.length - 1, target });
    }
    a.samplers = samplers; a.channels = channels;
  }
  json.asset.extras = { ...json.asset.extras, shipped: 1 }; json.accessors = accessors; json.bufferViews = views; json.buffers = [{ byteLength: at }];
  let j = Buffer.from(JSON.stringify(json)); j = Buffer.concat([j, Buffer.alloc((4 - j.length % 4) % 4, 32)]);
  const h = Buffer.alloc(20); h.writeUInt32LE(0x46546c67, 0); h.writeUInt32LE(2, 4); h.writeUInt32LE(28 + j.length + at, 8); h.writeUInt32LE(j.length, 12); h.writeUInt32LE(0x4e4f534a, 16);
  const b = Buffer.alloc(8); b.writeUInt32LE(at, 0); b.writeUInt32LE(0x004e4942, 4); const out = Buffer.concat([h, j, b, ...parts]); fs.writeFileSync(file, out); after += out.length;
}
console.log(`${ids.length} creatures: ${(before / 1e6).toFixed(1)} -> ${(after / 1e6).toFixed(1)} MB`);
