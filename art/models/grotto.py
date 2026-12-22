"""Grotto: a turban shell as large as a house. Its mouth is a cave with light in it, and somebody always looks out."""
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

m = Lean('grotto', 'Grotto', height=4.2, side='brine', about='A shell cave: Courser, Bulwark, Volteel, Angler.')
MX = .78
m.bone('root', (0, 0, 0), (0, 0, .3))
m.bone('exit', (MX, -2.9, 0), (MX, -2.9, .3), 'root')
m.bone('ground', (0, 0, 0), (0, 0, .2), 'root')
m.bone('w0', (.1, .1, 0), (.1, .1, 1.2), 'root')
m.bone('w1', (-.35, .15, 1.6), (-.35, .15, 2.3), 'w0')
m.bone('w2', (-.42, .35, 2.7), (-.42, .4, 3.2), 'w1')
m.bone('lip', (MX, -.55, .1), (MX, -.55, 1.2), 'w0')
m.bone('lamp', (MX, -.9, 1.9), (MX, -.9, 2.2), 'root')
m.bone('eyes', (MX, .1, 1.05), (MX, .1, 1.4), 'root')
for s, x, y in (('l', 2.12, -1.55), ('r', -.45, -1.70)): k = 1 if s == 'l' else -1; m.bone('stalk_' + s, (x, y, .1), (x, y - .1, 1.2), 'root'); m.bone('bulb_' + s, (x - .13 * k, y - .25, 1.5), (x - .13 * k, y - .3, 1.1), 'stalk_' + s)
for i in range(3): m.bone(f'bub{i}', (MX + (-.4, .35, 0)[i], -1.0, .8), (MX + (-.4, .35, 0)[i], -1.0, 1.0), 'root', hidden=True)

# ---- the shell: a tube winding up round a leaning axis
AX = (rx(9) * ry(-9)).q; C = Vector((-.32, .10, 1.13)); R0, T0, H, DEC, TURNS, SEG = 1.10, 1.22, 2.55, .47, 2.75, 14
def whorl(n, f=1.0, seg=SEG, rib=0.0):
    s = DEC ** n; a = 2 * pi * n; o = Vector((cos(a), sin(a), 0)); c = o * R0 * s + Vector((0, 0, H * (1 - s)))
    r = T0 * s * f * (1 + rib); out = []
    for j in range(seg):
        b = 2 * pi * (j + .5) / seg; p = C + AX @ (c + o * r * cos(b) + Vector((0, 0, r * 1.02 * sin(b)))); p.z = max(p.z, 0); out.append(p)
    return out
def wt(n):
    a, b = ramp(n, .55, .95), ramp(n, 1.35, 1.7); w = {'w0': 1 - a, 'w1': a * (1 - b), 'w2': a * b}; return {k: x for k, x in w.items() if x > 0}
K = 40; NS = [TURNS * (i / K) ** 1.0 for i in range(K + 1)]
rows = [whorl(n, rib=.055 if i % 2 else -.02) for i, n in enumerate(NS)]
def strip(js, color, **kw):
    v, w, f = [], [], []; k = len(js) + 1
    for i, n in enumerate(NS): v += [rows[i][j % SEG] for j in js + [js[-1] + 1]]; w += [wt(n)] * k
    for i in range(K): f += [[i * k + q, (i + 1) * k + q, (i + 1) * k + q + 1, i * k + q + 1] for q in range(k - 1)]
    m.raw(v, f, w, color, **kw)
strip([-4, -3, -2, -1], '#c98a86', color2=SAND, shade=.10)          # under side, warm
strip([0, 1], SAND, color2=SAND2, shade=.05)
strip([2], TEAM, shade=.05)
strip([3, 4], SAND, color2=SAND2, shade=.05)
strip([5, 6, 7, 8, 9], '#e8a08c', color2=SAND, shade=.05)
m.ball('w2', rows[-1][0].lerp(rows[-1][SEG // 2], .5), .16, CORAL, seg=7, rings=5)
# blunt horns on the shoulder
for n in (.12, .26, .40, .54, .68, .82, .96, 1.12, 1.30, 1.50):
    s = DEC ** n; r = whorl(n); a = r[1].lerp(r[2], .5); mid = sum(r, Vector()) / SEG; d = (a - mid).normalized()
    m.spike(max(wt(n), key=wt(n).get), a - d * .1 * s, a + d * .62 * s + Vector((0, 0, .22 * s)), .27 * s, CORAL, color2=CORAL2, seg=6)

# ---- mouth: thick lip, dark violet inside, light at the end
SM = 16
def mouth(f, y, n=0.0, sq=1.0):
    c = sum(whorl(n), Vector()) / SEG; o = AX @ Vector((cos(2 * pi * n), sin(2 * pi * n), 0)); up = AX @ Vector((0, 0, 1)); fw = AX @ Vector((sin(2 * pi * n), -cos(2 * pi * n), 0)); out = []
    for j in range(SM):
        b = -2 * pi * (j + .5) / SM; p = c + (o * cos(b) + up * sin(b) * sq) * T0 * f * DEC ** n + fw * y; p.z = max(p.z, .03 if f < 1 else 0); out.append(p)
    return out
lob = lambda ring, k: [p + (p - sum(ring, Vector()) / SM) * (k if j % 2 else -k) * (1 if p.z > .4 else 0) for j, p in enumerate(ring)]
m.rings('lip', [mouth(1.0, -.15), lob(mouth(1.24, .10), .03), lob(mouth(1.27, .30), .03), mouth(1.05, .40), mouth(.90, .22), mouth(.86, 0)], CORAL, color2='#ff9f88', flip=True, shade=.08)
m.rings('lip', [mouth(.87, .02), mouth(.84, -.1, .05), mouth(.8, -.1, .12), mouth(.7, 0, .20)], VIOLET, top=True, flip=True, color2='#3a2466', shade=.25)
c = Vector((MX, .15, 1.2)); m.ball('lip', c + Vector((0, .25, .55)), (.34, .2, .2), LIGHT, seg=8, rings=5, glow=3)
for s in (-1, 1): m.ball('eyes', (MX + s * .27, -.02, 1.02), (.19, .16, .24), '#ffe9a0', seg=9, rings=6, glow=2); m.ball('eyes', (MX + s * .25, -.17, 1.03), (.08, .05, .15), '#1d1230', seg=6, rings=4)

# ---- wet ground, reef stones, coral
N = 24; rk = lambda j, k: 1 + .07 * sin(4 * j + k)
G = lambda r, z, k: [Vector((r * rk(j, k) * cos(2 * pi * j / N), r * rk(j, k) * sin(2 * pi * j / N), z)) for j in range(N)]
m.ball('ground', (-1.05, .15, .10), (1.12, 1.25, .98), VIOLET, seg=10, rings=6, color2=VIOLET2)
m.rings('ground', [G(2.52, 0, 1), G(2.36, .10, 1), G(1.4, .12, 2)], VIOLET, color2='#6a48a0', top=True)
P = lambda k, z: [Vector((MX + 1.02 * k * cos(2 * pi * j / 14), -1.45 + 1.12 * k * sin(2 * pi * j / 14), z)) for j in range(14)]
m.rings('ground', [P(1, .10), P(.94, .15), P(.62, .155)], TEAL, top=True, shade=0); m.rings('ground', [P(.62, .165), P(.50, .17)], TEAL2, shade=0)
for x, y, r, col in ((-1.35, -1.75, .52, VIOLET2), (-2.0, -.95, .42, '#a06fd0'), (-.62, -2.05, .34, SAND), (2.2, .75, .40, VIOLET2), (2.05, -1.35, .36, VIOLET2), (-1.95, 1.35, .45, VIOLET2)):
    m.ball('ground', (x, y, r * .35), (r, r, r * .8), col, seg=8, rings=5, color2=SAND2 if col == SAND else None)
def bush(x, y, h, seed):
    q = random.Random(seed)
    for i in range(5):
        a = i * 1.26 + q.random(); e = Vector((x + .34 * h * cos(a), y + .34 * h * sin(a), h * q.uniform(.7, 1.05))); b = Vector((x, y, .1)); m.tube([b, b.lerp(e, .55) + Vector((.1 * h * cos(a), .1 * h * sin(a), 0)), e], [.13, .11, .08], CORAL, 'ground', seg=5, color2=CORAL2)
bush(-1.62, -1.35, 1.15, 1); bush(-2.05, .55, .95, 2); bush(1.75, 1.45, 1.0, 3)
# lanterns at the door, on stalks
m.tube([(2.12, -1.55, .05), (2.28, -1.55, .6), (2.22, -1.62, 1.10), (2.0, -1.80, 1.42)], [.15, .11, .09, .07], TEAL, 'stalk_l', seg=6, color2=TEAL2)
m.tube([(-.45, -1.70, .05), (-.60, -1.70, .6), (-.55, -1.78, 1.15), (-.38, -1.95, 1.50)], [.15, .11, .09, .07], TEAL, 'stalk_r', seg=6, color2=TEAL2)
for s, x, y in (('l', 2.0, -1.80), ('r', -.32, -1.95)):
    m.ball('bulb_' + s, (x, y, 1.34), (.21, .21, .25), LIGHT, seg=8, rings=6, glow=3); m.lathe('bulb_' + s, (x, y, 1.42), [(.25, 0), (.16, .16), (.04, .24)], TEAM, seg=8)
for i, r in enumerate((.17, .13, .2)): m.ball(f'bub{i}', m.bones[f'bub{i}'][0], r, LIGHT, seg=7, rings=5, glow=2)

# ---- clips
def calm(t, n=1, k=1.0):
    p = {'w0': size(1 + .010 * k * wave(t, 0, n), None, 1 + .016 * k * wave(t, 0, n)), 'w1': ry(1.0 * k * wave(t, .1, n)) * size(1 + .012 * k * wave(t, .15, n)), 'w2': ry(1.6 * k * wave(t, .2, n)) * size(1 + .02 * k * wave(t, .3, n)), 'lip': size(1 + .02 * k * wave(t, .5, n), 1, 1 + .02 * k * wave(t, .5, n))}
    for s, a in (('l', 0), ('r', .4)): p['stalk_' + s] = ry(4 * k * wave(t, a, n)) * rx(3 * k * wave(t, a + .3, n)); p['bulb_' + s] = ry(-9 * k * wave(t, a + .1, n)) * size(1 + .05 * k * wave(t, a, n))
    return p
def idle(t):
    p = calm(t); shut = max(bump(t, .40, .43, .47), bump(t, .50, .53, .57)); p['eyes'] = size(1, 1, 1 - .92 * shut) * move(.10 * (ramp(t, .12, .2) - ramp(t, .34, .4)) - .10 * (ramp(t, .6, .68) - ramp(t, .84, .92)), 0, 0); return p
def work(t):
    p = calm(t, 2, 1.9); come = ramp(t, .30, .55) * (1 - ramp(t, .72, .9)); p['eyes'] = move(0, -.42 * come, .10 * come + .03 * wave(t, 0, 4)) * size(1 + .25 * come, None, (1 + .25 * come) * (1 - .92 * bump(t, .08, .12, .16)))
    p['lip'] = p['lip'] * size(1 + .05 * come, 1, 1 + .05 * come)
    for i in range(3): u = (t + i / 3) % 1; p[f'bub{i}'] = move(.12 * wave(u, 0, 2), -.9 * u, 2.6 * u * u + .4 * u) * size(max(0, sin(pi * u)) ** .5)
    return p
def build(t):
    k = pop(t, .10, .72, .05); s = max(.03, k); g = {'ground': size(max(.02, pop(t, 0, .3, .05)), None, ramp(t, 0, .2)), 'w0': size(s) * rz(-250 * (1 - ramp(t, .05, .72)) ), 'w1': size(lerp(.75, 1, ramp(t, .4, .78))), 'w2': size(lerp(.6, 1, ramp(t, .5, .85))), 'lip': size(1, lerp(.7, 1, ramp(t, .6, .85)), 1), 'eyes': size(ramp(t, .88, .96))}
    for q, a in (('l', .66), ('r', .74)): g['stalk_' + q] = grow(t, a, a + .2); g['bulb_' + q] = size(pop(t, a + .12, a + .26))
    return merge(idle(0), g)
def death(t):
    a, b = clamp(t / .55) ** 2, ramp(t, .30, .85); jolt = .5 * sin(40 * t) * (1 - t)
    g = {'w0': ry(-10 * b + 2 * jolt) * rx(4 * b) * size(1 + .10 * b, None, 1 - .66 * b) * move(0, 0, -.30 * b), 'w1': ry(-34 * b) * rz(30 * b) * move(-.85 * b, -.95 * b, -.55 * b) * size(1, None, 1 + .9 * b)      # the top breaks off and rolls to the front
         , 'w2': ry(-62 * ramp(t, .2, .8)) * move(-.55 * b, -.2 * b, -.35 * b), 'lip': size(1 + .12 * b, 1, 1 - .25 * b), 'eyes': size(1 - ramp(t, .05, .18)), 'ground': size(1, None, 1 - .3 * b)}
    for q, k in (('l', 1), ('r', -1)): d = ramp(t, .15, .6); g['stalk_' + q] = ry((-74 if k > 0 else -78) * d) * rx(-14 * d); g['bulb_' + q] = size(1 - .6 * d)
    return merge(idle(0), g)
m.clip('idle', 5.0, idle); m.clip('work', 3.0, work); m.clip('build', 3.0, build); m.clip('death', 1.5, death)
m.done()
