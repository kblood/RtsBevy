"""Moon Altar: a stone crescent over a tide pool, a pearl moon hangs in it and shows its phases."""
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

STONE, STONE2, PEARL, WATER = '#e4cfa6', '#b99c86', '#d3efe6', '#2fc4bd'
m = Lean('moonaltar', 'Moon Altar', height=6.2, side='brine', about='Stone ring with a hanging pearl moon. Upgrades; calls the tide early.')
C = Vector((0, 1.05, 3.45)); R = 2.2; LEAN = rx(9).q       # middle and radius of the crescent, it leans back a little
def ring(deg, r=R):      # 0 is the foot, +-180 the top
    a = math.radians(deg); return C + LEAN @ Vector((r * sin(a), 0, -r * cos(a)))
m.bone('root', (0, 0, 0), (0, 0, .3))
m.bone('dais', (0, 0, 0), (0, 0, .4), 'root')
m.bone('water', (0, -.55, .4), (0, -.55, .6), 'dais')
for s, k in (('_l', 1), ('_r', -1)):
    m.bone('horn' + s, ring(0) - Vector((0, 0, .6)), ring(75 * k), 'root'); m.bone('tip' + s, ring(75 * k), ring(150 * k), 'horn' + s)
m.bone('pearl', C, C + Vector((0, 0, .9)), 'root')
m.bone('shade', C, C + Vector((0, 0, .5)), 'pearl')
m.bones_lr('strand', ring(148), C, 'tip')
m.bone('drops', (0, -.55, .5), (0, -.55, 1), 'root', hidden=True)
ST = [(-42, 1.15, .36), (-8, 1.5, .40), (188, 1.35, .40), (222, 1.0, .36)]
def spot(a, r=2.2): return Vector((r * cos(math.radians(a)), -.35 + r * sin(math.radians(a)) * .95, .18))
for i, (a, h, w) in enumerate(ST): m.bone(f's{i}', spot(a), spot(a) + Vector((0, 0, h)), 'root')
m.bone('exit', (0, -3.1, 0), (0, -3.5, 0), 'root')
m.bone('lamp', C + Vector((0, -1.2, 0)), C + Vector((0, -1.2, .3)), 'pearl')

# ---- dais and pool
m.bands('dais', [(2.62, 0), (2.55, .2), (2.2, .24), (2.12, .44), (1.85, .5)], [VIOLET, '#7f5fa6', '#5b3a86', '#8f72b8'], seg=20, f=lambda a, i: (1 + .02 * sin(7 * a), 1))
m.disc('dais', (0, 0, .49), 1.9, '#8f72b8', seg=20, shade=0)      # darker than the sand and the crescent on it
def off(n, dy=-.55):
    for v in m.v[n:]: v.y += dy
n = len(m.v); m.bands('dais', [(1.62, .48), (1.56, .72), (1.25, .72), (1.2, .5)], [TEAL, TEAM, TEAL], seg=18); off(n)
n = len(m.v); m.bands('water', [(1.28, .60), (.95, .605), (.84, .61), (.5, .61), (.4, .61), (.01, .61)], ['#1f9e9a', None, WATER, None, '#7fe9dc'], seg=14, shade=0); off(n)
n = len(m.v); m.bands('water', [(.95, .605), (.84, .61)], [SPOT], seg=14, glow=2.5); m.bands('water', [(.5, .61), (.40, .61)], [SPOT], seg=14, glow=2.5); off(n)
m.box('dais', (0, -2.4, .13), (1.3, .5, .26), STONE, taper=.9)
# ---- crescent
for s, k in (('_l', 1), ('_r', -1)):
    for b, A, rr in (('horn', [0, 19, 38, 57, 75], [.62, .60, .565, .515, .46]), ('tip', [75, 92, 109, 126, 142, 156], [.46, .405, .345, .28, .20, .07])):      # two pieces: they break here
        m.tube([ring(a * k) for a in A], [(r * .8, r) for r in rr], STONE, b + s, seg=8, up=(0, 1, 0), color2='#fff0cc')
    for a, r in ((31, .60), (69, .50), (116, .345)):      # wrapped with cloth of kelp
        m.tube([ring((a - 6) * k), ring((a + 6) * k)], [(r * .92, r * 1.12)] * 2, TEAM, ('horn' if a < 80 else 'tip') + s, seg=8, up=(0, 1, 0))
    for a, r in ((50, .54), (94, .40)):      # signs of light
        m.ball(('horn' if a < 80 else 'tip') + s, ring(a * k) + LEAN @ Vector((0, -r * .78, 0)), (.13, .08, .13), SPOT, glow=3, seg=7, rings=4)
    m.tube([ring(150 * k), C + Vector((.62 * k, 0, .62))], [.055, .055], TEAL, 'strand' + s, seg=5)
m.box('dais', (0, 1.12, .75), (1.9, 1.15, .75), STONE2, taper=.7, bevel=.2)
for x, y, h, r, c in ((1.0, 1.75, .9, .24, CORAL), (1.4, 1.5, .55, .2, VIOLET), (-1.05, 1.7, .65, .22, CORAL), (-1.4, 1.35, .9, .2, CORAL)):
    m.tube([(x, y, .4), (x * 1.06, y + .05, .4 + h * .7), (x * 1.04, y + .05, .4 + h)], [r, r * .8, r * 1.1], c, 'dais', seg=6)
for a, r in ((20, 2.3), (160, 2.32), (-68, 2.32), (250, 2.32)):      # sea stars and anemones on the steps
    p = Vector((r * cos(math.radians(a)), r * sin(math.radians(a)), .24)); star = [(p + Vector(((.30 if i % 2 == 0 else .13) * cos(pi * i / 5 + a), (.30 if i % 2 == 0 else .13) * sin(pi * i / 5 + a), .04))) for i in range(10)]
    m.raw([p + Vector((0, 0, .13))] + star, [[0, 1 + i, 1 + (i + 1) % 10] for i in range(10)], 'dais', CORAL, shade=0)
for x, k in ((2.28, 1), (-2.28, -1)):
    for i in range(5):
        a = 2 * pi * i / 5; q = Vector((x, .45, .25)); o = Vector((cos(a), sin(a), 0)); m.tube([q + o * .08, q + o * .2 + Vector((0, 0, .35)), q + o * .32 + Vector((0, 0, .55))], [.10, .09, .07], CORAL, 'dais', seg=5, color2='#ffc2b0')
# ---- the moon
m.ball('pearl', C, .86, PEARL, glow=1.3, seg=12, rings=8)
for x, z, r in ((-.3, .28, .2), (.26, .42, .13), (.12, -.2, .24), (-.42, -.22, .12)): m.patch('pearl', C, .885, (x, -.8, z), [(r * cos(a * pi / 4), r * sin(a * pi / 4)) for a in range(8)], '#7fb4c8')
V, F = [], []      # a half shell of violet goes round it: the phases
for i in range(7):
    for j in range(7):
        a, b = pi * j / 6, pi * i / 6; V.append(C + Vector((cos(a) * sin(b), sin(a) * sin(b), -cos(b))) * 1.0)
F = [[i * 7 + j, i * 7 + j + 1, i * 7 + j + 8, i * 7 + j + 7] for i in range(6) for j in range(6)]
m.raw(V, F, 'shade', VIOLET); m.raw([C + (v - C) * .97 for v in V], [f[::-1] for f in F], 'shade', '#2b1b50')
# ---- standing stones
for i, (a, h, w) in enumerate(ST):
    p = spot(a); o = Vector((-cos(math.radians(a)), -sin(math.radians(a)), 0)) * .16
    m.tube([p, p + Vector((0, 0, h * .6)), p + o * .6 + Vector((0, 0, h)), p + o + Vector((0, 0, h * 1.12))], [w, w * .92, w * .72, w * .35], STONE2, f's{i}', seg=6, color2=STONE)
    m.ball(f's{i}', p + Vector((o.x * .4, -w * .85, h * .62)), (.12, .08, .16), SPOT, glow=3, seg=6, rings=4)
for i in range(6):
    a = 2 * pi * i / 6; m.ball('drops', (1.0 * cos(a), -.55 + 1.0 * sin(a), .9 + .25 * (i % 2)), (.15, .15, .22), '#9ffcf2', glow=1.5, seg=6, rings=4)

SH = 58      # the shell stands to one side: a waxing moon
def idle(t):
    y = .07 * wave(t); p = {'pearl': move(0, 0, y), 'shade': rz(SH + 24 * wave(t)), 'water': move(0, 0, .03 * wave(t, .5)) * size(1, 1, 1), 'tip_l': ry(-.8 * wave(t)), 'tip_r': ry(.8 * wave(t))}
    p['strand_l'] = ry(1.5 * wave(t)); p['strand_r'] = ry(-1.5 * wave(t))
    return p
def work(t):
    p = idle(t); p['shade'] = rz(SH + 360 * t); p['pearl'] = move(0, 0, .12 * wave(t, 0, 1)) * size(1 + .05 * wave(t, 0, 2))
    p['water'] = move(0, 0, .06 + .06 * wave(t, .5, 1)); p['drops'] = rz(120 * t) * move(0, 0, .35 + .3 * wave(t, -.25)) * size(1)
    for i in range(4): p[f's{i}'] = move(0, 0, .16 * (.5 - .5 * cos(2 * pi * (t + i / 4))))
    return p
def work0(t):      # the drops are a ring of six, so a sixth of a turn (times two) closes the loop
    return work(t)
def build(t):
    p = idle(0); g = lambda a, b: ramp(t, a, b)
    p['dais'] = size(lerp(.1, 1, g(0, .28)), None, lerp(.05, 1, g(.02, .3))); p['water'] = p['water'] * size(max(g(.22, .4), .002), None, 1)
    for i in range(4): a = .2 + .07 * i; p[f's{i}'] = size(max(g(a, a + .16), .002), None, max(g(a, a + .24), .002))
    for s, k in (('_l', 1), ('_r', -1)):
        p['horn' + s] = size(max(g(.28, .62), .002)) * ry(28 * k * (1 - g(.4, .72))); p['tip' + s] = p['tip' + s] * ry(-65 * k * (1 - g(.45, .78)))
        p['strand' + s] = p['strand' + s] * size(max(g(.88, .98), .002))
    u = g(.6, .92); p['pearl'] = Pose(loc=Vector((0, -1.6, -2.75)).lerp(Vector((0, 0, 0)), u) + Vector((0, -.5 * sin(pi * u), 0))) * size(max(g(.55, .72), .002)); p['shade'] = p['shade'] * rz(-200 * (1 - g(.68, 1)))
    if .5 < t < .8: p['drops'] = move(0, 0, 1.2 * g(.55, .8)) * size(max(bump(t, .5, .65, .8), .002))
    return p
def death(t):
    p = idle(0); g = lambda a, b: ramp(t, a, b); sh = wave(t, 0, 6) * (1 - g(.2, .4)); f = clamp((t - .18) / .3); d = f * f
    hop = .35 * bump(t, .48, .58, .7)
    p['pearl'] = move(-.4 * g(.5, 1), -1.5 * f - .35 * g(.5, .9), -2.45 * d + hop) * rx(-70 * g(.5, .9)) * size(1); p['shade'] = rz(SH * (1 - g(.45, .8))) * rx(-58 * g(.45, .8)) * size(1 + .02 * f)      # the moon goes dark
    p['water'] = size(max(1 - g(.55, .85), .002), None, 1)      # runs out, bare stone is left
    p['drops'] = move(0, 0, 1.6 * bump(t, .45, .65, .9)) * size(max(1.5 * bump(t, .45, .6, .9), .002))
    for s, k in (('_l', 1), ('_r', -1)):
        a, b = (.28, .85) if k > 0 else (.36, .95); q = g(a, b) ** 1.6
        z = g(a - .06, a + .34) ** 1.8; p['horn' + s] = ry(1.5 * sh) * ry(9 * k * q) * rx((14 if k > 0 else -10) * q) * move(0, 0, -.25 * q); p['tip' + s] = move((.35 if k > 0 else .1) * k * z, (-1.75 if k > 0 else .75) * z, (-2.25 if k > 0 else -2.35) * z) * ry(-86 * k * z) * rx(12 * z); p['strand' + s] = size(max(1 - g(.12, .2), .002))
    for i, s in enumerate((1, 1, -1, -1)): p[f's{i}'] = ry(s * 62 * g(.3 + .08 * i, .7 + .08 * i) ** 1.6 * (1 if i % 2 else .8)) * move(0, 0, .12 * g(.4, .9))
    p['dais'] = size(1, None, lerp(1, .75, g(.5, 1)))
    return p
m.clip('idle', 4.0, idle); m.clip('work', 3.0, work); m.clip('build', 3.0, build); m.clip('death', 1.5, death)
m.done()
