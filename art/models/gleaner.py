"""Gleaner: the Vitrine worker. A great magnifying glass that walks on three stilts, lamp body behind it, tray for the salt on top."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

PORC, GOLD, LEAD = '#f4f1ea', '#e8b64a', '#2b2e3c'


class Glass(Model):      # thrifty shapes, glass panes in lead lines, and bodies that fall apart into and join up from shards
    def raw(self, verts, faces, weights, color, **kw):       # flat ends of tubes and lathes: one polygon and no middle point
        n = getattr(self, 'ends', 0); self.ends = 0
        if n:
            b = len(verts) - 1 - n; faces = [list(range(n, 0, -1))] + faces[n:-n] + [list(range(b, b + n))]
            faces = [[i - 1 for i in f] for f in faces]; verts = verts[1:-1]; weights = weights if isinstance(weights, str) else weights[1:-1]
        super().raw(verts, faces, weights, color, **kw)
    def lathe(self, bone, at, profile, color, seg=12, **kw):
        self.ends = seg; super().lathe(bone, at, profile, color, seg=seg, **kw)
    def tube(self, path, radii, color, bones, seg=6, **kw):
        self.ends = seg if kw.get('cap', True) else 0; super().tube(path, radii, color, bones, seg=seg, **kw)
    def spike(self, bone, base, tip, r, color, seg=4, flat=1.0, **kw):
        a, b = Vector(base), Vector(tip); d = (b - a).normalized(); s = Vector((1, 0, 0)) if abs(d.x) < .9 else Vector((0, 1, 0)); s = (s - d * s.dot(d)).normalized(); u = d.cross(s)
        self.raw([a + s * r * cos(2 * pi * i / seg) + u * r * flat * sin(2 * pi * i / seg) for i in range(seg)] + [b], [[i, (i + 1) % seg, seg] for i in range(seg)] + [list(range(seg))[::-1]], bone, color, **kw)
    def gem(self, bone, a, b, r, color, k=.4, seg=4, flat=1.0, **kw):          # crystal pointed at both ends
        a, b = Vector(a), Vector(b); d = (b - a).normalized(); s = Vector((1, 0, 0)) if abs(d.x) < .9 else Vector((0, 1, 0)); s = (s - d * s.dot(d)).normalized(); u = d.cross(s); c = a.lerp(b, k)
        self.raw([a] + [c + s * r * cos(2 * pi * i / seg) + u * r * flat * sin(2 * pi * i / seg) for i in range(seg)] + [b],
                 [[0, 1 + (i + 1) % seg, 1 + i] for i in range(seg)] + [[1 + i, 1 + (i + 1) % seg, seg + 1] for i in range(seg)], bone, color, **kw)
    def ring(self, bone, at, R, r, color, rot=None, n=14, seg=4, a0=0, a1=360, flat=1.0, thin=.12, **kw):      # lies flat unless rot turns it
        q = rot.q if rot else Quaternion(); at = Vector(at); full = a1 - a0 >= 360; v, f = [], []
        for i in range(n if full else n + 1):
            a = math.radians(a0 + (a1 - a0) * i / n); rr = r if full else r * (thin + (1 - thin) * sin(pi * i / n))
            for j in range(seg):
                b = 2 * pi * j / seg; v.append(at + q @ Vector(((R + rr * cos(b)) * cos(a), (R + rr * cos(b)) * sin(a), rr * flat * sin(b))))
        for i in range(n):
            for j in range(seg): f.append([i * seg + j, (i + 1) % (n if full else n + 1) * seg + j, (i + 1) % (n if full else n + 1) * seg + (j + 1) % seg, i * seg + (j + 1) % seg])
        self.raw(v, f, bone, color, **kw)
    def pane(self, bone, outline, thick, color, at=(0, 0, 0), rot=None, frame=LEAD, inset=.8, glow=0, **kw):    # glass in a lead frame
        n = len(outline); cx, cz = sum(p[0] for p in outline) / n, sum(p[1] for p in outline) / n
        self.plate(bone, outline, thick * .6, frame, at, rot, **{k: v for k, v in kw.items() if k != 'color2'})
        self.plate(bone, [(cx + (x - cx) * inset, cz + (z - cz) * inset) for x, z in outline], thick * 1.9, color, at, rot, glow=glow, metal=not glow, **kw)

    # ---- shards
    def shards(self, base, pieces):
        """For each piece: middle, turned points around it, moved frame."""
        d = self.deltas(base); own = {}
        for b in self.order: own[b] = b if b in pieces else own.get(self.bones[b][2])
        pts = {b: [] for b in pieces}
        for v, w in zip(self.v, self.w):
            b = max(w, key=w.get)
            if b not in self.hidden and own[b]: pts[own[b]].append(d[b] @ v)
        out = {}
        for b, p in pts.items():
            c = sum(p, Vector()) / max(len(p), 1); out[b] = (c, [x - c for x in p], d[b])
        return out
    def frames(self, base, want):
        """Pose in which the bones of `want` have these moved frames; the others keep to their parents."""
        pose, d = dict(base), {}
        for b in self.order:
            h, _, par = self.bones[b]; up = d[par] if par else Matrix()
            if b in want:
                l = up.inverted() @ want[b]; loc, q, s = l.decompose(); pose[b] = Pose(q, (l @ h) - h, s)
            p = pose.get(b) or (Pose(s=(.001,) * 3) if b in self.hidden else Pose())
            d[b] = up @ Matrix.Translation(h + p.loc) @ p.q.to_matrix().to_4x4() @ Matrix.Diagonal((*p.s, 1)) @ Matrix.Translation(-h)
        return pose
    def shatter(self, base, pieces, seconds, start=.18, force=.75, lights=()):
        """A death clip: every piece jumps off, tumbles, lands on its flat side and slides a little. lights go out."""
        rng = random.Random(7); info = {}
        for b, (c, p, d) in self.shards(base, pieces).items():
            best = None
            for _ in range(60):
                q = Quaternion((rng.gauss(0, 1), rng.gauss(0, 1), rng.gauss(0, 1), rng.gauss(0, 1))).normalized(); z = [(q @ x).z for x in p]
                if best is None or max(z) - min(z) < best[0]: best = (max(z) - min(z), q)
            out = Vector((c.x + rng.uniform(-.2, .2), c.y + rng.uniform(-.2, .2), 0)); out = out.normalized() * force * rng.uniform(.5, 1.25)
            info[b] = (c, p, d, best[1], out, rng.uniform(.3, 1.1), start * seconds + .10 * (1 - clamp(c.z / self.height)))
        def fn(t):
            s = t * seconds; want = {}
            for b, (c, p, d, q1, out, up, t0) in info.items():
                u = max(s - t0, 0); lo1 = -min((q1 @ x).z for x in p) + .01; T = (up + math.sqrt(up * up + 19.6 * max(c.z - lo1, 0.0) + .001)) / 9.8
                q = Quaternion().slerp(q1, clamp(u / T)); lo = -min((q @ x).z for x in p) + .01
                z = c.z + up * u - 4.9 * u * u
                if u > T: z = lo1 + .07 * abs(sin(pi * (u - T) / .2)) * clamp(1 - (u - T) / .4)
                elif u > 0: z = max(z, min(lo, c.z + .02))
                k = 1 - (1 - clamp(u / (T + .35))) ** 2
                want[b] = Matrix.Translation(Vector((c.x + out.x * k, c.y + out.y * k, z))) @ q.to_matrix().to_4x4() @ Matrix.Translation(-c) @ d
            pose = self.frames(base, want); k = 1 - ramp(s, start * seconds, start * seconds + .3) + .35 * bump(t, start * .4, start, start * 1.4)
            for b in lights: pose[b] = pose.get(b, Pose()) * size(max(k, .01))
            return pose
        return fn
    def gather(self, base, pieces, lights=(), far=.9):
        """A spawn clip: shards rise in a turning ring and join from below upwards, then the lamp lights."""
        rng = random.Random(3); sh = self.shards(base, pieces); top = max(c.z for c, _, _ in sh.values()); info = {b: Quaternion((rng.gauss(0, 1), rng.gauss(0, 1), rng.gauss(0, 1), rng.gauss(0, 1))).normalized() for b in sh}
        def fn(t):
            want = {}
            for i, (b, (c, p, d)) in enumerate(sh.items()):
                o = .32 * c.z / top; k = ramp(t, o, o + .52); r = (1 - k); a = 2 * pi * i / len(sh) + 2.6 * r; s = lerp(.02, 1, ramp(t, -.12 + o * .3, o + .28))
                at = c * k + Vector((cos(a) * far, sin(a) * far, .15 + c.z * .5)) * r
                want[b] = Matrix.Translation(at) @ Quaternion().slerp(info[b], r).to_matrix().to_4x4() @ Matrix.Diagonal((s, s, s, 1)) @ Matrix.Translation(-c) @ d
            pose = self.frames(base, want) if t < 1 else dict(base)
            for b in lights: pose[b] = pose.get(b, Pose()) * size(max(ramp(t, .74, .9) + .5 * bump(t, .74, .87, 1), .01))
            return pose
        return fn


WARM, CLEAR, SHINE, SALT = '#ffd980', '#5fb4d6', '#f3fdff', '#ffd3e2'
m = Glass('gleaner', 'Gleaner', height=1.6, side='vit', about='A magnifying glass on stilts that carries its salt on a tray, like a waiter.')

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('body', (0, .06, .84), (0, .06, 1.10), 'root')
m.bone('lamp', (0, .06, .95), (0, .06, 1.05), 'body')
m.bone('tray', (0, .06, 1.14), (0, .06, 1.22), 'body')
m.bone('load', (0, .06, 1.20), (0, .06, 1.40), 'tray', hidden=True)
m.bone('neck', (0, -.06, .86), (0, -.34, .84), 'body')
LC = Vector((0, -.40, 1.13)); Q = rx(-65); AX = Q.q @ Vector((0, 0, 1))
m.bone('lens', LC, LC + AX * .2, 'neck')
m.bone('ray', LC + AX * .05, LC + AX * .3, 'lens', hidden=True)
m.bone('spot', (0, -1.42, .06), (0, -1.42, .2), 'root', hidden=True)
m.bone('chip', (0, -1.42, .08), (0, -1.42, .2), 'root', hidden=True); m.bone('chip2', (0, -1.42, .08), (0, -1.42, .2), 'root', hidden=True)
LEGS = []
for n, a, ph in (('_l', -28, 0), ('_r', 208, 1 / 3), ('_b', 90, 2 / 3)):
    e = Vector((cos(math.radians(a)), sin(math.radians(a)), 0)); o = Vector((0, .06, 0))
    h, k, f = o + e * .13 + Vector((0, 0, .86)), o + e * .47 + Vector((0, 0, 1.03)), o + e * .62 + Vector((0, 0, .03))
    m.bone('hip' + n, h, k, 'body'); m.bone('shin' + n, k, f, 'hip' + n)
    LEGS.append(dict(u='hip' + n, l='shin' + n, phase=ph, bend=tuple(e * .7 + Vector((0, 0, 1)))))
    m.tube([h, k], [.055, .045], GOLD, 'hip' + n, seg=5, metal=True)
    m.gem('shin' + n, k - Vector((0, 0, .09)), k + Vector((0, 0, .15)), .09, GOLD, seg=5, metal=True)
    m.tube([k, f + Vector((0, 0, .12))], [.060, .034], PORC, 'shin' + n, seg=5)
    m.gem('shin' + n, f + Vector((0, 0, .20)), f - Vector((0, 0, .03)), .065, LEAD, k=.45, seg=4)

# ---- lamp body with the tray on top
C = (0, .06, 0)
m.lathe('body', C, [(.05, .74), (.15, .82), (.17, .89)], GOLD, seg=8, metal=True)
m.lathe('lamp', C, [(.14, .89), (.16, .98), (.13, 1.08)], WARM, seg=8, glow=2)
m.lathe('body', C, [(.17, 1.07), (.10, 1.15)], PORC, seg=8)
m.lathe('tray', C, [(.10, 1.13), (.24, 1.18), (.27, 1.24), (.20, 1.24)], TEAM, seg=10)
m.lathe('lamp', C, [(.20, 1.19), (.17, 1.25), (.07, 1.28)], WARM, seg=8, glow=2)      # the light also shines up through the tray
for a, b, r in (((.02, .05, 1.20), (.03, .03, 1.62), .13), ((-.09, .10, 1.20), (-.22, .15, 1.47), .10), ((.10, .13, 1.20), (.23, .20, 1.49), .095), ((.0, -.06, 1.20), (-.04, -.15, 1.44), .08)):
    m.gem('load', a, b, r, SALT, k=.6, seg=5, color2='#ffffff')

# ---- the great lens, hung in a fork
m.tube([(0, -.02, .82), (0, -.24, .60), LC + Vector((0, .01, -.52))], [.06, .055, .06], GOLD, 'neck', seg=5, metal=True)
m.ring('neck', LC, .535, .05, GOLD, rot=rx(-90), n=8, a0=180, a1=360, thin=.7, metal=True)
m.lathe('lens', LC, [(.22, -.08), (.42, -.015), (.42, .015), (.22, .08)], CLEAR, seg=12, rot=Q, metal=True, color2='#a5dcf0')
for a in range(0, 360, 90): m.ring('lens', LC, .43, .075, TEAM if a % 180 else GOLD, rot=Q, n=4, a0=a - 45, a1=a + 45, thin=1, metal=not a % 180)
m.gem('lens', LC - AX * .17, LC + AX * .17, .19, WARM, k=.5, seg=6, glow=1.6)      # the lamp seen through the glass
for s in (1, -1): m.gem('lens', LC + Q.q @ Vector((-.30, .02, .075 * s)), LC + Q.q @ Vector((-.08, .29, .075 * s)), .055, SHINE, k=.5, seg=4, flat=.6)
m.gem('lens', LC + Q.q @ Vector((0, .44, 0)), LC + Q.q @ Vector((0, .66, 0)), .06, GOLD, k=.35, metal=True)

# ---- light and flying salt
E = LC + AX * 1.55
m.tube([LC + AX * .05, E], [.11, .025], '#fff6d0', 'ray', seg=6, glow=3.5)
S0 = Vector((0, -1.42, .06))
m.ball('spot', S0, (.13, .13, .10), WARM, seg=6, rings=4, glow=4)
for i in range(5):
    a = 2 * pi * i / 5 + .3; m.spike('spot', S0, S0 + Vector((cos(a) * .3, sin(a) * .3, .10 + .08 * (i % 2))), .045, WARM, seg=3, glow=4)
for b in ('chip', 'chip2'): m.gem(b, S0, S0 + Vector((0, 0, .16)), .055, SALT, seg=4)


def idle(t):
    peek = bump(t, .30, .42, .72); hop = bump(t, .78, .84, .92)
    p = {'body': move(0, 0, -.03 + .018 * wave(t)) * rz(8 * peek) * ry(4 * peek), 'lens': rz(24 * peek - 14 * bump(t, .02, .14, .30)) * ry(22 * peek) * rx(6 * wave(t) + 10 * peek),
         'neck': rz(8 * peek), 'tray': ry(-5 * peek + 2 * wave(t, .2)), 'lamp': size(1 + .05 * wave(t, 0, 2))}
    m.plant(p, LEGS)
    g = LEGS[0]; m.reach(p, g['u'], g['l'], m.bones['shin_l'][1] + Vector((.02, -.06, .13)) * hop, g['bend'])       # taps with a foot, waiting
    return p


def walk(t):
    p = {'body': move(.035 * wave(t, .08), -.03, -.05 + .028 * wave(t, 0, 3)) * rx(-7) * ry(5 * wave(t, .08)), 'lens': rx(5 + 6 * wave(t, .1, 3)) * rz(4 * wave(t)), 'tray': rx(6 + 4 * wave(t, .4, 3)) * ry(-5 * wave(t, .02)),
         'lamp': size(1 + .05 * wave(t, 0, 3)), 'neck': rx(3 * wave(t, 0, 3))}
    return m.step(p, t, LEGS, .62, .20, duty=.64)


def work(t):
    j = .5 + .5 * wave(t, 0, 4); c1, c2 = (t * 2) % 1, (t * 2 + .5) % 1
    chip = lambda c, s: move(s * .42 * c, .10 * c, .75 * 4 * c * (1 - c) * .8) * rz(300 * c) * rx(200 * c) * size(sin(pi * min(c * 1.15, 1)) + .01)
    p = {'body': move(0, .05, -.10 + .012 * wave(t, 0, 2)) * rx(-10), 'neck': rx(5), 'lens': rx(-46 + 1.2 * wave(t, 0, 2)) * rz(3 * wave(t)), 'tray': rx(8), 'lamp': size(1.08 + .08 * wave(t, 0, 4)),
         'ray': size(.7 + .5 * j, 1, 1), 'spot': size(.75 + .4 * j) * rz(60 * wave(t)), 'chip': chip(c1, 1), 'chip2': chip(c2, -1)}
    return m.plant(p, LEGS)


def attack(t):
    w, f = bump(t, .02, .30, .48), bump(t, .36, .44, .86)
    p = idle(0); lamp = 1 + .35 * w + .1 * f
    p = merge({b: v for b, v in p.items() if b in ('body', 'neck', 'lens', 'tray')}, {'body': move(0, .09 * w - .10 * f, -.07 * w - .02 * f) * rx(12 * w - 8 * f), 'lens': rx(22 * w - 24 * f), 'tray': rx(-10 * w + 14 * f)})
    p['lamp'] = size(lamp)
    if .36 < t < .8: p['ray'] = size(1.15 * f + .01)
    return m.plant(p, LEGS)


m.clip('idle', 3.0, idle)
m.clip('walk', .9, walk, speed=.62 / (.64 * .9))
m.clip('attack_a', 1.0, attack)
m.attack('attack_a', 'Burning glass', 'beam', .44, 4, WARM, damage='fire', bone='lens', at=tuple(LC + AX * .08), about='A thin hot ray, meant for salt.')
m.clip('work', 1.6, work)
P = ['body', 'tray', 'neck', 'lens'] + [g[k] for g in LEGS for k in 'ul']
m.clip('spawn', 1.0, m.gather(idle(0), P, ['lamp']))
m.clip('death', 1.4, m.shatter(idle(0), P, 1.4, lights=['lamp']))
m.done()
