// Packs one GLB small (used by build.mjs, undone by src/unpack.js).
// Lossless in structure; float data is rounded to a fine grid (see STEP), which is far below what an eye can see:
//  - animation channels that never leave the rest pose are dropped, other constant channels keep one key
//  - equal accessors are stored once
//  - numbers are stored as differences, split into byte planes, so that deflate works well
import zlib from 'node:zlib';

const COMPS = { SCALAR: 1, VEC2: 2, VEC3: 3, VEC4: 4, MAT4: 16 };
const TYPED = { 5120: Int8Array, 5121: Uint8Array, 5122: Int16Array, 5123: Uint16Array, 5125: Uint32Array, 5126: Float32Array };
const STEP = { translation: 2 ** -15, rotation: 2 ** -15, scale: 2 ** -14, tangent: 2 ** -9, POSITION: 2 ** -15, NORMAL: 2 ** -9, WEIGHTS_0: 2 ** -12 };

export function readGlb(buf) {
  if (buf.readUInt32LE(0) !== 0x46546c67) throw new Error('not a GLB');
  const jl = buf.readUInt32LE(12), json = JSON.parse(buf.subarray(20, 20 + jl).toString('utf8'));
  const bin = buf.subarray(20 + jl + 8, 20 + jl + 8 + buf.readUInt32LE(20 + jl));
  return { json, bin };
}

export function readAccessor(json, bin, i) {
  const a = json.accessors[i], v = json.bufferViews[a.bufferView], T = TYPED[a.componentType], n = COMPS[a.type], size = T.BYTES_PER_ELEMENT;
  if (a.sparse) throw new Error('sparse accessor');
  const from = (v.byteOffset || 0) + (a.byteOffset || 0), stride = v.byteStride || n * size, out = new T(a.count * n);
  const dv = new DataView(bin.buffer, bin.byteOffset, bin.byteLength);
  const get = { 5120: 'getInt8', 5121: 'getUint8', 5122: 'getInt16', 5123: 'getUint16', 5125: 'getUint32', 5126: 'getFloat32' }[a.componentType];
  for (let k = 0; k < a.count; k++) for (let c = 0; c < n; c++) out[k * n + c] = dv[get](from + k * stride + c * size, true);
  return out;
}

/**
 * Blender's glTF export flips the sign of single rotation keys (q and -q are the same turn), and of some curve handles. Between two
 * such keys a CUBICSPLINE runs through zero, and the bone whirls round for one key step. This gives neighbours the same sign again.
 * Returns a corrected copy of the GLB; the keys' turns themselves stay the same.
 */
export function repairGlb(source) {
  const buf = Buffer.from(source), { json, bin } = readGlb(buf), done = new Set(); let flips = 0, handles = 0;
  for (const a of json.animations || []) for (const c of a.channels) {
    const s = a.samplers[c.sampler]; if (c.target.path !== 'rotation' || done.has(s.output)) continue; done.add(s.output);
    const acc = json.accessors[s.output], view = json.bufferViews[acc.bufferView]; if (acc.componentType !== 5126) continue;
    const t = readAccessor(json, bin, s.input), q = readAccessor(json, bin, s.output), cubic = s.interpolation === 'CUBICSPLINE', w = cubic ? 12 : 4, mid = cubic ? 4 : 0;
    for (let k = 0; k < t.length; k++) {
      const v = k * w + mid;
      if (cubic) for (const [at, dt] of [[k * w, k ? t[k - 1] - t[k] : 0], [k * w + 8, k + 1 < t.length ? t[k + 1] - t[k] : 0]]) {
        let d = 0; const hand = [0, 1, 2, 3].map(i => q[v + i] + q[at + i] * dt / 3); for (let i = 0; i < 4; i++) d += hand[i] * q[v + i];
        if (dt && d < 0) { handles++; for (let i = 0; i < 4; i++) q[at + i] = (-hand[i] - q[v + i]) * 3 / dt; }
      }
      if (k) { let d = 0; for (let i = 0; i < 4; i++) d += q[v + i] * q[v - w + i]; if (d < 0) { flips++; for (let i = 0; i < w; i++) q[k * w + i] *= -1; } }
    }
    const from = (view.byteOffset || 0) + (acc.byteOffset || 0); for (let i = 0; i < q.length; i++) bin.writeFloatLE(q[i], from + i * 4);
  }
  return { glb: buf, flips, handles };
}

const zig = x => (x < 0 ? -2 * x - 1 : 2 * x);
/** Whole numbers -> differences to the value `n` places before -> zigzag -> byte planes. First byte: how many planes. */
function planes(ints, n) {
  const z = new Array(ints.length); let top = 0;
  for (let i = 0; i < ints.length; i++) { z[i] = zig(ints[i] - (i >= n ? ints[i - n] : 0)); top = Math.max(top, z[i]); }
  if (top >= 2 ** 32) throw new Error('number too large to pack');
  const p = top < 256 ? 1 : top < 65536 ? 2 : top < 2 ** 24 ? 3 : 4, out = new Uint8Array(1 + p * z.length); out[0] = p;
  for (let k = 0; k < p; k++) for (let i = 0; i < z.length; i++) out[1 + k * z.length + i] = Math.floor(z[i] / 256 ** k) & 255;
  return out;
}

export function packGlb(buf) {
  const { json, bin } = readGlb(buf);
  if ((json.images || []).length) throw new Error('images are not supported');
  const read = i => readAccessor(json, bin, i);
  const accessors = [], store = [], chunks = [], seen = new Map(); let dropped = 0, single = 0, kept = 0;
  const add = (acc, code, bytes) => {
    const key = JSON.stringify([acc, code]) + Buffer.from(bytes).toString('latin1');
    if (seen.has(key)) return seen.get(key);
    accessors.push(acc); store.push(code); chunks.push(Buffer.from(bytes)); seen.set(key, accessors.length - 1); return accessors.length - 1;
  };
  const raw = (acc, data) => add(acc, 0, new Uint8Array(data.buffer, data.byteOffset, data.byteLength));
  const base = a => { const o = { componentType: a.componentType, count: a.count, type: a.type }; for (const k of ['normalized', 'min', 'max']) if (a[k] !== undefined) o[k] = a[k]; return o; };
  // code: 0 raw | [1, step] floats on a grid | [2] whole numbers | [3, step, tangent step] cubic keys (in, value, out)
  const convert = (i, name) => {
    const a = json.accessors[i], data = read(i), n = COMPS[a.type], step = STEP[name];
    if (a.componentType === 5126 && step) return add(base(a), [1, step], planes(Array.from(data, x => Math.round(x / step)), n));
    if (a.componentType === 5126) return raw(base(a), data);
    return add(base(a), [2], planes(Array.from(data), a.type === 'SCALAR' ? 1 : n));
  };
  for (const m of json.meshes) for (const p of m.primitives) {
    if (p.targets) throw new Error('morph targets are not supported');
    for (const k of Object.keys(p.attributes)) p.attributes[k] = convert(p.attributes[k], k);
    if (p.indices !== undefined) p.indices = convert(p.indices, 'indices');
  }
  for (const s of json.skins || []) if (s.inverseBindMatrices !== undefined) s.inverseBindMatrices = convert(s.inverseBindMatrices, 'ibm');

  // ---- animations
  const REST = { translation: [0, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1] };
  const keysOf = s => {
    const time = read(s.input), out = read(s.output), cubic = s.interpolation === 'CUBICSPLINE', n = COMPS[json.accessors[s.output].type], N = time.length;
    const val = new Float32Array(N * n), tin = new Float32Array(N * n), tout = new Float32Array(N * n);
    for (let k = 0; k < N; k++) for (let c = 0; c < n; c++) {
      if (cubic) { tin[k * n + c] = out[(k * 3) * n + c]; val[k * n + c] = out[(k * 3 + 1) * n + c]; tout[k * n + c] = out[(k * 3 + 2) * n + c]; }
      else val[k * n + c] = out[k * n + c];
    }
    let flat = true;
    for (let i = 0; i < val.length && flat; i++) if (Math.abs(val[i] - val[i % n]) > 2e-6 || Math.abs(tin[i]) > 2e-4 || Math.abs(tout[i]) > 2e-4) flat = false;
    return { time, val, tin, tout, cubic, n, flat, first: Array.from(val.subarray(0, n)) };
  };
  const anims = (json.animations || []).map(a => ({ a, ch: a.channels.map(c => ({ target: c.target, interpolation: a.samplers[c.sampler].interpolation, input: a.samplers[c.sampler].input, k: keysOf(a.samplers[c.sampler]) })) }));
  // effect bones that rest at full size but are hidden (scale .001) in the idle clip: make hidden their rest state
  const idle = anims.find(x => x.a.name === 'idle');
  for (const c of idle ? idle.ch : []) if (c.target.path === 'scale' && c.k.flat && Math.max(...c.k.first) < .01) json.nodes[c.target.node].scale = c.k.first;
  for (const { a, ch } of anims) {
    const end = Math.max(...ch.map(c => c.k.time.at(-1))), samplers = [], channels = [], put = (c, input, output, interpolation) => {
      const key = samplers.findIndex(s => s.input === input && s.output === output && s.interpolation === interpolation);
      channels.push({ sampler: key >= 0 ? key : samplers.push({ input, output, interpolation }) - 1, target: c.target });
    };
    const whole = c => {
      const { time, val, tin, tout, cubic, n } = c.k, p = c.target.path, N = time.length; kept++;
      const input = raw({ componentType: 5126, count: N, type: 'SCALAR', min: [time[0]], max: [time[N - 1]] }, time);
      const acc = { componentType: 5126, count: cubic ? N * 3 : N, type: n === 4 ? 'VEC4' : 'VEC3' }, q = (arr, s) => Array.from(arr, x => Math.round(x / s));
      if (!cubic) return put(c, input, add(acc, [1, STEP[p]], planes(q(val, STEP[p]), n)), c.interpolation || 'LINEAR');
      const t1 = q(tin, STEP.tangent), t2 = q(tout, STEP.tangent).map((x, i) => x - t1[i]);
      put(c, input, add(acc, [3, STEP[p], STEP.tangent], Buffer.concat([planes(q(val, STEP[p]), n), planes(t1, n), planes(t2, n)])), 'CUBICSPLINE');
    };
    let longest = null;
    for (const c of ch) {
      if (c.k.time.at(-1) === end && (!longest || (longest.k.flat && !c.k.flat))) longest = c;
    }
    for (const c of ch) {
      const rest = json.nodes[c.target.node][c.target.path] || REST[c.target.path];
      if (c === longest) { whole(c); }
      else if (c.k.flat && c.k.first.every((x, i) => Math.abs(x - rest[i]) < 3e-6)) dropped++;
      else if (c.k.flat) {
        single++;
        put(c, raw({ componentType: 5126, count: 1, type: 'SCALAR', min: [0], max: [0] }, new Float32Array([0])),
          raw({ componentType: 5126, count: 1, type: c.k.n === 4 ? 'VEC4' : 'VEC3' }, new Float32Array(c.k.first)), 'LINEAR');
      } else whole(c);
    }
    a.samplers = samplers; a.channels = channels;
  }
  json.accessors = accessors; delete json.bufferViews; delete json.buffers;
  const head = Buffer.from(JSON.stringify({ gltf: json, store, sizes: chunks.map(c => c.length) }), 'utf8'), len = Buffer.alloc(4); len.writeUInt32LE(head.length);
  const packed = zlib.deflateRawSync(Buffer.concat([len, head, ...chunks]), { level: 9, memLevel: 9 });
  return { packed, stats: { from: buf.length, to: packed.length, dropped, single, kept } };
}
