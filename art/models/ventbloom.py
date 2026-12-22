"""Vent Bloom: tube worms round a vent. Their red plumes strain the shining gas out of it: Glow."""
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

m = Lean('ventbloom', 'Vent Bloom', height=3.8, side='brine', about='Tube worms on a vent: Glow.')
F = -pi / 2
WO = [(180, .92, 2.75, .30), (128, 1.02, 2.15, .27), (232, 1.02, 2.30, .27), (78, 1.12, 1.45, .25), (284, 1.12, 1.30, .25), (38, 1.20, .80, .21), (322, 1.22, .90, .22)]    # degrees from the front, radius, height, thickness
PL = .84 * .88 / .27        # reach of a plume for each metre of tube
m.bone('root', (0, 0, 0), (0, 0, .3))
m.bone('exit', (0, -1.95, 0), (0, -1.95, .3), 'root')
m.bone('rock', (0, 0, 0), (0, 0, .5), 'root')
m.bone('lamp', (0, -.2, 1.5), (0, -.2, 1.8), 'root')
def foot(i): d, r, h, w = WO[i]; return polar(r, F + rad(d), .15)
def head(i): d, r, h, w = WO[i]; return polar(1.72 - PL * w, F + rad(d), h)       # plumes stay inside the footprint
for i in range(7): m.bone(f't{i}', foot(i), head(i), 'root'); m.bone(f'p{i}', head(i), head(i) + Vector((0, 0, .6)), f't{i}')
for i in range(2): m.bone(f'puff{i}', (.06 - .12 * i, -.05, .85), (.06 - .12 * i, -.05, 1.2), 'root', hidden=True)

# ---- the vent: dark chimney with light in it
N = 14; q = lambda j, k: 1 + .09 * sin(3 * j + k) + .05 * sin(7 * j)
G = lambda r, z, k: [polar(r * q(j, k), 2 * pi * j / N, z) for j in range(N)]
m.rings('rock', [G(1.62, 0, 0), G(1.42, .16, 0), G(.86, .30, 1), G(.60, .70, 1), G(.52, .86, 1), G(.38, .84, 1), G(.34, .62, 1)], '#35225c', color2=VIOLET2, shade=.2)
m.rings('rock', [G(.40, .60, 1), G(.2, .58, 1)], '#1d1230', top=True, shade=0)      # the dark throat under the light
m.rings('lamp', [G(.38, .70, 1), G(.2, .76, 1)], LIGHT, top=True, glow=4)
for d, l in ((8, 1.42), (62, 1.30), (104, 1.2), (205, 1.2), (262, 1.30), (345, 1.35)):      # shining cracks
    a = F + rad(d); s = polar(1, a + pi / 2, 0); m.raw([polar(.62, a, .73) + s * .07, polar(.90, a, .35) + s * .09, polar(l, a, .23), polar(.90, a, .35) - s * .05, polar(.62, a, .73) - s * .05], [[4, 3, 2, 1, 0], [0, 1, 2, 3, 4]], 'lamp', LIGHT, glow=3)
for d, r, s in ((20, 1.42, .2), (150, 1.45, .24), (205, 1.42, .2), (262, 1.5, .17), (100, 1.5, .17)): m.ball('rock', polar(r, F + rad(d), .10), (s, s, s * .9), VIOLET2, seg=7, rings=5)

# ---- the worms
for i, (d, r, h, w) in enumerate(WO):
    a, b = foot(i), head(i); o = polar(1, F + rad(d), 0); L = b - a; at = lambda k: a + L * k + o * (-.16 * sin(pi * k)) * h * .5 + polar(1, F + rad(d + 90), 0) * .05 * h * sin(2 * pi * k) * (1 if i % 2 else -1)
    m.tube([at(k) for k in (0, .3, .55, .8, 1)], [w * 1.12, w * .92, w * .95, w * .92, w * 1.15], '#d9a98c', f't{i}', seg=8, color2=SAND2, shade=.08)
    for k in ((.80, .42) if h > 1.4 else (.72,)): z = (.27 if k > .6 else .17) / h; m.tube([at(k - z), at(k - z * .3), at(k + z)], [w * 1.06, w * 1.38, w * 1.18], TEAM, f't{i}', seg=8, cap=False, shade=.04)
    # plume: broad feathers falling outwards round a light
    n = 7; s = w / .27 * .88
    for j in range(n):
        c = 2 * pi * (j + .5 * (i % 2)) / n; u = polar(1, c, 0); v = polar(1, c + pi / 2, 0); up = Vector((0, 0, 1))
        m.leaf([b + u * .12 * s, b + u * .24 * s + up * .40 * s, b + u * .54 * s + up * .74 * s, b + u * .84 * s + up * .80 * s], [.08 * s, .16 * s, .22 * s, .05 * s], v, '#7a45b8', f'p{i}', thick=.05, color2='#e6b8ff', shade=.10)      # lilac: on coral a red player's bands were lost
    m.ball(f'p{i}', b + Vector((0, 0, .22 * s)), (.17 * s, .17 * s, .28 * s), LIGHT, seg=7, rings=5, glow=3)
for i, r in enumerate((.26, .22)): m.ball(f'puff{i}', m.bones[f'puff{i}'][0], r, LIGHT, seg=8, rings=6, glow=2.5)

# ---- clips
def pump(x): x %= 1.0; return track(x, (0, 0), (.18, 1), (.42, -.45), (.7, 0), (1, 0))       # closes quickly, throws open, rests
def shine(x, z):     # the light follows the rock, although it has its own bone and can go out
    h = m.bones['lamp'][0]; return size(x, None, z) * move(0, (x - 1) * h.y, (z - 1) * h.z)
def calm(t, n=1, k=1.0):
    r = 1 + .006 * k * wave(t, 0, n); p = {'rock': size(r), 'lamp': shine(r, r)}
    for i, (d, r, h, w) in enumerate(WO):
        a = F + rad(d); f = i * .14; p[f't{i}'] = lean(a, 2.2 * k * wave(t, f, n)) * lean(a + pi / 2, 2.0 * k * wave(t, f + .25, n)); s = .06 * k * wave(t, f + .1, n); p[f'p{i}'] = lean(a, 4 * k * wave(t, f - .15, n)) * size(1 + s, None, 1 - s)
    return p
def work(t):
    p = calm(t, 1, 1.2)
    for i in range(7): x = pump(t * 2 + i * .143); p[f'p{i}'] = p[f'p{i}'] * size(1 - .52 * x if x > 0 else 1 - .40 * x, None, 1 + .30 * x); p[f't{i}'] = p[f't{i}'] * size(1 + .07 * x, None, 1 - .05 * x)
    for i in range(2): u = (t * 1 + i * .5) % 1; p[f'puff{i}'] = move(.18 * sin(6 * u + i) * u, .1 * u, 2.6 * u) * size(1.25 * sin(pi * u) ** .6 if 0 < u < 1 else 0)
    return p
def build(t):
    g = {'rock': size(max(.02, pop(t, 0, .28, .06)), None, pop(t, .04, .34, .1))}
    g['lamp'] = shine(g['rock'].s.x, g['rock'].s.z)
    for i in range(7): a = .20 + .07 * [0, 2, 1, 4, 3, 5, 6][i] * .85; g[f't{i}'] = grow(t, a, a + .26); k = ramp(t, a + .24, a + .42); g[f'p{i}'] = size(lerp(.28, 1, pop(t, a + .24, a + .42, .2)), None, lerp(.8, 1, k))
    return merge(calm(0), g)
def death(t):
    o = 1 - ramp(t, .22, .5); g = {'rock': size(1 + .06 * ramp(t, .4, 1), None, 1 - .62 * ramp(t, .35, 1)), 'lamp': shine(o, o)}
    for i, (d, r, h, w) in enumerate(WO): s = .06 * ((i * 3) % 7); k = clamp((t - s) / .5) ** 2; c = ramp(t, s * .5, s * .5 + .25); g[f't{i}'] = lean(F + rad(d + 14 * (i % 3 - 1)), 80 * k) * size(1, None, 1 - .45 * k) * move(0, 0, -.02 * k); g[f'p{i}'] = size(1 - .5 * c, None, 1 - .25 * c)
    return merge(calm(0), g)
m.clip('idle', 4.0, calm); m.clip('work', 3.0, work); m.clip('build', 3.0, build); m.clip('death', 1.5, death)
m.done()
