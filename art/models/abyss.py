"""Abyss: a sea chasm with a raised lip. Lights go down in rings into the dark, something with a big eye lives at the bottom and hangs its arms out."""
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

DEEP, DEEPER, BLACK, PINK = '#33206a', '#1c1145', '#0a0620', '#ffb09c'
m = Lean('abyss', 'Abyss', height=4.6, side='brine', about='A dark hole with lights deep down. Inkweavers, Nautili and the Leviathan climb out of it.')

m.bone('root', (0, 0, 0), (0, 0, .3))
m.bone('rim', (0, 0, 0), (0, 0, 1), 'root')
m.bone('lights1', (0, 0, .5), (0, 0, .8), 'rim')
m.bone('lights2', (0, 0, .2), (0, 0, .5), 'rim')
m.bone('eye', (0, .12, .10), (0, .12, .5), 'root')
m.bone('lid', (0, .12, .12), (0, .12, .5), 'eye', hidden=True)
ARMS = {'a': [(.55, .85, .15), (1.0, 1.15, 1.3), (1.0, 1.35, 2.5), (.55, 1.45, 3.35), (-.15, 1.4, 3.75), (-.75, 1.25, 3.5), (-.85, 1.1, 2.95), (-.5, 1.0, 2.8)],
        'b': [(.98, -.02, .15), (1.32, -.05, 1.15), (1.7, -.15, 1.95), (2.2, -.35, 1.75), (2.4, -.6, 1.05), (2.35, -.95, .6), (2.0, -1.35, .75), (1.95, -1.4, 1.15)],
        'c': [(-.96, .2, .15), (-1.25, .28, 1.35), (-1.6, .35, 2.2), (-2.2, .25, 2.1), (-2.45, .0, 1.4), (-2.3, -.4, .95), (-2.0, -.6, 1.2), (-2.05, -.35, 1.5)]}
for k, p in ARMS.items():
    m.bone(k + '1', p[0], p[2], 'root'); m.bone(k + '2', p[2], p[4], k + '1'); m.bone(k + '3', p[4], p[6], k + '2')
m.bone('bub1', (.5, -.5, .3), (.5, -.5, .6), 'root', hidden=True)
m.bone('bub2', (-.45, -.2, .3), (-.45, -.2, .6), 'root', hidden=True)
m.bone('rubble', (0, 0, .1), (0, 0, .5), 'root', hidden=True)
m.bone('exit', (0, -3.1, 0), (0, -3.5, 0), 'root')
m.bone('lamp', (-.5, 1.0, 2.8), (-.5, 1.0, 3.1), 'a3')

# ---- the crater: low in front, high behind, so that one looks in
def lip(a, i):
    back = (sin(a) + 1) / 2; k = lerp(.42, 1.55, smooth(back)); n = 1 + .035 * sin(5 * a + 1) + .03 * cos(3 * a)
    return (min(n, 1.04) if i < 6 else 1, 1 + (k - 1) * (1 if i < 6 else [.75, .5, .25, 0, 0][i - 6]))
m.bands('rim', [(2.55, 0), (2.5, .42), (2.32, .8), (2.12, 1.12), (1.9, 1.26), (1.66, 1.16), (1.5, .86), (1.4, .8), (1.16, .5), (1.04, .46), (.8, .08)],
        [VIOLET, '#7a3f86', CORAL, SAND, SAND, TEAL, '#176a78', DEEP, '#2a1a5a', DEEPER], seg=20, f=lip, shade=.1)
m.disc('rim', (0, 0, .085), .84, BLACK, shade=0)
def on_lip(a, r=2.0): return Vector((r * cos(a), r * sin(a), 1.2 * lip(a, 4)[1]))
for i in range(9):      # shell plates in the player's colour lie over the lip like tiles
    a = math.radians(-90 + 32 + (360 - 64) * i / 8); p = on_lip(a, 2.02); k = 1.0 if i % 2 else 1.25
    m.lathe('rim', p + Vector((0, 0, -.06)), [(.44 * k, 0), (.38 * k, .15), (.14 * k, .27)], TEAM, seg=7, rot=rz(math.degrees(a)) * Pose(Quaternion((0, 1, 0), .35)), squash=.95)
for i, (a, h, r) in enumerate(((-28, .9, .2), (12, .8, .22), (52, 1.1, .24), (128, 1.2, .25), (170, .75, .22), (208, .95, .2))):   # corals outside
    a = math.radians(a); p = Vector((2.38 * cos(a), 2.38 * sin(a), .25)); o = Vector((cos(a), sin(a), 0)) * .12
    m.tube([p, p + o + Vector((0, 0, h * .7)), p + o * .6 + Vector((0, 0, h))], [r, r * .8, r * .95], CORAL if i % 2 else SAND, 'rim', seg=6)
m.box('rim', (0, -2.35, .14), (1.5, .7, .28), SAND, taper=.85, rot=rx(6)); m.box('rim', (0, -2.0, .32), (1.25, .5, .3), '#d9bf95', taper=.85)
# ---- lights going down
for i in range(10):
    a = 2 * pi * (i + .5) / 10; k = lip(a, 7)[1]; m.ball('lights1', (1.4 * cos(a), 1.4 * sin(a), .84 * k), .10, SPOT, glow=3, seg=5, rings=3)
for i in range(9):
    a = 2 * pi * i / 9; k = lip(a, 9)[1]; m.ball('lights2', (1.05 * cos(a), 1.05 * sin(a), .49 * k), .065, '#4fd0ff', glow=2.5, seg=5, rings=3)
# ---- the one below
m.ball('eye', (0, .02, .10), (.66, .62, .34), '#d8f0e4', seg=12, rings=6, shade=0)
m.disc('eye', (0, -.04, .446), .56, '#176a78', seg=12, shade=0); m.disc('eye', (0, -.04, .456), .47, SPOT, seg=12, glow=2.5)
m.disc('eye', (0, -.05, .468), .27, BLACK, seg=10, shade=0); m.disc('eye', (-.13, .09, .48), .10, '#ffffff', seg=6, glow=2)
m.ball('lid', (0, .02, .14), (.77, .73, .46), VIOLET, seg=10, rings=6)
for k, p in ARMS.items():
    r = [.36, .33, .29, .25, .21, .17, .13, .10] if k == 'a' else [.32, .30, .27, .24, .20, .16, .12, .08]
    m.tube(p, r, '#6a3fa0', [k + '1', k + '2', k + '3'], seg=7, color2='#8a55c0')
    P = [Vector(x) for x in p]
    for i in range(1, 7):      # suckers on the inside of the bend
        d = (P[i + 1] - P[i - 1]).normalized(); c = P[i - 1] + P[i + 1] - 2 * P[i]; c = c - d * c.dot(d)
        c = c.normalized() if c.length > .01 else Vector((0, -1, 0)); b = k + ('1' if i < 3 else '2' if i < 5 else '3')
        m.ball(b, P[i] + c * r[i] * .85, r[i] * .55, PINK, seg=6, rings=3)
m.ball('a3', (-.5, 1.0, 2.8), .27, SPOT, glow=3.5)
for b, x in (('bub1', .5), ('bub2', -.45)):
    y = -.5 if x > 0 else -.2
    for d in ((0, 0, 0, .16), (.2, .12, .22, .10), (-.12, .1, .36, .08)): m.ball(b, (x + d[0], y + d[1], .3 + d[2]), d[3] * 1.2, '#bff8ff', glow=1.2, seg=6, rings=4)

# ---- what fills the hole when it falls in: seen only in `death`
for x, y, z, r, c in ((0, .1, .10, 1.25, '#5a4a78'), (-.75, .55, .42, .62, SAND), (.62, .72, .45, .66, '#7a3f86'), (.75, -.45, .30, .55, SAND), (-.62, -.55, .30, .56, VIOLET), (.05, .15, .62, .50, '#d9bf95')): m.ball('rubble', (x, y, z), (r, r * .92, r * .62), c, seg=7, rings=4, rot=rz(40 * x) * ry(18 * y), shade=.2)
for x, y, z, a, k in ((-.15, -.75, .62, 30, -28), (.95, .25, .78, -20, 34), (-1.0, .05, .72, 75, -38)): m.lathe('rubble', (x, y, z), [(.46, 0), (.38, .14), (.14, .24)], TEAM, seg=7, rot=rz(a) * ry(k))

def base(t, busy=0.0):
    p = {'rim': size(1 + .012 * wave(t), None, 1 + .03 * wave(t)), 'lights1': size(1, 1, 1), 'eye': move(.13 * wave(t, .1), .08 * wave(t, .3, 1), 0)}
    for i, k in enumerate('abc'):
        q = i / 3; g = 1 + busy
        p[k + '1'] = ry(4 * g * wave(t, q)) * rx(3 * g * wave(t, q + .2)); p[k + '2'] = ry(7 * g * wave(t, q - .15)) * rx(4 * g * wave(t, q)); p[k + '3'] = ry(10 * g * wave(t, q - .3)) * rz(9 * g * wave(t, q - .2))
    return p
def idle(t):
    p = base(t); b = bump(t, .62, .68, .75)
    if b > .02: p['lid'] = size(1, b, 1)
    return p
def work(t):
    p = base(t, .9)
    for b, q in (('bub1', 0), ('bub2', .5)):
        u = (t + q) % 1; p[b] = move(.25 * sin(6 * pi * u) * u, 0, 3.1 * u) * size(ramp(u, .02, .25) * (1 - ramp(u, .9, 1)) + .002)
    p['eye'] = p['eye'] * size(1 + .1 * wave(t, 0, 2)); p['rim'] = size(1 + .02 * wave(t, 0, 2), None, 1 + .06 * wave(t, 0, 2))
    return p
def grown(t, end):
    p = dict(end); g = lambda a, b: ramp(t, a, b)
    p['rim'] = p['rim'] * size(lerp(.12, 1, g(0, .45)), None, lerp(.05, 1, g(.08, .55)))
    p['eye'] = p['eye'] * size(g(.55, .72)); p['lid'] = size(1, 1 - g(.76, .88), 1) if .5 < t < .88 else Pose(s=(.001,) * 3)
    for i, k in enumerate('bca'):
        a = .5 + .1 * i; u = g(a, a + .3); p[k + '1'] = p[k + '1'] * size(max(u, .002)); p[k + '2'] = p[k + '2'] * ry((1 - u) * (50 if k == 'b' else -50)); p[k + '3'] = p[k + '3'] * ry((1 - u) * (70 if k == 'b' else -70))
    return p
def death(t):
    p = idle(0); g = lambda a, b: ramp(t, a, b)
    for i, k in enumerate('abc'):
        s = {'a': 0, 'b': 1, 'c': -1}[k]; w = bump(t, 0, .2, .45); d = g(.25 + .08 * i, .85 + .05 * i)
        p[k + '1'] = ry(-14 * s * w) * rx(18 * w * (k == 'a')) * move(-.2 * s * d, -.3 * d * (k == 'a'), -.1 * d) * (size(1, None, 1 - .82 * d) if k == 'b' else size(max(1 - d, .002)))      # one arm stays behind, limp; 
        if k != 'b': p[k + '2'] = ry(-60 * s * d + 30 * w); p[k + '3'] = ry(-80 * s * d)
    p['rim'] = size(1 + .03 * wave(t, 0, 5) * (1 - g(.3, .5)), None, 1) * size(lerp(1, .92, g(.4, 1)), None, lerp(1, .2, g(.35, .95)))
    u = g(.42, .8); p['rubble'] = size(max(lerp(.5, 1.05, u), .002), None, max(u, .002)) if u > 0 else Pose(s=(.001,) * 3)
    p['eye'] = p.get('eye', Pose()) * size(max(1 - g(.35, .55), .002)); p['lights1'] = size(max(1 - g(.3, .5), .002)); p['lights2'] = size(max(1 - g(.45, .65), .002))
    p['bub1'] = move(0, 0, 3 * g(.3, 1)) * size(max(1.8 * bump(t, .3, .6, 1), .002)); p['bub2'] = move(0, 0, 2.2 * g(.45, 1)) * size(max(2 * bump(t, .45, .7, 1), .002))
    return p
m.clip('idle', 4.0, idle); m.clip('work', 2.4, work); m.clip('build', 3.0, lambda t: grown(t, idle(0))); m.clip('death', 1.5, death)
m.done()
