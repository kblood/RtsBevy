// Small pictures of all models, drawn here by plain arithmetic (no graphics card, no browser): the idle pose from the front and above.
// The player's colour stays white in the picture and goes into a second one, a mask, so that the page can colour it.
import zlib from 'node:zlib';

const SIZE = 176, FINE = 3, YAW = .62, PITCH = .42;
const norm = v => { const l = Math.hypot(...v) || 1; return v.map(x => x / l); }, dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const KEY = norm([-.45, .85, .75]), RIM = norm([.8, .3, -.6]);
const srgb = x => 255 * (x <= .0031308 ? 12.92 * x : 1.055 * Math.min(1, x) ** (1 / 2.4) - .055);

const CRC = Array.from({ length: 256 }, (_, n) => { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c >>> 0; });
function png(width, height, type, rows) {
  const chunk = (name, data) => { const b = Buffer.concat([Buffer.from(name), data]), out = Buffer.alloc(b.length + 8); let c = 0xffffffff; for (const x of b) c = CRC[(c ^ x) & 255] ^ (c >>> 8); out.writeUInt32BE(data.length); b.copy(out, 4); out.writeUInt32BE((c ^ 0xffffffff) >>> 0, b.length + 4); return out; };
  const head = Buffer.alloc(13); head.writeUInt32BE(width); head.writeUInt32BE(height, 4); head[8] = 8; head[9] = type;
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', head), chunk('IDAT', zlib.deflateSync(rows, { level: 9 })), chunk('IEND', Buffer.alloc(0))]);
}

/** gltf: a loaded model. Gives { picture, mask }, both PNG. */
export function thumb(THREE, gltf) {
  const mixer = new THREE.AnimationMixer(gltf.scene), idle = gltf.animations.find(c => c.name === 'idle'); if (idle) { mixer.clipAction(idle).play(); mixer.setTime(0); }
  gltf.scene.updateMatrixWorld(true);
  const S = SIZE * FINE, right = [Math.cos(YAW), 0, -Math.sin(YAW)], back = [Math.sin(YAW) * Math.cos(PITCH), Math.sin(PITCH), Math.cos(YAW) * Math.cos(PITCH)];
  const up = [back[1] * right[2] - back[2] * right[1], back[2] * right[0] - back[0] * right[2], back[0] * right[1] - back[1] * right[0]];
  const faces = []; let x0 = 1e9, x1 = -1e9, y0 = 1e9, y1 = -1e9; const v = new THREE.Vector3();
  gltf.scene.traverse(o => {
    if (!o.isMesh) return; const g = o.geometry, pos = g.attributes.position, col = g.attributes.color, n = pos.count, at = new Array(n), m = o.material;
    for (let i = 0; i < n; i++) { o.getVertexPosition(i, v); v.applyMatrix4(o.matrixWorld); at[i] = [v.x, v.y, v.z]; }
    const glow = /^glow/.test(m.name) ? [m.emissive.r, m.emissive.g, m.emissive.b].map(x => x * Math.min(1.1, m.emissiveIntensity)) : null, team = m.name === 'team', ix = g.index;
    for (let f = 0; f < ix.count; f += 3) {
      const [a, b, c] = [ix.getX(f), ix.getX(f + 1), ix.getX(f + 2)].map(i => at[i]), i = ix.getX(f), e = [b[0] - a[0], b[1] - a[1], b[2] - a[2]], h = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
      const nn = [e[1] * h[2] - e[2] * h[1], e[2] * h[0] - e[0] * h[2], e[0] * h[1] - e[1] * h[0]], area = Math.hypot(...nn); if (area < 1e-7) continue; const nrm = nn.map(x => x / area);
      if (dot(nrm, back) <= 0 && m.side !== THREE.DoubleSide) continue; if (dot(nrm, back) < 0) nrm.forEach((x, k) => { nrm[k] = -x; });
      const light = Math.max(0, dot(nrm, KEY)), rim = Math.max(0, dot(nrm, RIM)), sky = .5 + nrm[1] * .5, base = col ? [col.getX(i), col.getY(i), col.getZ(i)] : [1, 1, 1];
      const rgb = [0, 1, 2].map(k => (team ? .92 : base[k] * [m.color.r, m.color.g, m.color.b][k]) * (light * [.98, .9, .78][k] + rim * [.1, .14, .26][k] + .2 + sky * [.2, .22, .3][k]) + (glow ? glow[k] : 0));
      const p = [a, b, c].map(q => [dot(q, right), dot(q, up), dot(q, back)]); for (const q of p) { x0 = Math.min(x0, q[0]); x1 = Math.max(x1, q[0]); y0 = Math.min(y0, q[1]); y1 = Math.max(y1, q[1]); } faces.push({ p, rgb, team });
    }
  });
  const k = S * .94 / Math.max(x1 - x0, y1 - y0), mx = (x0 + x1) / 2, bottom = S * .97 + y0 * k - Math.max(0, (S * .94 - (y1 - y0) * k) * .28), depth = new Float32Array(S * S).fill(-1e9), which = new Int32Array(S * S).fill(-1);
  faces.forEach((f, id) => {
    const q = f.p.map(a => [(a[0] - mx) * k + S / 2, bottom - a[1] * k, a[2]]), d = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[2][0] - q[0][0]) * (q[1][1] - q[0][1]); if (Math.abs(d) < 1e-9) return;
    const lo = i => Math.max(0, Math.floor(Math.min(q[0][i], q[1][i], q[2][i]))), hi = i => Math.min(S - 1, Math.ceil(Math.max(q[0][i], q[1][i], q[2][i])));
    for (let y = lo(1); y <= hi(1); y++) for (let x = lo(0); x <= hi(0); x++) {
      const s = ((x + .5 - q[0][0]) * (q[2][1] - q[0][1]) - (q[2][0] - q[0][0]) * (y + .5 - q[0][1])) / d, t = ((q[1][0] - q[0][0]) * (y + .5 - q[0][1]) - (x + .5 - q[0][0]) * (q[1][1] - q[0][1])) / d;
      if (s < 0 || t < 0 || s + t > 1) continue; const z = q[0][2] + s * (q[1][2] - q[0][2]) + t * (q[2][2] - q[0][2]), at = y * S + x; if (z > depth[at]) { depth[at] = z; which[at] = id; }
    }
  });
  const pic = Buffer.alloc((SIZE * 4 + 1) * SIZE), mask = Buffer.alloc((SIZE * 2 + 1) * SIZE), round = x => Math.min(255, Math.round(x / 6) * 6);
  for (let y = 0; y < SIZE; y++) for (let x = 0; x < SIZE; x++) {
    const sum = [0, 0, 0]; let n = 0, team = 0;
    for (let j = 0; j < FINE; j++) for (let i = 0; i < FINE; i++) { const f = faces[which[(y * FINE + j) * S + x * FINE + i]]; if (!f) continue; n++; if (f.team) team++; for (let c = 0; c < 3; c++) sum[c] += f.rgb[c]; }
    if (!n) continue; const o = y * (SIZE * 4 + 1) + 1 + x * 4; for (let c = 0; c < 3; c++) pic[o + c] = round(srgb(sum[c] / n)); pic[o + 3] = Math.round(255 * n / FINE ** 2);
    if (team) mask[y * (SIZE * 2 + 1) + 2 + x * 2] = Math.round(255 * team / FINE ** 2);
  }
  return { picture: png(SIZE, SIZE, 6, pic), mask: png(SIZE, SIZE, 4, mask) };
}
