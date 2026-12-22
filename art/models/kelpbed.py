"""Kelp Bed: a fountain of broad kelp full of ripe fruit, planted in a round shell dish. The Brine eat this."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

class Lean(Model):       # thrifty shapes: flat ends of tubes and lathes without middle point, spikes are plain cones
    def raw(self, verts, faces, weights, color, **kw):
        n = getattr(self, 'ends', 0); self.ends = 0
        if n:
            b = len(verts) - 1 - n; faces = [list(range(n, 0, -1))] + faces[n:-n] + [list(range(b, b + n))]
            faces = [[i - 1 for i in f] for f in faces]; verts = verts[1:-1]; weights = weights if isinstance(weights, str) else weights[1:-1]
        super().raw(verts, faces, weights, color, **kw)
    def lathe(self, bone, at, profile, color, seg=12, **kw):
        self.ends = seg; super().lathe(bone, at, profile, color, seg=seg, **kw)
    def tube(self, path, radii, color, bones, seg=8, **kw):
        self.ends = seg if kw.get('cap', True) else 0
        super().tube(path, radii, color, bones, seg=seg, **kw)
    def spike(self, bone, base, tip, r, color, seg=5, **kw):
        a, b = Vector(base), Vector(tip); d = (b - a).normalized(); s = Vector((1, 0, 0)) if abs(d.x) < .9 else Vector((0, 1, 0)); s = (s - d * s.dot(d)).normalized(); u = d.cross(s)
        self.raw([a + s * r * cos(2 * pi * i / seg) + u * r * sin(2 * pi * i / seg) for i in range(seg)] + [b], [[i, (i + 1) % seg, seg] for i in range(seg)], bone, color, **kw)
    def rings(self, bone, rows, color, low=False, top=False, wrap=False, flip=False, **kw):
        """Skin over rows of points (each row counter-clockwise seen from where the rows go). bone: name or fn(row, col)."""
        n = len(rows[0]); k = len(rows)
        f = [[i * n + j, i * n + (j + 1) % n, (i + 1) % k * n + (j + 1) % n, (i + 1) % k * n + j] for i in range(k if wrap else k - 1) for j in range(n)]
        if low: f.append(list(range(n))[::-1])
        if top: f.append([(k - 1) * n + j for j in range(n)])
        if flip: f = [x[::-1] for x in f]
        self.raw([p for r in rows for p in r], f, bone if isinstance(bone, str) else [bone(i, j) for i in range(k) for j in range(n)], color, **kw)
    def spot(self, bone, at, r, d, s, color, seg=6, **kw):
        """A flat blot on an ellipsoid at `at` with radii r, in direction d."""
        d = Vector(d).normalized(); r = Vector(r); k = 1 / math.sqrt(sum((d[i] / r[i]) ** 2 for i in range(3))); n = Vector([d[i] / r[i] ** 2 for i in range(3)]).normalized()
        self.ball(bone, Vector(at) + d * k, (s, s, s * .35), color, seg=seg, rings=4, rot=Pose(Vector((0, 0, 1)).rotation_difference(n)), **kw)
    def leaf(self, path, widths, side, color, bones, thick=.045, **kw):
        """Blade with a rib: widths are half widths, side the direction of its width."""
        self.tube(path, [(w, min(thick, w)) for w in widths], color, bones, seg=4, up=side, **kw)

def polar(r, a, z): return Vector((r * cos(a), r * sin(a), z))
def rad(d): return math.radians(d)
def lean(a, deg): return Pose(Quaternion((-sin(a), cos(a), 0), math.radians(deg)))      # top tips to the direction a (radians)
def pop(t, a, b, over=.16): k = ramp(t, a, b); return k + over * sin(pi * k) * k          # grows a little too far, ends at 1
def grow(t, a, b): k = pop(t, a, b); return size(k ** 1.3 if k < 1 else k, None, k)

CORAL, CORAL2, TEAL, TEAL2, VIOLET, VIOLET2, SAND, SAND2, LIGHT = '#ff7d6b', '#ffc4a8', '#1f9e9a', '#48d3c0', '#4b2f7a', '#7d57b0', '#f0d9ae', '#fff1d2', '#7dfff0'

m = Lean('kelpbed', 'Kelp Bed', height=4.0, side='brine', about='Swaying kelp with ripe fruit: food.')
KELP, KELP2, KELP3, FRUIT, FRUIT2 = '#14706f', '#2fb8a0', '#8be0a8', '#ff8a3c', '#ffd65e'
F = -pi / 2
m.bone('root', (0, 0, 0), (0, 0, .3))
m.bone('exit', (0, -1.95, 0), (0, -1.95, .3), 'root')
m.bone('dish', (0, 0, 0), (0, 0, .4), 'root')
m.bone('lamp', (0, -.5, 1.4), (0, -.5, 1.7), 'root')
ST = [(100, .12, 3.9, .80), (28, .42, 2.9, 1.25), (152, .42, 3.1, 1.2), (236, .42, 2.3, 1.22), (-54, .42, 2.7, 1.22)]       # direction, foot radius, height, reach
def spine(i, k):       # k 0..1 along the stalk: up, then over and down
    d, r, h, o = ST[i]; a = rad(d); return polar(r + (o - r) * (k ** 1.9), a, .2 + h * (1.22 * k - .36 * k ** 3.2))
for i in range(5):
    for j, (a, b) in enumerate(((0, .36), (.36, .7), (.7, 1))): m.bone(f's{i}{j}', spine(i, a), spine(i, b), f's{i}{j - 1}' if j else 'root')
def bn(i): return [f's{i}{j}' for j in range(3)]
def on(i, k): return f's{i}{0 if k < .36 else 1 if k < .7 else 2}'

# ---- the dish: a scalloped shell, every other rib in the player's colour
N = 24
def ring(r, z, w=0.0, u=0.0): return [polar(r * (1 + (w if j % 2 else -w)), 2 * pi * j / N, z + (u if j % 2 else -u)) for j in range(N)]
out = [ring(1.12, 0), ring(1.42, .16, .02), ring(1.64, .50, .035, .04)]; inn = [ring(1.64, .50, .035, .04), ring(1.38, .47, .03, .03), ring(1.26, .24)]
def ribs(rows, sel, color, **kw):
    v = [p for r in rows for p in r]; f = [[i * N + j, i * N + (j + 1) % N, (i + 1) * N + (j + 1) % N, (i + 1) * N + j] for i in range(len(rows) - 1) for j in range(N) if sel(j)]
    m.raw(v, f, 'dish', color, **kw)
team = lambda j: j % 6 < 4
for rows in (out, inn): ribs(rows, team, TEAM, shade=.08); ribs(rows, lambda j: not team(j), '#e8b99a', color2=SAND2, shade=.08)
W = lambda r, z: [polar(r, 2 * pi * j / 14, z) for j in range(14)]
m.rings('dish', [W(1.36, .33), W(.95, .35), W(.45, .35)], TEAL, top=True, shade=0); m.rings('dish', [W(1.18, .365), W(1.05, .37)], TEAL2, shade=0)
m.ball('dish', (0, 0, .30), (.72, .72, .28), VIOLET, seg=9, rings=5, color2=VIOLET2)

# ---- kelp
def fruit(b, at, r, k=0):
    at = Vector(at); m.ball(b, at, (r, r, r * 1.12), FRUIT, seg=7, rings=5, color2=FRUIT2, shade=.04)
    m.spike(b, at + Vector((0, 0, r * .85)), at + Vector((0, 0, r * 1.9)), r * .42, KELP2, seg=4)
for i, (d, r, h, o) in enumerate(ST):
    a = rad(d); side = polar(1, a + pi / 2, 0); n = 9; ks = [j / (n - 1) for j in range(n)]
    path = [spine(i, k) + side * .11 * sin(k * 9 + i) for k in ks]
    m.leaf(path, [.12, .17, .24, .20, .32, .25, .34, .24, .05], side, KELP, bn(i), thick=.06, color2=KELP3, blendness=.9)
    for q, (k, s, l) in enumerate(((.10, 1, 1.75), (.24, -1, 1.75), (.46, 1, 1.45), (.66, -1, 1.10))):      # long straps that stream upwards
        p = spine(i, k); t = a + s * (1.15 if i else 1.9); ou = polar(1, t, 0); up = Vector((0, 0, 1)); w = polar(1, t + pi / 2, 0)
        pts = [p, p + ou * l * .20 + up * l * .26 + w * .06, p + ou * l * .40 + up * l * .58 - w * .08, p + ou * l * .60 + up * l * .80 + w * .05, p + ou * l * .86 + up * l * .84]
        pts = [Vector((v.x, v.y, 0)) * min(1, 1.62 / max(Vector((v.x, v.y)).length, .1)) + up * v.z for v in pts]
        m.leaf(pts, [.09, .25, .20, .27, .04], w, KELP if q % 2 else '#1a8f8c', on(i, k), thick=.05, color2=KELP2 if q % 2 else KELP3)
    for k, s, x in ((.38, .32, .30), (.50, -.30, .36), (.66, .10, .42)):
        p = spine(i, k) + side * s + polar(x, a, -.05); fruit(on(i, k), p, .30 if k < .6 else .25)

# ripe ones float in the dish
for x, y, r in ((-.52, -1.05, .30), (.12, -1.18, .33), (.68, -.92, .26)): m.ball('dish', (x, y, .42), (r, r, r), FRUIT, seg=8, rings=6, color2=FRUIT2, shade=.04); m.spike('dish', (x, y, .42 + r * .85), (x + .05, y, .42 + r * 1.7), r * .42, KELP2, seg=4)

# ---- clips: one slow swell goes round the bed
def sway(t, k=1.0, n=1):
    p = {'dish': size(1 + .008 * k * wave(t, 0, n))}
    for i, (d, r, h, o) in enumerate(ST):
        a = rad(d); f = i * .13
        for j, g in enumerate((2.2, 3.6, 6.0)): p[f's{i}{j}'] = lean(a, g * k * wave(t, f - .13 * j, n)) * lean(a + pi / 2, g * .8 * k * wave(t, f + .25 - .13 * j, n))
    return p
def work(t):
    p = sway(t, 1.7, 2)
    for i in range(5): s = .07 * wave(t, i * .2, 2); p[f's{i}1'] = p[f's{i}1'] * size(1 + s, None, 1 - s * .5)
    return p
def build(t):
    g = {'dish': size(max(.02, pop(t, 0, .28, .08)), None, pop(t, .03, .30))}
    for i in range(5):
        a = .16 + .08 * i; g[f's{i}0'] = grow(t, a, a + .40) * rz(70 * (1 - ramp(t, a, a + .4)))
        g[f's{i}1'] = size(lerp(.3, 1, ramp(t, a + .10, a + .46))) * lean(rad(ST[i][0]), -30 * (1 - ramp(t, a + .1, a + .5))); g[f's{i}2'] = size(lerp(.15, 1, ramp(t, a + .2, a + .5))) * lean(rad(ST[i][0]), -55 * (1 - ramp(t, a + .2, a + .5)))
    return merge(sway(0), g)
def death(t):
    g = {'dish': size(1 + .10 * ramp(t, .4, 1), None, 1 - .45 * ramp(t, .4, 1))}
    for i, (d, r, h, o) in enumerate(ST):
        a = rad(d + (0 if i else 95)); s = .07 * i; k = clamp((t - s) / .62) ** 2; u = ramp(t, s, s + .3)
        g[f's{i}0'] = lean(a, 72 * k) * size(1 - .22 * k, None, 1 - .48 * k); g[f's{i}1'] = lean(a, 12 * k); g[f's{i}2'] = lean(a, 16 * u - 22 * k)
    return merge(sway(0), g)
m.clip('idle', 4.5, sway); m.clip('work', 3.0, work); m.clip('build', 3.0, build); m.clip('death', 1.5, death)
m.done()
