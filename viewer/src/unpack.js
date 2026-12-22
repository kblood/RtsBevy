// Undoes pack.mjs: packed bytes -> an ordinary GLB in an ArrayBuffer, ready for GLTFLoader.parse.
import { inflateSync } from 'three/addons/libs/fflate.module.js';

const COMPS = { SCALAR: 1, VEC2: 2, VEC3: 3, VEC4: 4, MAT4: 16 };
const TYPED = { 5120: Int8Array, 5121: Uint8Array, 5122: Int16Array, 5123: Uint16Array, 5125: Uint32Array, 5126: Float32Array };

export function fromBase64(text) {
  const s = atob(text.trim()), out = new Uint8Array(s.length);
  for (let i = 0; i < s.length; i++) out[i] = s.charCodeAt(i);
  return out;
}

function planes(src, at, count, n) {
  const p = src[at], out = new Float64Array(count); let f = 1;
  for (let k = 0; k < p; k++, f *= 256) { const o = at + 1 + k * count; for (let i = 0; i < count; i++) out[i] += src[o + i] * f; }
  for (let i = 0; i < count; i++) { const z = out[i]; out[i] = (z % 2 ? -(z + 1) / 2 : z / 2) + (i >= n ? out[i - n] : 0); }
  return { out, next: at + 1 + p * count };
}

export function unpackGlb(packed) {
  const src = inflateSync(packed), dv = new DataView(src.buffer, src.byteOffset, src.byteLength), hl = dv.getUint32(0, true);
  const { gltf, store, sizes } = JSON.parse(new TextDecoder().decode(src.subarray(4, 4 + hl)));
  let at = 4 + hl, total = 0; const parts = [];
  gltf.bufferViews = [];
  gltf.accessors.forEach((a, i) => {
    const n = COMPS[a.type], T = TYPED[a.componentType], count = a.count * n, code = store[i]; let data;
    if (code === 0) data = src.subarray(at, at + sizes[i]);
    else {
      data = new T(count);
      if (code[0] === 1) { const { out } = planes(src, at, count, n); for (let k = 0; k < count; k++) data[k] = out[k] * code[1]; }
      else if (code[0] === 2) data.set(planes(src, at, count, n).out);
      else {
        const c = count / 3, v = planes(src, at, c, n), t = planes(src, v.next, c, n), d = planes(src, t.next, c, n);
        for (let k = 0; k < c / n; k++) for (let j = 0; j < n; j++) {
          const s = k * n + j, o = k * 3 * n + j;
          data[o] = t.out[s] * code[2]; data[o + n] = v.out[s] * code[1]; data[o + 2 * n] = (t.out[s] + d.out[s]) * code[2];
        }
      }
      data = new Uint8Array(data.buffer);
    }
    at += sizes[i]; a.bufferView = i;
    gltf.bufferViews.push({ buffer: 0, byteOffset: total, byteLength: data.length }); parts.push([total, data]); total += (data.length + 3) & ~3;
  });
  gltf.buffers = [{ byteLength: total }];
  const text = new TextEncoder().encode(JSON.stringify(gltf)), jl = (text.length + 3) & ~3, buf = new ArrayBuffer(12 + 8 + jl + 8 + total);
  const o = new DataView(buf), u = new Uint8Array(buf);
  o.setUint32(0, 0x46546c67, true); o.setUint32(4, 2, true); o.setUint32(8, buf.byteLength, true);
  o.setUint32(12, jl, true); o.setUint32(16, 0x4e4f534a, true); u.fill(32, 20, 20 + jl); u.set(text, 20);
  o.setUint32(20 + jl, total, true); o.setUint32(24 + jl, 0x004e4942, true);
  for (const [p, d] of parts) u.set(d, 28 + jl + p);
  return buf;
}
