"""Drift Nest: a coral cradle with five stalks, on each a great bubble in which a flyer ripens."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from forge import *

class Lean(Model):       # thrifty shapes: small things get few sides, spikes are plain cones, small boxes have sharp edges
    def raw(self, verts, faces, weights, color, **kw):       # flat ends of tubes and lathes: one polygon and no middle point
        n = getattr(self, 'ends', 0); self.ends = 0
        if n:
            b = len(verts) - 1 - n; faces = [list(range(n, 0, -1))] + faces[n:-n] + [list(range(b, b + n))]
            faces = [[i - 1 for i in f] for f in faces]; verts = verts[1:-1]; weights = weights if isinstance(weights, str) else weights[1:-1]
        super().raw(verts, faces, weights, color, **kw)
    def lathe(self, bone, at, profile, color, seg=12, **kw):
        self.ends = seg; super().lathe(bone, at, profile, color, seg=seg, **kw)
    def ball(self, bone, at, r, color, seg=10, rings=7, **kw):
        x = max(r) if isinstance(r, tuple) else r; s, g = (5, 3) if x < .036 else (6, 4) if x < .062 else (7, 5) if x < .125 else (9, 6) if x < .2 else (12, 8)
        super().ball(bone, at, r, color, seg=min(seg, s), rings=min(rings, g), **kw)
    def tube(self, path, radii, color, bones, seg=8, **kw):
        x = max(max(r) if isinstance(r, (tuple, list)) else r for r in (radii if isinstance(radii, (tuple, list)) else [radii]))
        n = min(seg, 4 if x < .036 else 5 if x < .05 else 6 if x < .085 else 8 if x < .16 else 14); self.ends = n if kw.get('cap', True) else 0
        super().tube(path, radii, color, bones, seg=n, **kw)
    def spike(self, bone, base, tip, r, color, seg=6, flat=1.0, **kw):
        a, b = Vector(base), Vector(tip); d = (b - a).normalized(); s = (Vector((1, 0, 0)) if abs(d.x) < .9 else Vector((0, 1, 0))); s = (s - d * s.dot(d)).normalized(); u = d.cross(s); n = min(seg, 4 if r < .025 else 5)
        self.raw([a + s * r * cos(2 * pi * i / n) + u * r * flat * sin(2 * pi * i / n) for i in range(n)] + [b], [[i, (i + 1) % n, n] for i in range(n)] + [list(range(n))[::-1]], bone, color, **kw)
    def box(self, bone, at, size3, color, rot=None, bevel=0, taper=1.0, **kw):
        if bevel: return super().box(bone, at, size3, color, rot=rot, bevel=bevel, taper=taper, **kw)
        q = rot.q if rot else Quaternion(); x, y, z = (s / 2 for s in size3); k = taper
        self.raw([Vector(at) + q @ Vector(p) for p in ((-x, -y, -z), (x, -y, -z), (x, y, -z), (-x, y, -z), (-x * k, -y * k, z), (x * k, -y * k, z), (x * k, y * k, z), (-x * k, y * k, z))],
                 [[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], bone, color, **kw)
    def bands(self, bone, rings, colors, seg=16, f=None, **kw):
        """Rings (radius, height) from outside to inside, one colour for each strip. f(angle, i) -> (radius factor, height factor). None as a colour: a hole."""
        pts = [[Vector((r * (k := f(2 * pi * j / seg, i) if f else (1, 1))[0] * cos(2 * pi * j / seg), r * k[0] * sin(2 * pi * j / seg), z * k[1])) for j in range(seg)] for i, (r, z) in enumerate(rings)]
        for a, b, c in zip(pts, pts[1:], colors):
            if c: self.raw(a + b, [[j, (j + 1) % seg, seg + (j + 1) % seg, seg + j] for j in range(seg)], bone, c, **kw)
    def disc(self, bone, at, r, color, seg=14, **kw):
        self.raw([Vector(at) + Vector((r * cos(2 * pi * j / seg), r * sin(2 * pi * j / seg), 0)) for j in range(seg)], [list(range(seg))], bone, color, **kw)
    def patch(self, bone, at, r, look, outline, color, turn=0, **kw):
        """A flat picture laid on a ball: outline (right, up) in ball radii, look: the way it faces."""
        n = Vector(look).normalized(); a = Vector((0, 0, 1)).cross(n).normalized(); b = n.cross(a); q = Quaternion(n, math.radians(turn)); a, b = q @ a, q @ b
        p = [Vector(at) + (n + a * x + b * y).normalized() * r for x, y in [(0, 0)] + list(outline)]; k = len(outline)
        self.raw(p, [[0, 1 + i, 1 + (i + 1) % k] for i in range(k)], bone, color, shade=0, **kw)
    def frill(self, bone, at, r0, r1, n, color, dz=0.0, a0=0.0, span=360, thick=.07, up=(0, 0, 1), wide=.95, **kw):
        """A ring of n broad petals from radius r0 to r1, dz higher at the tips."""
        for i in range(n):
            a = math.radians(a0 + span * i / n); w = math.radians(span / n) * wide / 2; c = Vector(at)
            P = lambda r, t, z: c + Vector((r * cos(a + t), r * sin(a + t), z))
            top = [P(r0, -w * .8, 0), P(lerp(r0, r1, .6), -w, dz * .6), P(r1, -w * .45, dz), P(r1, w * .45, dz), P(lerp(r0, r1, .6), w, dz * .6), P(r0, w * .8, 0)]
            self.raw(top + [p - Vector((0, 0, thick)) for p in top], [[0, 1, 2, 3, 4, 5], [11, 10, 9, 8, 7, 6]] + [[j + 6, (j + 1) % 6 + 6, (j + 1) % 6, j] for j in range(5)], bone, color, **kw)


CORAL, TEAL, VIOLET, SAND, SPOT = '#ff7d6b', '#1f9e9a', '#4b2f7a', '#f0d9ae', '#7dfff0'

AQUA, PALE, STALK, DARK = '#1f93a6', '#c2fff2', '#17807f', '#3a2466'
m = Lean('driftnest', 'Drift Nest', height=6.6, side='brine', about='Bubbles on tall stalks. Puffers, Mantas and Lanterns ripen in them.')
#        bubble centre, radius, foot, what is inside
B = {'a': ((.05, 1.55, 5.35), 1.05, (0, .95), 'manta'), 'b': ((1.72, .45, 4.0), .86, (.95, .35), 'lantern'), 'c': ((-1.75, .35, 3.45), .84, (-.95, .3), 'puffer'),
     'd': ((1.6, -1.45, 2.35), .66, (1.05, -.75), 'puffer'), 'e': ((-1.62, -1.5, 1.95), .62, (-1.05, -.8), 'manta')}
MID = {}
m.bone('root', (0, 0, 0), (0, 0, .3))
m.bone('bed', (0, 0, 0), (0, 0, .6), 'root')
m.bone('nest', (0, -.25, .4), (0, -.25, .9), 'bed')
for k, (c, r, f, _) in B.items():
    c = Vector(c); f = Vector((f[0], f[1], .3)); mid = f.lerp(c, .5) + Vector((f.x - c.x, f.y - c.y, 0)) * .35
    MID[k] = mid; m.bone(k + '1', f, mid, 'root')
    if k != 'e': m.bone(k + '2', mid, c - Vector((0, 0, r)), k + '1')      # the shortest stalk is one piece
    m.bone(k + '3', c - Vector((0, 0, r)), c, k + ('1' if k == 'e' else '2'))
m.bone('free', (0, -.25, .8), (0, -.25, 1.2), 'root', hidden=True)
m.bone('exit', (0, -3.1, 0), (0, -3.5, 0), 'root')

# ---- bed of sand and coral, the cradle in the middle
wob = lambda a, i: (1 + .05 * sin(5 * a + .6) * (i < 3), 1)
m.bands('bed', [(2.5, 0), (2.42, .24), (1.95, .46), (1.25, .5)], [VIOLET, SAND, TEAL], seg=18, f=wob)
m.disc('bed', (0, 0, .48), 1.3, '#17706f', shade=0)
m.bands('nest', [(1.02, .4), (1.12, .72), (.92, .92), (.68, .74), (.5, .5)], [CORAL, CORAL, '#ffb09c', '#b8476a'], seg=12, f=lambda a, i: (1, 1))
for v in range(len(m.v) - 96, len(m.v)): m.v[v].y -= .25
m.disc('nest', (0, -.25, .52), .55, DARK, shade=0)
for x, y, r in ((-.5, .12, .24), (.5, .12, .24)): m.ball('nest', (x, y, .84), (r, r, r * 1.2), SPOT, glow=1.6, seg=7, rings=4)
# a young puffer sits in the cradle
m.ball('nest', (0, -.32, .98), (.46, .44, .40), '#f0d9ae', seg=10, rings=6, color2='#ffb347')
for a, h in ((20, .1), (90, .1), (160, .1), (50, .75), (130, .75), (-20, .5), (200, .5), (90, 1.2)):
    a = math.radians(a); d = Vector((cos(a) * cos(h), sin(a) * cos(h), sin(h))); q = Vector((0, -.32, .98)); m.spike('nest', q + d * .38, q + d * .68, .1, VIOLET)
for x in (-1, 1):
    m.ball('nest', (x * .2, -.66, 1.12), (.15, .12, .16), '#ffffff', seg=7, rings=4, shade=0); m.ball('nest', (x * .2, -.755, 1.14), (.08, .06, .09), DARK, seg=6, rings=3)
    m.plate('nest', [(0, -.09), (.3, -.16), (.36, .06), (.26, .2), (0, .1)] if x > 0 else [(0, .1), (-.26, .2), (-.36, .06), (-.3, -.16), (0, -.09)], .08, TEAM, at=(x * .4, -.35, .98))
m.ball('nest', (0, -.78, .93), (.1, .06, .06), '#ff7d6b', seg=6, rings=3)
for i, (a, h) in enumerate(((-35, .5), (0, .7), (62, .75), (118, .8), (178, .65), (216, .5))):
    a = math.radians(a); p = Vector((2.12 * cos(a), 2.12 * sin(a), .3)); o = Vector((cos(a), sin(a), 0)) * .15
    m.tube([p, p + o + Vector((0, 0, h * .75)), p + o + Vector((0, 0, h))], [.2, .17, .23], CORAL if i % 2 else SAND, 'bed', seg=6)
m.box('bed', (0, -2.2, .2), (1.2, .75, .3), SAND, taper=.85, rot=rx(8))
SHAPE = {'manta': [(0, .36), (-.14, .2), (-.62, .16), (-.34, -.08), (-.1, -.2), (0, -.6), (.1, -.2), (.34, -.08), (.62, .16), (.14, .2)],
         'puffer': [(.44 * cos(2 * pi * i / 14) * (1.25 if i % 2 else .85), .40 * sin(2 * pi * i / 14) * (1.25 if i % 2 else .85)) for i in range(14)],
         'lantern': [(.42, 0), (.34, .28), (0, .42), (-.34, .28), (-.42, 0), (-.3, -.06), (-.32, -.5), (-.14, -.1), (0, -.6), (.14, -.1), (.32, -.5), (.3, -.06)]}
for k, (c, r, f, what) in B.items():
    c = Vector(c); f = Vector((f[0], f[1], .3)); top = c - Vector((0, 0, r * .8)); mid = MID[k]; w = r * .26
    path = [f, f.lerp(mid, .5) + (f - c) * Vector((1, 1, 0)).length * 0, mid, mid.lerp(top, .55), top]
    m.tube(path, [w * 1.35, w * .95, w * .8, w * .75, w], STALK, [k + '1', k + '2'] if k != 'e' else k + '1', seg=8, color2=TEAL)
    m.ball(k + '1', mid, (w * 1.25, w * 1.25, w * .7), CORAL, seg=8, rings=4)
    m.lathe(k + '3', c - Vector((0, 0, r * 1.12)), [(w * .9, 0), (r * .62, r * .22), (r * .93, r * .62)], CORAL, seg=10)      # cup
    m.frill(k + '3', c - Vector((0, 0, r * .52)), r * .84, r * 1.38, 6, TEAM, dz=-r * .22, a0=(30 if k in 'ad' else 0), thick=.09, wide=1.0)
    m.ball(k + '3', c, r, AQUA, seg=12, rings=8, color2=PALE, shade=.05)
    look = Vector((-c.x * .10, -.75, .72)); s = -1 if c.x > 0 else 1
    m.patch(k + '3', c, r * 1.035, look, [(x * 1.2, z * 1.2) for x, z in SHAPE[what]], DARK, turn=14 * s)
    for x in (-.13, .13): m.patch(k + '3', c, r * 1.06, look, [(x + .065 * cos(a * pi / 3), .13 + .065 * sin(a * pi / 3)) for a in range(6)], '#ffe9a8', turn=14 * s, glow=2)
    m.patch(k + '3', c, r * 1.03, (-.95, -.35, .75), [(.24, .02), (.1, .2), (-.12, .16), (-.2, 0), (-.1, -.12), (.12, -.12)], '#ffffff', glow=1.5)
m.ball('free', (0, -.25, 1.0), .42, PALE, seg=10, rings=6, shade=.1); m.patch('free', (0, -.25, 1.0), .44, (0, -.75, .72), SHAPE['manta'], DARK)
m.bone('lamp', (.05, 1.55, 6.3), (.05, 1.55, 6.5), 'a3')

ORD = 'edcba'
def idle(t, busy=0.0):
    p = {'bed': size(1 + .01 * wave(t)), 'nest': size(1 + .03 * wave(t, .25))}
    for i, k in enumerate(ORD):
        q = i * .21; g = 1 + busy
        p[k + '1'] = ry(2.2 * wave(t, q)) * rx(1.8 * wave(t, q + .25)); p[k + '2'] = ry(3.5 * wave(t, q - .12)) * rx(2.5 * wave(t, q + .13))
        s = .03 * g * wave(t, q, 1 + (busy > 0)); p[k + '3'] = ry(-3 * wave(t, q - .1)) * size(1 + s, None, 1 - s * .8)
    return p
def work(t):
    p = idle(t, 1.8); u = t
    p['nest'] = size(1 + .09 * bump(t, .0, .12, .3) - .05 * bump(t, .75, .9, 1), None, 1 + .12 * bump(t, .0, .12, .3))
    p['free'] = move(.35 * wave(u), -.2 * u, 4.6 * u ** 1.4) * rz(40 * wave(u)) * size(max(ramp(u, .0, .22) * (1 - ramp(u, .92, 1)), .002))
    return p
def build(t):
    p = idle(0); g = lambda a, b: ramp(t, a, b)
    p['bed'] = p['bed'] * size(lerp(.1, 1, g(0, .3)), None, lerp(.05, 1, g(.02, .32))); p['nest'] = p['nest'] * size(max(g(.22, .45), .002))
    for i, k in enumerate(ORD):
        a = .2 + .09 * i; u = g(a, a + .3); v = g(a + .2, a + .42); s = -1 if B[k][0][0] > .5 else 1; pop = 1 + .12 * bump(t, a + .3, a + .4, a + .44)
        p[k + '1'] = p[k + '1'] * size(max(u, .002)) ; p[k + '2'] = p[k + '2'] * ry(45 * s * (1 - u)); p[k + '3'] = p[k + '3'] * size(max(lerp(.12, 1, v) * pop, .002)) * ry(30 * s * (1 - v))
    return p
def death(t):
    p = idle(0); g = lambda a, b: ramp(t, a, b)
    for i, k in enumerate('bdace'):
        a = .04 + .1 * i; c = B[k][0]; s = 1 if c[0] >= 0 else -1; d = g(a + .12, a + .55) ** 1.3
        burst = lerp(1, 1.3, g(a, a + .07)) * (1 - g(a + .07, a + .13)) ; flat = max(burst, .0)
        p[k + '3'] = size(max(flat, .72), None, max(flat, .10)); f = (12, 0) if k == 'a' else (0, s)
        p[k + '1'] = ry(58 * f[1] * d * (.75 if k in 'bc' else 1)) * rx(-(52 if k == 'a' else 0) * d); p[k + '2'] = ry(38 * f[1] * d) * rx(-60 * d * (k == 'a'))
        p[k + '1'] = p[k + '1'] * size(lerp(1, .62 if k in 'abc' else .8, d))
    p['nest'] = size(lerp(1, .8, g(.4, .9)), None, lerp(1, .35, g(.4, .9))); p['bed'] = size(1, None, lerp(1, .7, g(.5, 1)))
    return p
for n, s, fn in (('idle', 4.0, idle), ('work', 2.6, work), ('build', 3.0, build), ('death', 1.5, death)): m.clip(n, s, lambda t, fn=fn: {b: v for b, v in fn(t).items() if b != 'e2'})
m.done()
