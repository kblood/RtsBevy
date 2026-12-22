"""Flare: a bird of hot stained glass with a lantern for a head; every feather is a pane of its own."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *
import numpy as np

WHITE, GOLD, LEAD, SHADOW = '#f4f1ea', '#e8b64a', '#2b2e3c', '#c9c3ba'


class Glass(Model):
    """Thrifty shapes, panes in lead lines, and pieces that fall apart or fly together."""
    def raw(self, verts, faces, weights, color, **kw):       # flat ends of tubes and lathes: one polygon and no middle point
        n = getattr(self, 'ends', 0); self.ends = 0
        if n:
            b = len(verts) - 1 - n; faces = [list(range(n, 0, -1))] + faces[n:-n] + [list(range(b, b + n))]
            faces = [[i - 1 for i in f] for f in faces]; verts = verts[1:-1]; weights = weights if isinstance(weights, str) else weights[1:-1]
        super().raw(verts, faces, weights, color, **kw)
    def lathe(self, bone, at, profile, color, seg=8, **kw): self.ends = seg; super().lathe(bone, at, profile, color, seg=seg, **kw)
    def tube(self, path, radii, color, bones, seg=5, **kw): self.ends = seg if kw.get('cap', True) else 0; super().tube(path, radii, color, bones, seg=seg, **kw)
    def cone(self, bone, a, b, r, color, seg=4, turn=0, **kw):
        a, b = Vector(a), Vector(b); d = (b - a).normalized(); s = Vector((1, 0, 0)) if abs(d.x) < .9 else Vector((0, 1, 0)); s = (s - d * s.dot(d)).normalized(); u = d.cross(s)
        self.raw([a + (s * cos(2 * pi * i / seg + turn) + u * sin(2 * pi * i / seg + turn)) * r for i in range(seg)] + [b], [[i, (i + 1) % seg, seg] for i in range(seg)] + [list(range(seg))[::-1]], bone, color, **kw)
    def gem(self, bone, at, r, up, down, color, seg=5, **kw):   # double cone
        at = Vector(at); v = [at + Vector((r * cos(2 * pi * i / seg), r * sin(2 * pi * i / seg), 0)) for i in range(seg)] + [at + Vector((0, 0, up)), at - Vector((0, 0, down))]
        self.raw(v, [[i, (i + 1) % seg, seg] for i in range(seg)] + [[(i + 1) % seg, i, seg + 1] for i in range(seg)], bone, color, **kw)
    def ring(self, bone, at, R, r, color, seg=12, rot=None, sides=4, **kw):
        """Ring round the Y axis (turn it with rot). r: (outwards, along the axis)."""
        q = rot.q if rot else Quaternion(); at = Vector(at); rr, rh = r if isinstance(r, tuple) else (r, r); v = []
        for i in range(seg):
            a = 2 * pi * i / seg
            for j in range(sides):
                b = 2 * pi * j / sides; k = R + rr * cos(b); v.append(at + q @ Vector((k * cos(a), -rh * sin(b), k * sin(a))))
        self.raw(v, [[i * sides + j, (i + 1) % seg * sides + j, (i + 1) % seg * sides + (j + 1) % sides, i * sides + (j + 1) % sides] for i in range(seg) for j in range(sides)], bone, color, **kw)
    def pane(self, bone, pts, color, thick=.04, back=True, **kw):
        """Flat plate with these corners, counter-clockwise from its bright side."""
        p = [Vector(x) for x in pts]; n = len(p); o = Vector()
        for a, b in zip(p, p[1:] + p[:1]): o += a.cross(b)
        o = o.normalized() * thick / 2
        self.raw([x + o for x in p] + [x - o for x in p], [list(range(n))] + ([list(range(2 * n - 1, n - 1, -1))] if back else []) + [[(i + 1) % n, i, n + i, n + (i + 1) % n] for i in range(n)], bone, color, **kw)
    def leaf(self, bone, base, tip, width, up, c1, c2=None, g1=0, g2=0, thick=.05, prof=((.42, 1),), lead=.035):
        """A pane cut as a leaf or feather: two halves of glass with a ridge between, in a lead line. up: where its face looks."""
        b, t, up = Vector(base), Vector(tip), Vector(up); d = t - b; side = d.cross(up).normalized() * width / 2; n = side.cross(d).normalized()
        top = max(prof, key=lambda p: p[1])[0]; mid = b + d * top
        for s, c, g in ((1, c1, g1), (-1, c2 or c1, g2)):
            edge = [b] + [b + d * k + side * s * w for k, w in prof] + [t]; e = len(edge); f = []
            for i in range(e - 1): f += [[i, i + 1, e], [i + 1, i, e + 1]]
            self.raw(edge + [mid + n * thick, mid - n * thick], f if s > 0 else [x[::-1] for x in f], bone, c, glow=g)
        if lead:
            u = d.normalized(); L = [b - u * lead] + [b + d * k + side * w + side.normalized() * lead for k, w in prof] + [t + u * lead * 1.6] + [b + d * k - side * w - side.normalized() * lead for k, w in reversed(prof)]
            G = [b] + [b + d * k + side * w for k, w in prof] + [t] + [b + d * k - side * w for k, w in reversed(prof)]; e = len(L)      # a frame round the glass (materials are double-sided)
            self.raw([x + n * .006 for x in L + G], [[i, (i + 1) % e, e + (i + 1) % e, e + i] for i in range(e)], bone, LEAD)

    # ---------- pieces: every bone with a shape is a shard of its own
    def shards(self):
        if hasattr(self, '_sh'): return self._sh
        d = {}
        for v, w in zip(self.v, self.w): d.setdefault(max(w, key=w.get), []).append(v)
        self._sh = {}; rnd = random.Random(7)
        for b, vs in d.items():
            if b in self.hidden: continue
            a = np.array([tuple(v) for v in vs]); c = a.mean(0); _, e = np.linalg.eigh(np.cov((a - c).T)); n = Vector(e[:, 0])
            if n.z < 0: n = -n
            q = Quaternion((0, 0, 1), rnd.uniform(-1.4, 1.4)) @ n.rotation_difference(Vector((0, 0, 1))); c = Vector(c)
            self._sh[b] = (c, q, max(-min((q @ (v - c)).z for v in vs), .02), rnd.random(), rnd.uniform(-1, 1))
        return self._sh
    def placed(self, world, base):
        """Pose from wanted frames in model space."""
        out, D = {}, {}
        for b in self.order:
            h, _, par = self.bones[b]
            if b in self.hidden and b not in world: 
                p = base.get(b) or Pose(s=(.001,) * 3); out[b] = p; D[b] = D[par]; continue
            P = D[par] if par else Matrix(); D[b] = world.get(b, P); x = P.inverted() @ D[b]
            out[b] = Pose(x.to_quaternion(), (x @ h) - h, x.to_scale())
        return out
    def shatter(self, base, t, spread=.7, up=.5, start=.12, dur=.55):
        """Falls apart into its shards, the high ones later and farther."""
        D0, W = self.deltas(base), {}; top = max(s[0].z for s in self.shards().values())
        for b, (c, q1, land, r, r2) in self.shards().items():
            c0 = D0[b] @ c; q0 = D0[b].to_quaternion(); s = (t - start - .12 * r) / dur; k = clamp(s); h = c0.z / top
            out = Vector((c0.x, c0.y, 0)); out = (out.normalized() if out.length > .08 else Vector((cos(r * 6.3), sin(r * 6.3), 0))) + Vector((r2 * .7, (r - .5) * 1.2, 0))
            z = lerp(c0.z, land, k * k) + up * (.4 + h * r) * 4 * k * (1 - k) * .5 + (.10 * h * abs(sin(pi * clamp((s - 1) / .3))) if s > 1 else 0)
            p = Vector((c0.x, c0.y, 0)) + out * spread * (.35 + .8 * h) * (1 - (1 - k) ** 1.6); p.z = z
            W[b] = Matrix.Translation(p) @ q0.slerp(q0 @ (q0.inverted() @ q1), smooth(k)).to_matrix().to_4x4() @ Matrix.Translation(-c)
        return self.placed(W, base)
    def gather(self, end, t, wide=1.0, high=1.2, turn=2.6, each=.42):
        """Shards fly in on a spiral and join from below upwards."""
        D1, W = self.deltas(end), {}; top = max(s[0].z for s in self.shards().values())
        for b, (c, q1, land, r, r2) in self.shards().items():
            c1 = D1[b] @ c; a0 = (1 - each) * clamp(.85 * c1.z / top + .25 * r - .10) * .96; k = 1 - (1 - clamp((t - a0) / each)) ** 2.2; u = 1 - k
            off = Vector((cos(r * 6.3 + (u + (1 - t) * .6) * turn), sin(r * 6.3 + (u + (1 - t) * .6) * turn), 0)) * wide * u + Vector((0, 0, high * u * (.3 + r)))
            s = lerp(.08, .55, ramp(t, 0, .22)) + .45 * clamp(k * 1.6)
            W[b] = Matrix.Translation(c1 + off) @ (D1[b].to_quaternion() @ Quaternion((r2, .4, .6), u * 3)).to_matrix().to_4x4() @ Matrix.Diagonal((s, s, s, 1)) @ Matrix.Translation(-c)
        return self.placed(W, end)


HOT, FIRE, EMBER, PALE = '#ff8a2a', '#ffb052', '#d9520f', '#ffd9a0'
m = Glass('flare', 'Flare', height=1.8, side='vit', about='A bird of hot panes. It folds up, drops like a spark and leaves the ground burning.')

# ---- bones: the belly is on z = 0, wings as they glide
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('body', (0, 0, .36), (0, -.3, .42), 'root')
m.bone('head', (0, -.44, .58), (0, -.62, .72), 'body')
m.bone('crest', (0, -.52, .84), (0, -.30, 1.05), 'head')
m.bone('halo', (0, -.36, .74), (0, -.36, .9), 'body')
m.bones_lr('arm', (.13, -.18, .48), (.72, -.34, .60), 'body')
m.bones_lr('sec', (.42, -.20, .54), (.50, .45, .50), 'arm')
m.bones_lr('hand', (.72, -.34, .60), (1.30, -.18, .66), 'arm')
m.bones_lr('tip', (1.05, -.26, .64), (1.60, .15, .66), 'hand')
m.bone('tail', (0, .38, .34), (0, 1.1, .34), 'body')
m.bones_lr('fork', (.06, .38, .34), (.36, 1.2, .32), 'body')
m.bones_lr('rib', (.10, .34, .42), (.2, 1.2, .5), 'tail')
m.bone('drop', (0, -.1, .02), (0, -.1, -.1), 'body', hidden=True)
m.bone('trail', (0, .3, .4), (0, 1.0, .4), 'body', hidden=True)

# ---- body: a porcelain teardrop with a fire in its breast
m.tube([(0, -.46, .50), (0, -.26, .42), (0, .06, .36), (0, .46, .34)], [(.10, .12), (.20, .20), (.17, .17), (.05, .05)], WHITE, 'body', seg=6)
m.gem('body', (0, -.24, .24), .15, .14, .24, HOT, seg=5, glow=3)
m.pane('body', [(-.10, -.34, .635), (.10, -.34, .635), (.055, .22, .53), (-.055, .22, .53)], GOLD, thick=.05, back=False, metal=True)
# ---- head: a lantern with a beak for a roof, and a crest of flames
m.lathe('head', (0, -.56, .60), [(.10, 0), (.145, .07), (.13, .19)], HOT, seg=6, glow=3)
m.lathe('head', (0, -.56, .60), [(.18, .18), (.13, .26), (.03, .33)], GOLD, seg=6, metal=True)
m.lathe('head', (0, -.56, .55), [(.06, 0), (.13, .06)], GOLD, seg=6, metal=True)
m.cone('head', (0, -.62, .80), (0, -1.02, .62), .10, GOLD, seg=4, turn=pi / 4, metal=True)
for x, L, c in ((0, .40, FIRE), (.09, .30, EMBER), (-.09, .30, EMBER)):
    m.leaf('crest', (x * .6, -.52, .86), (x * 2.4, -.52 + L * .85, .86 + L * .75), .15, (0, -.6, .8), c, HOT, thick=.04, lead=.022)
m.ring('halo', (0, -.34, .74), .27, (.035, .05), TEAM, seg=10, rot=rx(24))

# ---- wings: one gold arm, feathers of glass
UP = (0, -.1, 1)
def feather(b, a, c, w, c1, c2, g1=0, g2=0): m.leaf(b, a, c, w, UP, c1, c2, g1, g2, thick=.035, prof=((.34, .82), (.72, 1)), lead=.03)
for s in (1, -1):
    e = '_l' if s > 0 else '_r'; X = lambda x, y, z: (x * s, y, z); wd = 1
    pair = lambda c1, c2, g1=0, g2=0: (c1, c2, g1, g2) if s > 0 else (c2, c1, g2, g1)
    m.tube([X(.10, -.16, .47), X(.42, -.27, .56), X(.74, -.36, .61)], [.07, .06, .055], GOLD, 'arm' + e, seg=4, metal=True)
    m.tube([X(.74, -.36, .61), X(1.10, -.32, .655)], [.055, .035], GOLD, 'hand' + e, seg=4, metal=True)
    m.gem('hand' + e, X(.74, -.37, .62), .075, .09, .07, HOT, seg=4, glow=3)
    m.pane('arm' + e, [X(.14, -.12, .535), X(.44, -.24, .615), X(.72, -.32, .665), X(.60, -.05, .62), X(.32, .06, .56)][::s], TEAM, thick=.03)
    feather('sec' + e, X(.26, -.08, .50), X(.27, .50, .46), .36, *pair(FIRE, PALE))
    feather('sec' + e, X(.50, -.14, .54), X(.62, .66, .50), .38, *pair(HOT, FIRE, 3, 3))
    feather('hand' + e, X(.76, -.26, .58), X(1.00, .62, .56), .40, *pair(HOT, FIRE))
    feather('hand' + e, X(.94, -.28, .62), X(1.40, .42, .62), .38, *pair(EMBER, HOT, 0, 3))
    feather('tip' + e, X(1.06, -.32, .65), X(1.74, .06, .68), .34, *pair(EMBER, '#ec6a1c'))
# ---- tail: three long flames and two ribbons
m.leaf('tail', (0, .36, .36), (0, 1.26, .34), .30, UP, HOT, HOT, 3, 3, thick=.035, prof=((.40, .8), (.75, 1)), lead=.03)
for s in (1, -1):
    e = '_l' if s > 0 else '_r'
    m.leaf('fork' + e, (.05 * s, .36, .34), (.46 * s, 1.16, .32), .30, UP, *((EMBER, FIRE) if s > 0 else (FIRE, EMBER)), thick=.035, prof=((.40, .8), (.75, 1)), lead=.03)
    m.pane('rib' + e, [(.08 * s, .30, .44), (.17 * s, .32, .44), (.30 * s, .86, .50), (.22 * s, 1.34, .44), (.17 * s, .88, .50)][::s], TEAM, thick=.03)
m.gem('drop', (0, -.12, -.02), .22, .46, .20, FIRE, seg=5, glow=3)
for i in range(4):
    a = i * pi / 2 + .5; m.cone('trail', (.13 * cos(a), .20, .42 + .13 * sin(a)), (.30 * cos(a), 1.3 + .2 * (i % 2), .42 + .3 * sin(a)), .11, (FIRE, HOT)[i % 2], seg=3, glow=3)


for i, w in enumerate(m.w):                             # a big head reads from above
    if set(w) & {'head', 'crest'}: m.v[i] = Vector((0, -.46, .66)) + (m.v[i] - Vector((0, -.46, .66))) * 1.28


# ---- moving
def wings(a, b, c, sweep=0.0, twist=0.0):
    """Lift of arm, hand and tip in degrees; sweep folds back."""
    p = {}
    for e, s in (('_l', 1), ('_r', -1)):
        p['arm' + e] = rz(s * sweep * .9) * ry(-s * a) * rx(twist); p['hand' + e] = rz(s * sweep * .5) * ry(-s * b); p['tip' + e] = rz(s * sweep * .15) * ry(-s * c); p['sec' + e] = rx(-twist * .5) * rz(s * sweep * -.55)
    return p
def beat(t, amp, mid): return wings(mid + amp * wave(t, .25), 2 + amp * .75 * wave(t, .10), 2 + amp * .7 * wave(t, -.02), 4 - 7 * wave(t, 0), 7 * wave(t, 0))
def tails(t, a=1.0, down=0.0, n=1):
    return {'tail': rx(-down + 6 * a * wave(t, .05, n)), 'fork_l': rx(-down + 7 * a * wave(t, -.05, n)) * rz(-3 + 5 * a * wave(t, .1)), 'fork_r': rx(-down + 7 * a * wave(t, -.05, n)) * rz(3 + 5 * a * wave(t, .1)),
            'rib_l': rx(9 * a * wave(t, -.2, n)) * rz(6 * a * wave(t, .3)), 'rib_r': rx(9 * a * wave(t, -.3, n)) * rz(6 * a * wave(t, .4))}
def idle(t):          # upright, treading the air: two beats
    return merge(beat(2 * t % 1, 24, 0), tails(t, 1, 16, 2), {'body': rx(20) * move(0, 0, .30 - .06 * wave(t, .25, 2)) * ry(3 * wave(t)), 'head': rx(-18 + 3 * wave(t, .1, 2)) * rz(16 * wave(t)) * ry(8 * wave(t, .1)),
                 'crest': rx(8 * wave(t, .15, 2)), 'halo': rz(10 * wave(t)) * rx(4 * wave(t, .3, 2))})
def walk(t):          # stretched out, leaning on the air
    return merge(beat(t, 34, 10), tails(t, 1, -4), {'body': rx(-7 + 4 * wave(t, .1)) * move(0, 0, .16 - .08 * wave(t, .2)), 'head': rx(6 - 5 * wave(t, .1)), 'crest': rx(-22 + 9 * wave(t, .1)), 'halo': rx(-10 + 5 * wave(t, .3))})
def dive(t):
    up = bump(t, 0, .24, .42); down = track(t, (.22, 0), (.44, 1), (.56, 1), (.84, 0)); out = bump(t, .46, .64, 1); k = clamp(up + down + out)
    W = blend(wings(0, 0, 0), wings(58, 14, 10, -6), up); W = blend(W, wings(6, 4, 4, 44), down); W = blend(W, wings(46, -8, -14, 0), out * (1 - down))
    base = idle(0); p = {b: v for b, v in base.items()}
    mix = clamp(ramp(t, 0, .2) * (1 - ramp(t, .78, 1))); p = blend(base, merge(W, tails(0, 0, -6)), mix)
    p['body'] = rx(lerp(20, track(t, (0, 20), (.22, 38), (.42, -58), (.54, -30), (.68, 40), (1, 20)), 1)) * move(0, track(t, (0, 0), (.22, .30), (.50, -.85), (.70, -.50), (1, 0)), track(t, (0, .36), (.22, .85), (.48, -.10), (.70, .35), (1, .36)) - .06)
    p['head'] = rx(track(t, (0, -18), (.22, -34), (.42, 14), (.68, -20), (1, -18)))
    f = bump(t, .30, .46, .72)
    if f > .01: p['trail'] = size(f, .4 + .8 * f, f)
    d = ramp(t, .46, .50) * (1 - ramp(t, .62, .70))
    if d > .01: p['drop'] = size(.4 + d) * move(0, -.2 * ramp(t, .46, .66), -.5 * ramp(t, .46, .66))
    return p
m.clip('idle', 2.0, idle)
m.clip('walk', .7, walk, speed=4.2)
m.clip('attack_a', 1.1, dive)
m.attack('attack_a', 'Dive', 'area', .56, 3.5, HOT, damage='fire', radius=1.3, effect='burn', bone='drop', at=(0, -.12, -.02), about='Drops out of the sky and leaves a burning patch.')
def die(t):
    p = blend(idle(0), merge(wings(50, 20, 20, 10), {'body': rx(35) * ry(20) * move(0, 0, .55), 'head': rx(30)}), ramp(t, 0, .16))
    return m.shatter(p, t, spread=.6, up=.7, start=.12, dur=.52)
m.clip('death', 1.3, die)
def born(t):
    p = m.gather(blend(wings(70, 10, 10, 10), idle(0), ramp(t, .6, 1)), t, wide=.8, high=.7, each=.45)
    return p
m.clip('spawn', 1.0, born)
m.done()
