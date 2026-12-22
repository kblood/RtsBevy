"""Sunlance: a sunflower on stilts that is a cannon. A dish of glass panes throws the sun into a lance that floats through three rings."""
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


SUN, PALE, HOT, AMBER = '#ffd23e', '#fff0a8', '#fff3b8', '#d99a16'
m = Glass('sunlance', 'Sunlance', height=2.8, side='vit', about='A heliograph on four long legs. It opens like a sunflower and burns one line through everybody.')

# ---- bones
AX, DY = 1.78, .42                                      # height of the lance, place of the dish
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('body', (0, .16, 1.10), (0, .16, 1.4), 'root')
LEGS = []
for n, sx, sy, ph in (('fl', 1, -1, 0), ('br', -1, 1, .06), ('fr', -1, -1, .5), ('bl', 1, 1, .56)):
    hip, knee, foot = (.24 * sx, .16 + .20 * sy, 1.12), (.68 * sx, .16 + .62 * sy, 1.46), (.86 * sx, .16 + .84 * sy, 0)
    m.bone('u_' + n, hip, knee, 'body'); m.bone('l_' + n, knee, foot, 'u_' + n)
    LEGS.append(dict(u='u_' + n, l='l_' + n, phase=ph, bend=(sx, sy, 1.6)))
m.bone('bob', (0, .16, .92), (0, .16, .6), 'body')
m.bones_lr('cloth', (.27, .16, 1.30), (.42, .16, .8), 'body')
m.bone('gun', (0, .22, 1.50), (0, .22, AX), 'body')
m.bone('lance', (0, .1, AX), (0, -1.9, AX), 'gun')
m.bone('ring1', (0, -.28, AX), (0, -.4, AX), 'gun')
m.bone('ring2', (0, -.80, AX), (0, -.9, AX), 'gun')
m.bone('ring3', (0, -1.24, AX), (0, -1.34, AX), 'gun')
m.bone('dish', (0, DY, AX), (0, DY - .2, AX), 'gun')
TILT = math.radians(16); F = Vector((0, -cos(TILT), sin(TILT))); U = Vector((0, sin(TILT), cos(TILT))); C = Vector((0, DY, AX))
def P(r, a, f=0.0): return C + (Vector((1, 0, 0)) * cos(a) + U * sin(a)) * r + F * f
N = 8; A = [2 * pi * (i + .5) / N for i in range(N)]    # the rays stand on the lead lines
for i, a in enumerate(A): m.bone(f'ray{i}', P(.79, a, .12), P(1.15, a, .1), 'dish')
m.bones_lr('rib', (.52, DY + .12, AX + .46), (.62, DY + .75, AX + .3), 'dish')
m.bone('flash', (0, -1.95, AX), (0, -2.2, AX), 'lance', hidden=True)
m.bone('core', (0, .16, AX), (0, 0, AX), 'dish')

# ---- legs: porcelain stilts with gold knees
for g in LEGS:
    (h, k, _), (_, f, _) = m.bones[g['u']], m.bones[g['l']]
    m.tube([h, k], [.10, .07], LEAD, g['u'], seg=5)
    m.gem(g['l'], k + Vector((0, 0, .01)), .14, .17, .13, GOLD, seg=5, metal=True)
    m.tube([k.lerp(f, .04), k.lerp(f, .3), k.lerp(f, .84)], [.06, .105, .05], WHITE, g['l'], seg=5)
    m.cone(g['l'], k.lerp(f, .80), f, .085, GOLD, seg=5, metal=True)

# ---- body: a porcelain lantern, and a plumb bob that swings under it
m.lathe('body', (0, .16, 0), [(.10, .90), (.27, 1.02), (.33, 1.20), (.22, 1.38), (.12, 1.52)], WHITE, seg=8)
m.lathe('body', (0, .16, 0), [(.345, 1.13), (.345, 1.21)], GOLD, seg=8, metal=True)
m.tube([(0, .16, .92), (0, .16, .70)], .022, LEAD, 'bob', seg=4)
m.gem('bob', (0, .16, .62), .11, .10, .26, SUN, seg=5, glow=2)
for s in (1,):
    m.pane('cloth_l', [(.25, -.06, 1.34), (.44, -.10, .84), (.47, .16, .70), (.44, .42, .84), (.25, .38, 1.34)][::1], TEAM, thick=.05, mirror=True)
    m.pane('cloth_l', [(.435, -.115, .87), (.435, -.115, .79), (.475, .16, .65), (.435, .435, .79), (.435, .435, .87), (.475, .16, .73)], GOLD, thick=.07, metal=True, mirror=True)

# ---- the yoke and the dish
m.tube([(0, .20, 1.46), (0, .30, 1.62), (0, .52, AX - .05)], [.10, .08, .12], GOLD, 'gun', seg=6, metal=True)
for i in range(N):
    a, b = A[i], A[(i + 1) % N]; g = .05
    m.raw([P(.10, a, -.10), P(.76, a, .10), P(.76, b, .10), P(.10, b, -.10)], [[3, 2, 1, 0]], 'dish', TEAM if i % 2 else WHITE)      # back
    m.raw([P(.10, a, -.05), P(.76, a, .13), P(.76, b, .13), P(.10, b, -.05)], [[0, 1, 2, 3]], 'dish', LEAD)                            # lead behind the glass
    q = [P(.22, a + g * 3, .02), P(.69, a + g, .15), P(.69, b - g, .15), P(.22, b - g * 3, .02)]
    m.raw(q, [[0, 1, 2, 3]], 'dish', SUN if i % 2 else PALE, glow=2 if i % 2 else 0)
m.ring('dish', P(0, 0, .12), .765, (.055, .075), GOLD, seg=16, rot=rx(16), metal=True)
for i, a in enumerate(A):
    m.leaf(f'ray{i}', P(.79, a, .12), P(1.20, a, .17), .42, F, GOLD, AMBER, thick=.06, prof=((.28, 1),), lead=0)
m.ball('core', (0, .20, AX), .17, HOT, seg=8, rings=5, glow=4)

# ---- the lance floats through three rings, each smaller
m.tube([(0, .10, AX), (0, -.25, AX), (0, -1.35, AX)], [.05, .095, .075], SUN, 'lance', seg=5, glow=2)
m.cone('lance', (0, -1.35, AX), (0, -1.92, AX), .115, HOT, seg=5, glow=4)
m.tube([(0, -1.30, AX), (0, -1.40, AX)], [.13, .13], GOLD, 'lance', seg=5, metal=True)
m.ring('ring1', (0, -.30, AX), .47, (.05, .085), TEAM, seg=14)
m.ring('ring2', (0, -.80, AX), .34, (.045, .075), WHITE, seg=12)
m.ring('ring3', (0, -1.22, AX), .23, (.045, .065), GOLD, seg=10, metal=True)
for b, y, R in (('ring1', -.30, .47), ('ring2', -.80, .34), ('ring3', -1.22, .23)):       # three gold stays in each ring
    for i in range(3):
        a = pi / 2 + i * 2 * pi / 3; m.cone(b, (R * cos(a), y, AX + R * sin(a)), (.11 * cos(a), y, AX + .11 * sin(a)), .05, GOLD, seg=3, metal=True)
for i in range(6):
    a = i * pi / 3; m.cone('flash', (0, -1.95, AX), (.55 * cos(a), -2.05, AX + .55 * sin(a)), .06, HOT, seg=3, glow=4)
m.cone('flash', (0, -1.9, AX), (0, -3.2, AX), .13, HOT, seg=5, glow=4)
m.pane('rib_l', [(.46, DY + .10, AX + .52), (.62, DY + .10, AX + .40), (.76, DY + .80, AX + .12), (.62, DY + .72, AX + .22), (.56, DY + .82, AX + .28)], TEAM, thick=.035, mirror=True)


# ---- moving
def rays(k, t=0): return {f'ray{i}': Pose(Quaternion(-Vector((-sin(a), 0, cos(a))), math.radians(k + 4 * wave(t, i / N)))) for i, a in enumerate(A)}   # k > 0 folds forward
def calm(t):
    return merge(rays(38, t), {
        'body': move(0, 0, -.03 + .025 * wave(t)), 'gun': rx(2 * wave(t, .1)), 'dish': rx(2.5 * wave(t, -.1)), 'bob': rx(7 * wave(t, .2)) * ry(6 * wave(t, .45)),
        'ring1': ry(12 * wave(t)) * move(0, .02 * wave(t, .1), 0), 'ring2': ry(-20 * wave(t, .1)) * move(0, .03 * wave(t, .2), .01 * wave(t, .3)), 'ring3': ry(28 * wave(t, .2)) * move(0, .04 * wave(t, .3), 0),
        'rib_l': rx(6 * wave(t, .3)), 'rib_r': rx(6 * wave(t, .5)), 'cloth_l': ry(-3 * wave(t)), 'cloth_r': ry(3 * wave(t)), 'core': size(1 + .08 * wave(t, .2))})
def idle(t): return m.plant(calm(t), LEGS)
STRIDE, LEN, DUTY = .95, 1.1, .64
def walk(t):
    p = merge(rays(52, t), {
        'body': move(.045 * wave(t, .1), 0, -.05 + .05 * wave(t, .12, 2)) * ry(3.5 * wave(t, .1)) * rx(2 * wave(t, .3, 2)) * rz(3 * wave(t)),
        'gun': rx(-3 - 2.5 * wave(t, .1, 2)) * ry(-3 * wave(t, .05)), 'dish': rx(3 * wave(t, 0, 2)), 'bob': rx(-12 + 14 * wave(t, 0, 2)) * ry(14 * wave(t, .3)),
        'ring1': move(0, .02 * wave(t, .1, 2), 0), 'ring2': move(0, .035 * wave(t, .2, 2), .015 * wave(t, .1, 2)), 'ring3': move(0, .05 * wave(t, .3, 2), .025 * wave(t, .2, 2)),
        'rib_l': rx(12 + 10 * wave(t, .1, 2)), 'rib_r': rx(12 + 10 * wave(t, .35, 2)), 'cloth_l': ry(-6 - 6 * wave(t, .1)), 'cloth_r': ry(6 - 6 * wave(t, .1))})
    return m.step(p, t, LEGS, STRIDE, .34, duty=DUTY)
def shoot(t):
    k = track(t, (0, 0), (.34, 1), (.50, 1), (.56, 0), (1, 0)); fire = bump(t, .48, .54, .86); kick = track(t, (.48, 0), (.55, 1), (.68, .8), (1, 0)); op = track(t, (0, 0), (.36, 1), (.8, 1), (1, 0))
    p = merge(calm(0), {
        'body': move(0, .26 * kick + .08 * k, -.22 * k - .10 * kick) * rx(11 * kick - 4 * k), 'gun': rx(-10.5 * kick + 4 * k),
        'ring1': move(0, .20 * k - .10 * fire, 0) * ry(120 * op) * size(1 + .14 * fire), 'ring2': move(0, .32 * k - .14 * fire, 0) * ry(-120 * op) * size(1 + .18 * fire), 'ring3': move(0, .42 * k - .18 * fire, 0) * ry(240 * op) * size(1 + .25 * fire),
        'lance': move(0, .22 * k - .10 * fire + .2 * kick, 0), 'core': size(1 + .7 * k + .3 * fire), 'bob': rx(-26 * kick * cos(9 * t)),
        'rib_l': rx(26 * kick), 'rib_r': rx(26 * kick), 'cloth_l': ry(-16 * kick), 'cloth_r': ry(16 * kick)}, rays(-58 * op))
    if fire > .01: p['flash'] = size(fire, .3 + .9 * fire, fire) * ry(160 * t)
    return m.plant(p, LEGS)
m.clip('idle', 2.6, idle)
m.clip('walk', LEN, walk, speed=STRIDE / (DUTY * LEN))
m.clip('attack_a', 1.2, shoot)
m.attack('attack_a', 'Sun line', 'beam', .64, 9.0, SUN, damage='fire', radius=.4, bone='lance', at=(0, -1.92, AX), about='One long ray that goes through everybody who stands in the line.')
def die(t):
    p = m.plant(merge(calm(0), {'body': rx(-8 * ramp(t, 0, .16)) * move(0, 0, -.18 * ramp(t, 0, .16))}), LEGS)
    return m.shatter(p, t, spread=.55, up=.8, start=.14, dur=.5)
m.clip('death', 1.4, die)
m.clip('spawn', 1.2, lambda t: m.gather(idle(0), t, wide=1.1, high=1.3))
m.done()
