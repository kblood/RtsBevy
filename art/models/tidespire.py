"""Tidespire: twisted coral with three basins, water falling from one to the next into the pool at its foot."""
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

m = Lean('tidespire', 'Tidespire', height=4.3, side='brine', about='Tall coral with a waterfall. Spreads wet ground.')
m.joint('root', (0, 0, 0))
m.joint('pool', (0, 0, 0), 'root')
m.joint('trunk', (0, .16, .15), 'root')
m.joint('mid', (.02, .16, 1.55), 'trunk')
m.joint('high', (0, .16, 2.85), 'mid')
D = Vector((-.42, -.91, 0)).normalized()       # the tip curls over this way, like a wave that breaks
def horn(k):
    if k < .66: q = k / .66; return Vector((.09 * sin(5 * q), .24 + .06 * sin(pi * q), .10 + 3.12 * q))
    q = (k - .66) / .34; a = math.radians(180 - 285 * q); r = lerp(.42, .15, q); return Vector((.09 * sin(5), .24, 3.22)) + D * (.42 + r * cos(a)) + Vector((0, 0, r * 1.05 * sin(a)))
B = (('low', (-.34, -.34, .92), .42, 'trunk'), ('middle', (.42, -.20, 1.80), .36, 'mid'), ('crown', (-.17, -.24, 2.62), .33, 'high'))
for n, at, r, par in B: m.joint(n, at, par)
m.joint('fall1', (-.16, -.05, 3.30), 'root'); m.joint('fall2', (.16, -.36, 2.0), 'root'); m.joint('fall3', (-.34, -.60, 1.14), 'root')
for n in ('drop1', 'drop2', 'drop3'): m.joint(n, (0, 0, 0), 'root', hidden=True)
m.joint('fingers', horn(.72), 'high')
m.bones_lr('coral', (.50, .48, 0), (.50, .48, .25), 'root')
m.joint('ripple', (0, -.1, .30), 'root', hidden=True)
m.joint('exit', (0, -1.05, 0), 'root'); m.joint('lamp', (0, -.1, 3.7), 'root')

# pool at the foot: a scalloped shell full of light
N = 18
def ring(at, k, z, rib=.0, dz=0.0, n=N, sq=1.0): return [(at[0] + k * (1 + rib * (i % 2)) * cos(2 * pi * i / n), at[1] + k * sq * (1 + rib * (i % 2)) * sin(2 * pi * i / n), at[2] + z + dz * (i % 2)) for i in range(n)]
O = (0, 0, 0)
m.rows([ring(O, .66, 0), ring(O, .80, .20, .05), ring(O, .79, .32, .06, .09), ring(O, .68, .31, .04, .08), ring(O, .62, .18)], 'pool', '#c98a6a', color2=SAND2, shade=.14)
m.water('pool', (0, 0, .24), [(.70, '#0f6a75', 0), (.60, '#1aa3a6', 0), (.44, '#38cfca', 0)], seg=14)
# trunk: one tall horn wound like a sea-unicorn's, coral ridges with violet grooves
K = 15; C = [horn(i / (K - 1)) for i in range(K)]; side = Vector((1, 0, 0)); FR = []
for i in range(K):
    d = (C[min(i + 1, K - 1)] - C[max(i - 1, 0)]).normalized(); side = (side - d * side.dot(d)).normalized(); FR.append((side, d.cross(side)))
for j in range(4):
    pts, rad = [], []
    for i in range(K):
        k = i / (K - 1); a = 2 * pi * (j / 4 + 1.3 * k); w = .23 * (1 - k) ** .7 + .05; pts.append(C[i] + FR[i][0] * w * cos(a) + FR[i][1] * w * sin(a)); rad.append(.235 * (1 - k) ** .7 + .07)
    m.tube(pts, rad, '#f58a78' if j % 2 == 0 else '#d9604f', ['trunk', 'mid', 'high', 'fingers'], seg=5, color2='#ffd8c8' if j % 2 == 0 else '#ffae9c', shade=.16)
m.ball('fingers', C[-1], .13, SPOT, seg=8, rings=5, glow=2)
for i in (6, 8, 10):     # lights along the back of the curl
    o = (C[i] - Vector((C[7].x, C[7].y, 0)) - D * .42 - Vector((0, 0, 3.16))); o = -D if i < 8 else o.normalized(); m.ball('fingers' if i > 8 else 'high', C[i] + o * (.30 - .012 * i), .085, SPOT, seg=6, rings=4, glow=3)
# basins that hang on it, each with a frill in the player's colour
for n, at, r, par in B:
    at = Vector(at); m.rows([ring(at, r * .30, -.26, n=14), ring(at, r * .86, -.08, .06, n=14), ring(at, r, .06, .10, .05, n=14)], n, '#c98a6a', color2=SAND2, shade=.15)
    m.rows([ring(at, r, .06, .10, .05, n=14), ring(at, r * 1.16, .11, .10, .07, n=14), ring(at, r * .98, .16, .08, .06, n=14), ring(at, r * .80, .03, .06, n=14)], n, TEAM, shade=.08)
    m.water(n, at + Vector((0, 0, .06)), [(r * .92, '#1aa3a6', 0), (r * .55, '#4fe0d8', 2)], seg=10)
# falling water: flat ribbons from basin to basin
def ribbon(bone, a, b, w0, w1, out):
    a, b = Vector(a), Vector(b); d = Vector((b.x - a.x, b.y - a.y, 0)); d = d.normalized() if d.length > .01 else Vector((0, -1, 0)); s = Vector((-d.y, d.x, 0)); rows = []
    for i in range(6):
        k = i / 5; q = Vector((lerp(a.x, b.x, 1 - (1 - k) ** 2), lerp(a.y, b.y, 1 - (1 - k) ** 2), lerp(a.z, b.z, k ** 1.7))); w = lerp(w0, w1, k)
        rows.append([q - s * w - d * .015, q - s * w * .5 + d * .05, q + s * w * .5 + d * .05, q + s * w - d * .015, q - d * .05])
    m.rows(rows[::-1], bone, '#d4f7fa', glow=1, shade=0)
    return lambda k: Vector((lerp(a.x, b.x, 1 - (1 - k) ** 2), lerp(a.y, b.y, 1 - (1 - k) ** 2), lerp(a.z, b.z, k ** 1.7))) + d * .07
ribbon('fall1', C[-1] + Vector((0, 0, -.02)), (-.17, -.26, 2.68), .10, .16, 0)
F = [ribbon('fall1', (.06, -.40, 2.78), (.36, -.30, 1.87), .16, .19, 0), ribbon('fall2', (.16, -.42, 1.95), (-.18, -.50, 1.00), .17, .20, 0), ribbon('fall3', (-.34, -.68, 1.08), (-.20, -.58, .27), .21, .24, 0)]
for i in range(3): m.ball(f'drop{i + 1}', (0, 0, 0), (.14, .08, .12), '#d8fffb', seg=6, rings=4, glow=2)
m.rows([ring((0, -.1, .27), .5, 0, n=14), ring((0, -.1, .27), .42, 0, n=14)], 'ripple', '#e6fffb', glow=3)
def branch(bone, p, q, r, col, col2, tip=None, **kw):
    p, q = Vector(p), Vector(q); mid = p.lerp(q, .5) + Vector(((q.x - p.x) * .25, (q.y - p.y) * .25, 0))
    m.tube([p, mid, q], [r, r * .85, r * .8], col, bone, seg=6, color2=col2, **kw); m.ball(bone, q, r * 1.15, tip or col2, seg=6, rings=4, **kw)
for q, r in (((.60, .62, 1.10), .10), ((.76, .36, .70), .09), ((.36, .78, .60), .085)): branch('coral_l', (.55, .48, .1), q, r, CORAL, CORAL2, '#ffd9cc', mirror=True)


def flow(t, n=1, amp=1.0):
    p = {'mid': ry(1.6 * wave(t)), 'high': ry(1.6 * wave(t, -.12)), 'fingers': size(1 + .05 * amp * wave(t, .1), None, 1 + .03 * amp * wave(t)), 'pool': size(1 + .012 * wave(t, .3)), 'ripple': size(.45 + 1.0 * ((t * n) % 1)) if .02 < (t * n) % 1 < .9 else size(.001)}
    for i in range(3):
        k = (t * n * 2 + i / 3) % 1; p[f'drop{i + 1}'] = move(*F[i](k)) * size((.35 + .8 * sin(pi * k)) * amp); p[f'fall{i + 1}'] = size(1 + .10 * wave(t, i / 3, 2 * n), 1 + .10 * wave(t, i / 3, 2 * n), 1)
        p[B[2 - i][0]] = rx(2 * wave(t, i / 3)) * size(1 + .04 * amp * wave(t, i / 3, n))
    for s, i in (('_l', 0), ('_r', .5)): p['coral' + s] = ry(3 * wave(t, i))
    return p
def idle(t): return flow(t)
def work(t):
    p = flow(t, 2, 1.35); p['trunk'] = size(1 + .03 * wave(t, 0, 2), None, 1 - .02 * wave(t, 0, 2)); return p
def build(t):
    e = lambda a, b: ramp(t, a, b) + .14 * sin(pi * clamp((t - a - (b - a) * .55) / (b - a)))
    g = {'pool': size(e(0, .24), None, ramp(t, 0, .24)), 'trunk': size(ramp(t, .06, .40), None, ramp(t, .10, .50)) * rz(-90 * (1 - ramp(t, .06, .66))), 'mid': size(1, None, ramp(t, .22, .60)), 'high': size(1, None, ramp(t, .34, .68)), 'low': size(e(.34, .56)), 'middle': size(e(.44, .66)), 'crown': size(e(.54, .76)), 'fingers': size(e(.60, .84))}
    for i, (a, b) in enumerate(((.78, .88), (.84, .93), (.90, .99))): g[f'fall{i + 1}'] = size(ramp(t, a, b)); g[f'drop{i + 1}'] = size(ramp(t, b, 1))
    for s, i in (('_l', 0), ('_r', .08)): g['coral' + s] = size(e(.22 + i, .58 + i))
    return merge(g, idle(0))
def death(t):
    dry = 1 - ramp(t, 0, .16); c = ramp(t, .14, .62); s = ramp(t, .5, 1); p = {f'fall{i}': size(dry) for i in (1, 2, 3)}
    p.update({'trunk': ry(-14 * c) * rx(6 * c) * size(1, None, 1 - .15 * s), 'mid': ry(-86 * c) * move(-.05 * c, -.10 * c, -.86 * c) * size(1, None, 1 - .28 * c), 'high': ry(-12 * ramp(t, .25, .7)) * rx(10 * c) , 'low': ry(-30 * c) * size(1 - .2 * s), 'middle': ry(30 * c), 'crown': size(1 - .2 * s), 'pool': size(1 + .05 * s, None, 1 - .5 * s)})
    for k, i in (('_l', 1), ('_r', -1)): p['coral' + k] = ry(55 * i * ramp(t, .3, .8))
    return p

m.clip('idle', 3.0, idle); m.clip('work', 2.0, work); m.clip('build', 3.0, build); m.clip('death', 1.5, death)
m.done()
