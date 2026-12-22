// The pale moon, its dark sky and whoever stands on it. One renderer for the whole page.
import * as THREE from 'three';
import { load, TEAM } from './actor.js';

const SKY = { Rig: [0x2a1a2c, 0xff9d5c], Brine: [0x0d2238, 0x3fd6c8], Vit: [0x1c1d3a, 0xf0c860], all: [0x181a30, 0xe8c4b0] };
let seed = 11; const rnd = () => ((seed = (seed * 16807) % 2147483647) / 2147483647);

/** Salt crust: flat in the middle, then falling away like a small moon. `flat` and `bend` in units of the group's scale. */
function crust(flat, bend, far) {
  const pos = [], col = [], rings = 46, turns = 72, at = [], c = new THREE.Color();
  for (let r = 0; r <= rings; r++) { const row = []; for (let t = 0; t < turns; t++) {
    const d = r ? far * (r / rings) ** 1.9 : 0, a = (t + (r % 2) * .5) / turns * Math.PI * 2, over = Math.max(0, d - flat), j = over ? .05 * Math.min(3, over) : 0, crater = -.28 * Math.exp(-(((d - flat * 2.3) * 1.1) ** 2)) * (.5 + .5 * Math.sin(a * 3 + 1));
    row.push([Math.cos(a) * d + (rnd() - .5) * j * 3, -over * over / (2 * bend) + (rnd() - .5) * j * 1.6 + (over ? crater : 0), Math.sin(a) * d + (rnd() - .5) * j * 3]); } at.push(row); }
  const face = (...p) => { const l = Math.hypot(p[0][0], p[0][2]) < flat ? .5 + rnd() * .15 : rnd(); c.setHSL(.045 + l * .03, .13, .69 + l * .08); for (const q of p) { pos.push(...q); col.push(c.r, c.g, c.b); } };
  for (let r = 0; r < rings; r++) for (let t = 0; t < turns; t++) { const n = (t + 1) % turns, [a, b] = [at[r][t], at[r][n]], [d, e] = [at[r + 1][t], at[r + 1][n]]; if (r % 2) { face(a, e, d); face(a, b, e); } else { face(a, b, d); face(b, e, d); } }
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); g.setAttribute('color', new THREE.Float32BufferAttribute(col, 3)); g.computeVertexNormals(); return g;
}

export class Stage {
  constructor(canvas) {
    this.canvas = canvas; const r = this.renderer = new THREE.WebGLRenderer({ canvas, antialias: true, alpha: true, powerPreference: 'low-power' });
    r.toneMapping = THREE.NeutralToneMapping; r.toneMappingExposure = 1.05; r.shadowMap.enabled = true; r.shadowMap.type = THREE.PCFSoftShadowMap;
    const s = this.scene = new THREE.Scene(); this.camera = new THREE.PerspectiveCamera(30, 1, .05, 900); this.actors = []; this.mode = 'one'; this.yaw = .6; this.pitch = .26; this.zoom = 1; this.at = 0; this.spin = true; this.ticket = 0; this.count = 0;
    const room = new THREE.Scene(); room.add(new THREE.Mesh(new THREE.SphereGeometry(20), new THREE.MeshBasicMaterial({ color: 0x4a4d66, side: THREE.BackSide })));
    for (const [x, y, z, w, c, k] of [[-8, 9, 7, 6, 0xffe2c0, 7], [9, 5, -6, 5, 0x8fb0ff, 3], [0, -9, 0, 12, 0xe8d8d4, .8]]) { const m = new THREE.Mesh(new THREE.BoxGeometry(w, w, w), new THREE.MeshBasicMaterial({ color: new THREE.Color(c).multiplyScalar(k) })); m.position.set(x, y, z); room.add(m); }
    const pm = new THREE.PMREMGenerator(r); s.environment = pm.fromScene(room, .03).texture; s.environmentIntensity = .42; pm.dispose();
    s.add(new THREE.HemisphereLight(0xb9c4ff, 0xd8b8ac, .75)); const key = this.key = new THREE.DirectionalLight(0xffe0bd, 2.5); key.castShadow = true; key.shadow.mapSize.set(2048, 2048); key.shadow.bias = -.0005; key.shadow.normalBias = .02; key.shadow.radius = 3; s.add(key, key.target);
    this.rim = new THREE.DirectionalLight(0xffffff, 1.5); s.add(this.rim, this.rim.target);
    this.ground = new THREE.Group(); s.add(this.ground); const salt = new THREE.MeshStandardMaterial({ vertexColors: true, roughness: .95, flatShading: true });
    this.moon = new THREE.Mesh(crust(1.7, 26, 40), salt); this.moon.receiveShadow = true; this.ground.add(this.moon);
    const n = 90, gem = new THREE.InstancedMesh(new THREE.ConeGeometry(.12, .55, 5).translate(0, .2, 0), new THREE.MeshStandardMaterial({ color: 0xffe9ec, roughness: .25, flatShading: true, emissive: 0xffc4d2, emissiveIntensity: .18 }), n), o = new THREE.Object3D();
    for (let i = 0; i < n; i++) { const nest = Math.floor(i / 6), a = nest * 2.4 + .5 + rnd() * .16, d = 3.3 + (nest % 5) * 1.5 + rnd() * .7, over = d - 1.7; o.position.set(Math.cos(a) * d, -over * over / 52 - .06, Math.sin(a) * d); o.rotation.set((rnd() - .5) * 1.1, rnd() * 6, (rnd() - .5) * 1.1); o.scale.setScalar(.5 + rnd() * 1.1); o.updateMatrix(); gem.setMatrixAt(i, o.matrix); }
    gem.castShadow = gem.receiveShadow = true; this.ground.add(gem);
    // the row stands on a level salt flat with a line for each tile of two metres
    this.flat = new THREE.Group(); const floor = new THREE.Mesh(new THREE.PlaneGeometry(1400, 700).rotateX(-Math.PI / 2), new THREE.MeshStandardMaterial({ color: 0xddcfc8, roughness: .96, polygonOffset: true, polygonOffsetFactor: 2, polygonOffsetUnits: 8 })); floor.receiveShadow = true; this.flat.add(floor);
    // in short pieces: some cards drop a line that runs from far away to behind the eye
    const bits = []; for (let x = -100; x <= 400; x += 2) for (let z = -100; z < 60; z += 4) bits.push(x, .02, z, x, .02, z + 4); for (let z = -100; z <= 60; z += 2) for (let x = -100; x < 400; x += 20) bits.push(x, .02, z, x + 20, .02, z);
    const lines = new THREE.LineSegments(new THREE.BufferGeometry().setAttribute('position', new THREE.Float32BufferAttribute(bits, 3)), new THREE.LineBasicMaterial({ color: 0x7d6a78, transparent: true, opacity: .5 })); this.flat.add(lines); s.add(this.flat);
    this.stick = new THREE.Group(); for (let i = 0; i < 10; i++) { const m = new THREE.Mesh(new THREE.BoxGeometry(.14, 1, .14), new THREE.MeshStandardMaterial({ color: i % 2 ? 0xf4f1ea : 0xc9443a, roughness: .8 })); m.position.y = i + .5; m.castShadow = true; this.stick.add(m); } s.add(this.stick);
    const stars = new Float32Array(1500); for (let i = 0; i < 1500; i += 3) { const a = rnd() * 6.283, h = rnd() * 1.5 - .6, w = Math.sqrt(1 - h * h); stars.set([Math.cos(a) * w * 700, h * 700, Math.sin(a) * w * 700], i); }
    const sg = new THREE.BufferGeometry(); sg.setAttribute('position', new THREE.BufferAttribute(stars, 3)); this.stars = new THREE.Points(sg, new THREE.PointsMaterial({ color: 0xfff1dc, size: 1.8, sizeAttenuation: false, transparent: true, opacity: .75, fog: false })); s.add(this.stars);
    s.fog = new THREE.Fog(0, 1, 2); this.input(); this.last = 0; new ResizeObserver(() => this.fit()).observe(canvas.parentElement); this.fit();
    const frame = t => { requestAnimationFrame(frame); if (this.last && t > this.last) this.pacing(t - this.last); const dt = Math.min(.05, (t - this.last) / 1000); this.last = t; if (!document.hidden && this.seen()) this.draw(dt); }; requestAnimationFrame(frame);
  }
  /** On a weak graphics card: fewer dots, then no shadows, instead of jerks. */
  pacing(ms) {
    if (ms > 400) return; this.slow = (this.slow ?? 16) * .95 + ms * .05; if (++this.count < 45 || this.slow < 40) return; this.count = 0; this.slow = 16; const now = this.sharp ?? Math.min(2, devicePixelRatio || 1);
    if (now > .75) { this.sharp = Math.max(.75, now * .7); this.fit(); } else if (this.key.castShadow) this.key.castShadow = false;
  }
  seen() { const r = this.canvas.getBoundingClientRect(); return r.width > 0 && r.bottom > 0 && r.top < innerHeight; }
  colour(rgb) { TEAM.color.setRGB(...rgb, THREE.SRGBColorSpace); }
  tint(people) { const [sky, rim] = SKY[people] || SKY.all; this.scene.fog.color.setHex(sky); this.rim.color.setHex(rim); }
  fit() { const b = this.canvas.parentElement.getBoundingClientRect(); if (!b.width) return; this.renderer.setPixelRatio(this.sharp ?? Math.min(2, devicePixelRatio || 1)); this.renderer.setSize(b.width, b.height, false); this.camera.aspect = b.width / b.height; this.camera.updateProjectionMatrix(); }
  clear() { for (const a of this.actors) { a.root.removeFromParent(); a.root.position.set(0, 0, 0); a.rate = 1; a.after = null; } this.actors = []; }

  async one(id, people, flies) {
    const mine = ++this.ticket, a = await load(id); if (mine !== this.ticket) return null; this.clear(); this.mode = 'one'; this.tint(people); this.ground.visible = true; this.flat.visible = this.stick.visible = false;
    this.actors = [a]; a.play('idle', 0); a.rate = this.rate || 1; this.scene.add(a.root); this.lift = flies ? a.high * .32 : 0; a.root.position.y = this.lift; this.zoom = 1; this.pitch = .26; this.yaw = .6;
    const size = this.size = Math.max(a.radius, a.high * .55, .4); this.ground.scale.setScalar(size); this.light(size * 2.1, 0, 0); this.scene.fog.near = size * 12; this.scene.fog.far = size * 34; return a;
  }
  /** Side by side, true to size, smallest first. `list`: [{ id, flies }]. */
  async row(list, people, progress) {
    const mine = ++this.ticket, got = []; for (const x of list) { got.push(load(x.id).then(a => ({ a, x })).catch(() => null)); }
    let n = 0; got.forEach(p => p.then(() => mine === this.ticket && progress(++n / list.length))); const all = (await Promise.all(got)).filter(Boolean); if (mine !== this.ticket) return null;
    this.clear(); this.mode = 'row'; this.tint(people); this.ground.visible = false; this.flat.visible = this.stick.visible = true; all.sort((p, q) => p.a.high - q.a.high); let x = 1.2;
    for (const { a, x: k } of all) { x += Math.max(a.wide, 1.5) / 2 + .45; a.root.position.set(x, k.flies ? .9 : 0, 0); x += Math.max(a.wide, 1.5) / 2 + .45; a.rate = 1; a.play('idle', 0); a.mixer.update(rnd() * 2); this.scene.add(a.root); this.actors.push(a); }
    this.long = x; this.stick.position.set(.6, 0, 0); this.zoom = 1; this.at = 0; this.pitch = .16; this.yaw = 0; this.scene.fog.near = 60; this.scene.fog.far = 330; return this.actors;
  }
  light(size, x, y) { const c = this.key.shadow.camera; c.left = c.bottom = -size; c.right = c.top = size; c.near = .1; c.far = size * 8; c.updateProjectionMatrix(); this.key.target.position.set(x, y, 0); this.key.position.set(x - size * 1.5, y + size * 2.6, size * 2.3); this.key.shadow.normalBias = size * .006; this.rim.target.position.set(x, y, 0); this.rim.position.set(x + size * 2, y + size, -size * 2.4); }
  /** Metres seen from left to right in the row, and how far one can go. */
  span() { const tall = Math.max(...this.actors.map(a => a.high), 2); return Math.max(5, Math.min(this.long * 1.05, tall * 1.5 * this.camera.aspect, 40)) / this.zoom; }
  draw(dt) {
    if (this.spin && this.mode === 'one' && !this.held) this.yaw += dt * .28; const c = this.camera, [a] = this.actors; if (!a) return;
    // in a long row only those that are seen move and are drawn
    const sees = this.mode === 'row' ? this.span() / 2 + 2 : 1e9; for (const b of this.actors) { b.root.visible = Math.abs(b.root.position.x - this.at) < sees + b.wide / 2 || this.mode === 'one'; if (b.root.visible) b.update(dt); }
    if (this.mode === 'one') {
      const h = a.high + this.lift, mid = h * .47, half = Math.tan(c.fov * Math.PI / 360), d = Math.max(h * .66 / half, a.radius * 1.5 / half / Math.min(1.7, c.aspect)) / this.zoom + a.radius * .6;
      if (this.lift) a.root.position.y = this.lift + Math.sin(this.last / 700) * a.high * .03;
      c.position.set(Math.sin(this.yaw) * Math.cos(this.pitch) * d, mid + Math.sin(this.pitch) * d, Math.cos(this.yaw) * Math.cos(this.pitch) * d); c.lookAt(0, mid, 0);
      // the light comes along, so that the side one looks at is never the dark one
      const s = this.size * 2.1, y = this.yaw - .75; this.key.position.set(Math.sin(y) * s * 2.6, s * 2.6, Math.cos(y) * s * 2.6); this.rim.position.set(Math.sin(y + 2.7) * s * 3, s * 1.1, Math.cos(y + 2.7) * s * 3);
    } else {
      const w = this.span(), half = Math.tan(c.fov * Math.PI / 360) * c.aspect, d = w / 2 / half, from = Math.min(w / 2, this.long / 2), to = Math.max(this.long - w / 2, this.long / 2); this.at = Math.max(from, Math.min(to, this.at || from)); const tall = w / c.aspect, y = tall * .22;
      c.position.set(this.at + Math.sin(this.yaw) * d, y + Math.sin(this.pitch) * d, Math.cos(this.yaw) * d); c.lookAt(this.at, y, 0); this.light(Math.max(6, w * .62), this.at, 2);
    }
    this.stars.position.copy(c.position); this.renderer.render(this.scene, c); this.after?.();
  }
  /** Where a point is on the canvas, in dots of the page. */
  spot(x, y, z = 0) { const v = this._v ||= new THREE.Vector3(), w = this.canvas.clientWidth, h = this.canvas.clientHeight; v.set(x, y, z).project(this.camera); return [(v.x + 1) / 2 * w, (1 - v.y) / 2 * h]; }
  input() {
    const c = this.canvas, down = new Map(); let gap = 0; const zoom = f => { this.zoom = Math.max(this.mode === 'one' ? .6 : .3, Math.min(this.mode === 'one' ? 3 : 8, this.zoom * f)); this.moved?.(); };
    c.addEventListener('pointerdown', e => { down.set(e.pointerId, [e.clientX, e.clientY]); c.setPointerCapture(e.pointerId); this.held = true; gap = 0; });
    c.addEventListener('pointermove', e => {
      const p = down.get(e.pointerId); if (!p) return; const dx = e.clientX - p[0], dy = e.clientY - p[1]; down.set(e.pointerId, [e.clientX, e.clientY]);
      if (down.size === 2) { const [a, b] = [...down.values()], g = Math.hypot(a[0] - b[0], a[1] - b[1]); if (gap) zoom(g / gap); gap = g; return; }
      if (this.mode === 'one') { this.yaw -= dx * .009; this.pitch = Math.max(.02, Math.min(1.35, this.pitch + dy * .006)); } else { this.at -= dx * this.span() / c.clientWidth; this.pitch = Math.max(.05, Math.min(.9, this.pitch + dy * .003)); }
    });
    const up = e => { down.delete(e.pointerId); gap = 0; this.held = down.size > 0; }; c.addEventListener('pointerup', up); c.addEventListener('pointercancel', up);
    c.addEventListener('wheel', e => { e.preventDefault(); if (this.mode === 'row' && (e.shiftKey || Math.abs(e.deltaX) > Math.abs(e.deltaY))) this.at += (e.deltaX || e.deltaY) * this.span() / 1200; else zoom(Math.exp(-e.deltaY * .0012)); }, { passive: false });
    c.addEventListener('keydown', e => { const k = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], '+': [0, 1.15], '-': [0, .87] }[e.key]; if (!k) return; e.preventDefault(); if (k[1]) zoom(k[1]); else if (this.mode === 'one') this.yaw += k[0] * .15; else this.at += k[0] * this.span() * .12; });
  }
}
