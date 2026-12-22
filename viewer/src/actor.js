// One model: loading, measuring, playing its clips.
import * as THREE from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { unpackGlb, fromBase64 } from './unpack.js';

export const LOOPS = new Set(['idle', 'walk', 'work', 'set_idle']);
/** One paint for all parts in the player's colour; vertex colours are white there. */
export const TEAM = new THREE.MeshStandardMaterial({ name: 'team', roughness: .78, metalness: 0, vertexColors: true });
const waiting = new Map(), ready = new Map();

/** Model files are scripts that call this. A script can also be read from a page opened straight from the disk; a fetch can't. */
globalThis.SG_MODEL = (id, text) => { const w = waiting.get(id); if (w) w.ok(text); };
export function load(id) {
  if (ready.has(id)) return ready.get(id);
  const p = new Promise((ok, no) => {
    waiting.set(id, { ok }); const s = document.createElement('script'); s.src = `models/${id}.js`; s.onerror = () => { ready.delete(id); no(new Error(id)); }; document.head.append(s);
  }).then(text => new Promise((ok, no) => new GLTFLoader().parse(unpackGlb(fromBase64(text)), '', ok, no))).then(g => { waiting.delete(id); return new Actor(id, g); });
  ready.set(id, p); return p;
}

export class Actor {
  constructor(id, gltf) {
    this.id = id; this.root = new THREE.Group(); this.model = gltf.scene; this.root.add(this.model); this.clips = {}; for (const c of gltf.animations) this.clips[c.name] = c;
    this.model.traverse(o => { if (!o.isMesh) return; const glow = /^glow/.test(o.material.name); o.castShadow = !glow; o.receiveShadow = !glow; o.frustumCulled = false; if (o.material.name === 'team') o.material = TEAM; });
    this.mixer = new THREE.AnimationMixer(this.model); this.acts = {}; this.cur = null; this.rate = 1; this.after = null;
    this.mixer.addEventListener('finished', e => { if (e.action === this.cur) this.rest = 1.1; });
    this.play('idle', 0); this.measure();
  }
  /** What is seen of it in its idle pose; parts that are hidden there are scaled to nearly nothing and don't count. */
  measure() {
    const box = this.box = new THREE.Box3(), v = new THREE.Vector3(); this.root.updateMatrixWorld(true);
    this.model.traverse(o => { if (!o.isMesh) return; const n = o.geometry.attributes.position.count; for (let i = 0; i < n; i += 3) { o.getVertexPosition(i, v); box.expandByPoint(v.applyMatrix4(o.matrixWorld)); } });
    this.high = Math.max(.3, box.max.y); this.wide = box.max.x - box.min.x; this.deep = box.max.z - box.min.z; this.radius = Math.max(this.wide, this.deep) / 2;
  }
  play(name, fade = .18) {
    const clip = this.clips[name]; if (!clip) return; const act = this.acts[name] ||= this.mixer.clipAction(clip), old = this.cur, loop = LOOPS.has(name); this.name = name; this.rest = 0;
    act.reset(); act.setLoop(loop ? THREE.LoopRepeat : THREE.LoopOnce, Infinity); act.clampWhenFinished = true; act.setEffectiveWeight(1); act.play();
    if (old && old !== act) { if (fade) { old.fadeOut(fade); act.fadeIn(fade); } else old.stop(); } this.cur = act; this.mixer.update(0);
  }
  update(dt) {
    this.mixer.update(dt * this.rate);
    // a clip that plays once: a short look at its end, then the pose that follows
    if (this.rest > 0 && (this.rest -= dt * this.rate) <= 0) { const next = this.name === 'special' && this.clips.set_idle || this.name === 'set_attack' ? 'set_idle' : 'idle'; this.play(next, this.name === 'death' ? 0 : .25); this.after?.(next); }
  }
}
