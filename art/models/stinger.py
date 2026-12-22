"""Stinger: the Brine's tower. An anemone with a big eye, six arms and a glowing barb."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *


class Lean(Model):       # thrifty shapes: small things get few sides, spikes are plain cones
    def raw(self, verts, faces, weights, color, **kw):       # flat ends of tubes and lathes: one polygon and no middle point
        n = getattr(self, 'ends', 0); self.ends = 0
        if n:
            b = len(verts) - 1 - n; faces = [list(range(n, 0, -1))] + faces[n:-n] + [list(range(b, b + n))]
            faces = [[i - 1 for i in f] for f in faces]; verts = verts[1:-1]; weights = weights if isinstance(weights, str) else weights[1:-1]
        super().raw(verts, faces, weights, color, **kw)
    def lathe(self, bone, at, profile, color, seg=12, **kw):
        self.ends = seg; super().lathe(bone, at, profile, color, seg=seg, **kw)
    def tube(self, path, radii, color, bones, seg=8, **kw):
        self.ends = seg if kw.get('cap', True) else 0; super().tube(path, radii, color, bones, seg=seg, **kw)
    def spike(self, bone, base, tip, r, color, seg=5, **kw):
        a, b = Vector(base), Vector(tip); d = (b - a).normalized(); s = (Vector((1, 0, 0)) if abs(d.x) < .9 else Vector((0, 1, 0))); s = (s - d * s.dot(d)).normalized(); u = d.cross(s); n = seg
        self.raw([a + s * r * cos(2 * pi * i / n) + u * r * sin(2 * pi * i / n) for i in range(n)] + [b], [[i, (i + 1) % n, n] for i in range(n)], bone, color, **kw)
    def joint(self, name, at, parent=None, hidden=False):    # upright bone, so that a pose may squash it along the axes
        self.bone(name, at, (at[0], at[1], at[2] + .25), parent, hidden)
    def rows(self, rows, bone, color, closed=True, **kw):    # skin over rows of points; seen from outside the rows run counter-clockwise and upwards
        s = len(rows[0]); f = [[i * s + j, i * s + (j + 1) % s, (i + 1) * s + (j + 1) % s, (i + 1) * s + j] for i in range(len(rows) - 1) for j in range(s if closed else s - 1)]
        self.raw([p for r in rows for p in r], f, bone, color, **kw)
    def disc(self, bone, at, r, color, seg=12, squash=1.0, **kw):
        self.raw([at] + [(at[0] + r * cos(2 * pi * i / seg), at[1] + r * squash * sin(2 * pi * i / seg), at[2]) for i in range(seg)], [[0, i + 1, (i + 1) % seg + 1] for i in range(seg)], bone, color, **kw)
    def water(self, bone, at, bands, seg=14, sx=1.0, sy=1.0):    # flat rings one inside the other: (outer radius, colour, glow), from outside in
        p = lambda r, i: (at[0] + r * sx * cos(2 * pi * i / seg), at[1] + r * sy * sin(2 * pi * i / seg), at[2])
        for k, (r, col, gl) in enumerate(bands):
            r2 = bands[k + 1][0] if k + 1 < len(bands) else 0
            if r2: self.rows([[p(r, i) for i in range(seg)], [p(r2, i) for i in range(seg)]], bone, col, glow=gl, shade=0)
            else: self.disc(bone, at, r, col, seg=seg, squash=sy / sx, glow=gl, shade=0) if sx == 1 else self.raw([at] + [p(r, i) for i in range(seg)], [[0, i + 1, (i + 1) % seg + 1] for i in range(seg)], bone, col, glow=gl, shade=0)
    def eye(self, bone, at, r, look=(0, -1, .35), white='#fff6e0', pupil='#24123f', seg=10):
        d = Vector(look).normalized(); a = Vector(at); q = Vector((0, 0, 1)).rotation_difference(d); rot = Pose(q)
        self.ball(bone, at, r, white, seg=seg, rings=6)
        self.lathe(bone, a + d * r * .80, [(r * .64, 0), (r * .52, r * .20), (r * .2, r * .29)], pupil, seg=8, rot=rot, shade=0)
        up = (Vector((0, 0, 1)) - d * d.z).normalized(); side = up.cross(d)
        self.ball(bone, a + d * r * .98 + up * r * .28 - side * r * .2, r * .2, '#ffffff', seg=5, rings=3, glow=2)


SAND, SAND2, CORAL, CORAL2, TEAL, TEAL2, VIOLET, VIOLET2, SPOT, PEARL = '#e3bf88', '#fbeac6', '#e85a52', '#ff9a86', '#157a7c', '#2dc0b4', '#4b2f7a', '#7d55b5', '#7dfff0', '#ffe3dc'

m = Lean('stinger', 'Stinger', height=2.4, side='brine', about='Anemone with long arms. Flings glowing barbs at ground and air.')
m.joint('root', (0, 0, 0))
m.joint('base', (0, 0, 0), 'root')
m.joint('stem', (0, 0, .15), 'root')
m.joint('turret', (0, 0, .95), 'stem')
m.joint('head', (0, 0, .98), 'turret')
m.joint('frill', (0, 0, 1.05), 'head')
m.joint('barb', (0, -.50, 1.42), 'head')
ARMS = [('a_l', 52), ('b_l', 102), ('c_l', 154)]      # degrees from the front, left side; the right side mirrors
def spot(a, r, z): a = math.radians(a); return (r * sin(a), -r * cos(a), z)
for n, a in ARMS:
    for s, k in (('_l', 1), ('_r', -1)):
        b = n[0]; m.joint(b + '1' + s, spot(a * k, .34, 1.12), 'head'); m.joint(b + '2' + s, spot(a * k, .60, 1.75), b + '1' + s)
m.joint('lamp', (0, -.1, 1.9), 'root')
A = m.order[:]

N = 16
def ring(k, z, rib=0.0, dz=0.0, n=N): return [(k * (1 + rib * (i % 2)) * cos(2 * pi * i / n), k * (1 + rib * (i % 2)) * sin(2 * pi * i / n), z + dz * (i % 2)) for i in range(n)]
m.rows([ring(.82, 0, .04), ring(.78, .16, .05), ring(.48, .30, .02)], 'base', '#c98a6a', color2=SAND2, shade=.15)
m.disc('base', (0, 0, .27), .50, VIOLET, seg=12)
for a in (60, 180, 300): m.ball('base', spot(a, .66, .16), (.17, .17, .14), VIOLET2, seg=7, rings=4)
m.rows([ring(.50, .20, .10), ring(.40, .50, .10), ring(.36, .78, .10), ring(.46, .98, .08)], 'stem', VIOLET, color2=VIOLET2, shade=.18)
# head: a cup with one big eye in front and a glowing throat
m.rows([ring(.40, .90), ring(.60, 1.06), ring(.62, 1.20), ring(.50, 1.34), ring(.34, 1.26)], 'head', CORAL, color2=CORAL2, shade=.14)
m.disc('head', (0, 0, 1.27), .40, VIOLET, seg=12); m.disc('barb', (0, 0, 1.29), .34, '#7defe4', seg=10, glow=2)
def ruff(k, z, dz):     # hangs deep in front, so that the eye looks over it
    return [(p[0], p[1], p[2] - .20 * max(0, -p[1] / k) ** 4) for p in ring(k, z, .16, dz)]
m.rows([ruff(.54, 1.00, 0), ruff(.80, 1.02, .16), ruff(.78, 1.10, .16), ruff(.56, 1.16, 0)], 'frill', TEAM, shade=.08)
m.eye('head', (0, -.52, 1.30), .33, look=(0, -1, .75), seg=11)
m.lathe('head', (0, -.52, 1.30), [(.41, .02), (.36, .22), (.18, .385)], CORAL, seg=10, color2=CORAL2, rot=rx(84))
# the barb it throws
m.ball('barb', (0, 0, 1.46), .17, SPOT, seg=8, rings=5, glow=3); m.spike('barb', (0, 0, 1.50), (0, -.06, 1.92), .12, '#ffffff', glow=3)
# arms: fat, striped, bending outwards and then in, each with a glowing sting
for n, a in ARMS:
    b = n[0]; out, h, w = {'a': (.92, 1.95, 16), 'b': (.98, 2.20, 14), 'c': (.84, 2.45, 12)}[b]      # they wind upwards and curl over at the end
    pts = [spot(a, .36, 1.10), spot(a - w * .6, .62, 1.36), spot(a, .70, 1.68), spot(a + w, .70, lerp(1.68, h, .62)), spot(a + w * .8, .82, h), spot(a, out + .06, h + .07), spot(a - w * .5, out + .16, h - .10)]
    m.tube(pts, [.20, .195, .18, .16, .14, .115, .08], '#5b35a0', [b + '1_l', b + '1_l', b + '2_l', b + '2_l'], seg=7, color2='#a874ea', mirror=True)
    m.ball(b + '2_l', pts[-1], .16, CORAL2, seg=7, rings=5, mirror=True); d = (Vector(pts[-1]) - Vector(pts[-2])).normalized(); m.spike(b + '2_l', Vector(pts[-1]) + d * .06, Vector(pts[-1]) + d * .40, .13, SPOT, glow=3, mirror=True)
    for q, r, bb in ((pts[1], .215, '1_l'), (pts[2], .20, '2_l'), (pts[3], .18, '2_l')):
        i = pts.index(q); dd = Vector(pts[i + 1]) - Vector(pts[i - 1]); m.lathe(b + bb, q, [(r, -.05), (r * 1.06, 0), (r * .96, .05)], CORAL2, seg=7, rot=Pose(Vector((0, 0, 1)).rotation_difference(dd)), mirror=True)
for a in (77, 128, 172): p, q = spot(a, .52, 1.22), spot(a, .74, 1.62); m.spike('head', p, q, .11, CORAL, color2='#ffd0c2', mirror=True)


ALL = [(b, s, i) for i, b in enumerate('abc') for s in ('_l', '_r')]
def lean(b, s, k):       # an arm tips outwards (k > 0) by k degrees, away from the middle
    a = math.radians(dict(a=52, b=102, c=154)[b] * (1 if s == '_l' else -1)); return Pose(Quaternion((cos(a), sin(a), 0), math.radians(k)))
def sway(t, amp=1.0, n=1):
    p = {'stem': size(1 + .025 * wave(t, 0, n), None, 1 + .03 * wave(t, .5, n)), 'frill': size(1 + .05 * wave(t, .2, n), None, 1), 'barb': size(1 + .10 * wave(t, 0, 2 * n)), 'head': size(1 + .02 * wave(t, .1, n))}
    for b, s, i in ALL:
        f = i / 3 + (.5 if s == '_r' else 0); p[b + '1' + s] = lean(b, s, 8 * amp * wave(t, f, n)); p[b + '2' + s] = lean(b, s, 16 * amp * wave(t, f - .18, n)) * rz(8 * amp * wave(t, f, n))
    return p
def idle(t): return sway(t)
def work(t): return sway(t, 1.5, 2)
def attack(t):
    back = bump(t, 0, .26, .46); hit = bump(t, .30, .46, .95); out = track(t, (0, 1), (.28, 1.5), (.40, 1.5), (.46, 0), (.72, 0), (1, 1))
    p = {'head': rx(24 * back - 30 * hit) * move(0, .10 * back - .12 * hit, -.06 * back), 'stem': size(1 + .10 * back - .05 * hit, None, 1 - .12 * back + .08 * hit), 'barb': size(out) * move(0, .15 * back - .30 * hit, .10 * back), 'frill': size(1 - .15 * back + .22 * hit)}
    for b, s, i in ALL:
        k = dict(a=-1.0, b=.2, c=.7)[b]; p[b + '1' + s] = rx(26 * back - 40 * hit) * lean(b, s, -10 * back + 14 * hit); p[b + '2' + s] = rx(30 * back - 52 * hit) * lean(b, s, -12 * back)
    return merge(p, idle(0))
def build(t):
    e = lambda a, b: ramp(t, a, b) + .14 * sin(pi * clamp((t - a - (b - a) * .55) / (b - a)))
    g = {'base': size(e(0, .26), None, ramp(t, 0, .22)), 'stem': size(ramp(t, .08, .42), None, ramp(t, .08, .50)), 'head': size(e(.30, .62)), 'frill': size(ramp(t, .48, .74)), 'barb': size(ramp(t, .84, .98))}
    for b, s, i in ALL:
        a = .44 + .07 * i + (.03 if s == '_r' else 0); k = ramp(t, a, a + .34); g[b + '1' + s] = size(k) * lean(b, s, -34 * (1 - k)); g[b + '2' + s] = size(ramp(t, a + .08, a + .38)) * lean(b, s, -80 * (1 - k))
    return merge(g, idle(0))
def death(t):
    c, s = ramp(t, .10, .60), ramp(t, .45, 1); p = {'head': rx(-20 * c) * ry(14 * c) * size(1, None, 1 - .25 * s), 'stem': size(1 + .30 * s, None, 1 - .62 * c), 'barb': size(1 - ramp(t, 0, .3)), 'frill': size(1 + .1 * s, None, 1 - .3 * s), 'base': size(1, None, 1 - .3 * s)}
    for b, q, i in ALL: k = ramp(t, .06 + .08 * i, .62 + .08 * i); p[b + '1' + q] = lean(b, q, 78 * k - 22 * bump(t, 0, .10, .3)); p[b + '2' + q] = lean(b, q, 42 * k - 30 * bump(t, 0, .12, .35)) * size(1 - .2 * s)
    return p

m.clip('idle', 3.0, idle); m.clip('work', 2.4, work); m.clip('attack_a', 1.0, attack); m.clip('build', 3.0, build); m.clip('death', 1.5, death)
m.attack('attack_a', 'Barb', 'projectile', .44, 14, SPOT, bone='barb', at=(0, -.05, 1.55), about='Flings a glowing barb at ground or air.')
m.done()
