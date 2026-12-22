"""Brood Pool: eggs in warm water inside a crown of coral. When it works the great egg opens and somebody looks out."""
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
        d = Vector(d).normalized(); r = Vector(r); at = Vector(at); k = 1 / math.sqrt(sum((d[i] / r[i]) ** 2 for i in range(3))); n = Vector([d[i] / r[i] ** 2 for i in range(3)]).normalized()
        q = Vector((0, 0, 1)).rotation_difference(n); c = at + d * k; hug = s * s / (2 * min(r)) * .55
        self.raw([c + q @ Vector((s * cos(2 * pi * i / seg), s * sin(2 * pi * i / seg), .015 - hug)) for i in range(seg)] + [c + n * .045], [[i, (i + 1) % seg, seg] for i in range(seg)], bone, color, **kw)
    def leaf(self, path, widths, side, color, bones, thick=.045, **kw):
        """Blade with a rib: widths are half widths, side the direction of its width."""
        self.tube(path, [(w, min(thick, w)) for w in widths], color, bones, seg=4, up=side, **kw)

def polar(r, a, z): return Vector((r * cos(a), r * sin(a), z))
def rad(d): return math.radians(d)
def lean(a, deg): return Pose(Quaternion((-sin(a), cos(a), 0), math.radians(deg)))      # top tips to the direction a (radians)
def pop(t, a, b, over=.16): k = ramp(t, a, b); return k + over * sin(pi * k) * k          # grows a little too far, ends at 1
def grow(t, a, b): k = pop(t, a, b); return size(k ** 1.3 if k < 1 else k, None, k)

CORAL, CORAL2, TEAL, TEAL2, VIOLET, VIOLET2, SAND, SAND2, LIGHT = '#ff7d6b', '#ffc4a8', '#1f9e9a', '#48d3c0', '#4b2f7a', '#7d57b0', '#f0d9ae', '#fff1d2', '#7dfff0'

m = Lean('broodpool', 'Brood Pool', height=2.8, side='brine', about='Eggs in a ring of coral: Nipper, Snapper, Urchin.')
F = -pi / 2                                    # the front
m.bone('root', (0, 0, 0), (0, 0, .3))
m.bone('exit', (0, -2.9, 0), (0, -2.9, .3), 'root')
m.bone('bed', (0, 0, .02), (0, 0, .4), 'root')
m.bone('water', (0, 0, .36), (0, 0, .6), 'bed')
m.bone('lamp', (0, -.4, 1.6), (0, -.4, 1.9), 'root')
m.bone('frill', (0, 0, .5), (0, 0, .8), 'bed')
CO = [(52, .95), (92, 1.35), (133, 1.9), (180, 2.35), (227, 1.95), (268, 1.3), (308, 1.0)]     # degrees from the front, height
for i, (d, h) in enumerate(CO): a = F + rad(d); m.bone(f'c{i}', polar(2.12, a, .3), polar(2.2, a, h), 'root')
EG = [(0, .16, .66, .92), (-1.02, -.30, .50, .66), (1.02, -.42, .47, .62), (.98, .74, .52, .70), (-.90, .92, .48, .64)]
for i, (x, y, r, h) in enumerate(EG): m.bone(f'e{i}', (x, y, .22), (x, y, .22 + h), 'root')
m.bone('cap', (0, .60, 1.12), (0, .1, 1.5), 'e0')
m.bone('baby', (0, .12, .75), (0, .12, 1.1), 'e0')

# ---- reef bed: dark rock, open to the front
def openness(a): d = abs((a - F + pi) % (2 * pi) - pi); return ramp(d, rad(16), rad(48))
N = 28; A = [2 * pi * j / N for j in range(N)]
def rock(j): return 1 + .06 * sin(5 * j) + .04 * sin(11 * j + 2)
rows = [[polar(2.62 * rock(j), a, 0) for j, a in enumerate(A)],
        [polar(2.48 * rock(j + 3), a, lerp(.05, .34, openness(a))) for j, a in enumerate(A)],
        [polar(2.14, a, lerp(.10, .62 + .07 * sin(7 * j), openness(a))) for j, a in enumerate(A)],
        [polar(1.72, a, lerp(.16, .50, openness(a))) for j, a in enumerate(A)],
        [polar(1.60, a, .10) for a in A]]
m.rings('bed', rows, VIOLET, color2=VIOLET2, shade=.2)
# ---- water, lighter in the middle, runs out in front
m.rings('water', [[polar(1.78, a, .34) for a in A[::2]], [polar(1.2, a, .37) for a in A[::2]], [polar(.6, a, .37) for a in A[::2]]], TEAL, top=True, shade=0)
m.rings('water', [[polar(1.30 + .10 * sin(9 * a), a, .385) for a in A], [polar(1.10 + .10 * sin(9 * a + .5), a, .39) for a in A]], TEAL2, shade=0)
sp = [[(-.62, -1.45, .36), (.62, -1.45, .36)], [(-.60, -1.85, .27), (.60, -1.85, .27)], [(-.72, -2.3, .12), (.72, -2.3, .12)], [(-.55, -2.72, .02), (.55, -2.72, .02)]]
for (p, q), (r, s) in zip(sp, sp[1:]): m.raw([p, q, s, r], [[3, 2, 1, 0]], 'water', TEAL, shade=0)
for (p, q), (r, s) in zip(sp, sp[1:]): m.raw([Vector((v[0] * .5 + .05, v[1], v[2] + .03)) for v in (p, q, s, r)], [[3, 2, 1, 0]], 'water', TEAL2, shade=0)
# ---- soft ruffled mantle between water and coral, in the player's colour
M = 40; B = [F + rad(33) + rad(294) * j / (M - 1) for j in range(M)]
def ruff(j): return .10 * (1 if j % 2 else -1)
top = [[polar(1.46 + .5 * ruff(j), a, .52 + ruff(j) * .8), polar(1.72, a, .74 + ruff(j) * .5), polar(2.08, a, .72)] for j, a in enumerate(B)]
v = [p for r in top for p in r]; f = [[j * 3 + i, j * 3 + i + 1, j * 3 + i + 4, j * 3 + i + 3] for j in range(M - 1) for i in range(2)]
m.raw(v, f, 'frill', TEAM, shade=.06)
m.raw([p - Vector((0, 0, .09)) for p in v], [x[::-1] for x in f], 'frill', CORAL, shade=.06)

# ---- coral: broad paddles spread like hands round the nest (elkhorn), tips curling inwards. No straight pillars: salt has those
def antler(b, at, a, h, r, seed):
    q = random.Random(seed); at = Vector(at); out = polar(1, a, 0); side = polar(1, a + pi / 2, 0); up = Vector((0, 0, 1)); foot = at - up * .15; oh = min(h, 1.45); n = 5 if h > 1.1 else 4
    for i in range(n):
        g = rad((i - (n - 1) / 2) * 25 + q.uniform(-5, 5)); l = h * (1.06 - .10 * abs(i - 2) ** 1.3) * q.uniform(.92, 1.06); d = side * sin(g) + up * cos(g); w = r * 1.18; o = .05 * (i % 2)
        pts = [foot, at + d * l * .36 + out * (.24 + o) * oh, at + d * l * .70 + out * (.36 + o) * oh, at + d * l * .93 + out * (.30 + o) * oh, at + d * l * 1.02 + out * (.22 + o) * oh]
        m.tube(pts, [(w * .8, .12), (w * .95, .11), (w * 1.30, .10), (w * 1.02, .09), (w * .38, .05)], ('#cf5c5c', '#dd6c62')[i % 2], b, seg=4, up=side * cos(g) - up * sin(g), color2='#ffaa94', shade=.12)      # pale, so that a red player's mantle stands out
for i, (d, h) in enumerate(CO):
    a = F + rad(d); antler(f'c{i}', polar(2.06, a, .42), a, h, .10 + .085 * h, i)
    b = a + rad(19 if i < 3 else -19 if i > 3 else 17)
    if i not in (0, 6) or True: m.ball(f'c{i}', polar(2.2, b, .48), (.32, .32, .27), ['#a06fd0', SAND, '#ff9a84'][i % 3], seg=7, rings=4, color2=SAND2 if i % 3 == 1 else None)
for d in (72, 206, 250): m.ball('bed', polar(2.36, F + rad(d), .34), .10, LIGHT, seg=6, rings=4, glow=2.5)

# ---- eggs
SH, SH2 = '#ff7f4f', '#ffd093'
def blots(b, c, r, n, seed, z=(.1, .8)):
    q = random.Random(seed); s = q.random() * 7
    for i in range(n):
        a = s + i * 2.4; e = q.uniform(*z); d = (cos(a), sin(a), e); m.spot(b, c, r, d, (.15 if i % 3 else .19) * r[0] / .55, LIGHT if i % 3 == 0 else CORAL, glow=2.5 if i % 3 == 0 else 0)
for i, (x, y, r, h) in enumerate(EG[1:], 1):
    c = (x, y, .22 + h * .62); m.ball(f'e{i}', c, (r, r, h * .72), SH, seg=10, rings=7, color2=SH2, shade=.05); blots(f'e{i}', c, (r, r, h * .72), 5, i)
x, y, r, h = EG[0]; c = Vector((x, y, .80)); R = (.68, .68, .80); n = 12
ell = lambda k, j, s=1.0: c + Vector((R[0] * s * sin(k) * cos(2 * pi * j / n), R[1] * s * sin(k) * sin(2 * pi * j / n), -R[2] * s * cos(k)))
zig = lambda k: [ell(k + (.10 if j % 2 else -.10), j) for j in range(n)]
m.rings('e0', [[ell(k, j) for j in range(n)] for k in (.35, .8, 1.3)] + [zig(1.95)] + [[p.lerp(c, .16) for p in zig(1.95)], [ell(1.2, j, .7) for j in range(n)]], SH, top=True, color2=SH2, shade=.05)
m.rings('cap', [zig(1.95), [ell(2.4, j) for j in range(n)], [ell(2.85, j) for j in range(n)]], '#ffbd80', top=True, color2=SH2, shade=.03)
m.rings('cap', [[p.lerp(c, .1) for p in zig(1.95)], [ell(2.5, j, .85) for j in range(n)]], CORAL, top=True, flip=True)
for d, s, g in (((.5, -.8, .15), .17, 1), ((-.75, -.6, -.1), .2, 0), ((-.1, -1, -.35), .14, 0), ((.95, .1, .1), .16, 0), ((-.9, .5, .2), .15, 1), ((.3, .9, .1), .2, 0)): m.spot('e0', c, R, d, s, LIGHT if g else CORAL, glow=2.5 if g else 0)
for d, s, g in (((.35, -.5, 1.1), .16, 0), ((-.45, -.2, 1.1), .13, 1), ((.1, .6, 1), .17, 0)): m.spot('cap', c, R, d, s, LIGHT if g else CORAL, glow=2.5 if g else 0)
# the one inside: two big eyes on stalks
m.ball('baby', (0, .12, .72), (.40, .36, .30), CORAL, seg=9, rings=6, color2='#ff9a84')
for s in (-1, 1):
    m.tube([(s * .15, .06, .85), (s * .21, 0, 1.14)], .08, CORAL, 'baby', seg=5)
    m.ball('baby', (s * .21, -.02, 1.20), .19, '#ffffff', seg=8, rings=6, shade=.02); m.ball('baby', (s * .20, -.17, 1.22), (.10, .05, .12), '#1d1230', seg=6, rings=4)

# ---- clips
def calm(t, n=1, k=1.0):
    p = {'water': move(0, 0, .015 * k * wave(t, 0, n)), 'frill': size(1 + .012 * k * wave(t, .1, n), None, 1 + .10 * k * wave(t, .3, n))}
    for i, (d, h) in enumerate(CO): p[f'c{i}'] = lean(F + rad(d), 1.6 * k * wave(t, i * .15, n)) * size(1 + .012 * k * wave(t, i * .2, n))
    for i in range(5): s = .025 * k * wave(t, i * .21, n); p[f'e{i}'] = size(1 + s, None, 1 - s * 1.3) * ry(1.6 * k * wave(t, i * .3, n))
    return p
def work(t):
    p = calm(t, 2, 1.5); up = ramp(t, .12, .30) * (1 - ramp(t, .76, .92))
    p['cap'] = rx(62 * up + 4 * up * wave(t, 0, 6)); p['baby'] = move(0, -.10 * up, .60 * up) * rz(28 * up * sin(2 * pi * (t - .3) * 2.2) * bump(t, .3, .5, .76)) * size(.72 + .33 * up)
    p['e0'] = p['e0'] * ry(5 * wave(t, 0, 5) * bump(t, 0, .1, .24)) * size(1, None, 1 - .07 * bump(t, .74, .9, 1))
    for i in range(1, 5): p[f'e{i}'] = p[f'e{i}'] * ry(9 * wave(t, 0, 6) * bump((t + i * .23) % 1, .2, .4, .6)) * rx(5 * wave(t, .2, 4) * bump((t + i * .23) % 1, .2, .4, .6))
    return p
def build(t):
    k = pop(t, 0, .30, .06); g = {'bed': size(max(k, .02), None, ramp(t, .05, .4)), 'water': size(ramp(t, .02, .32), None, 1), 'frill': size(1, None, pop(t, .4, .6))}
    for i, (d, h) in enumerate(CO): a = .22 + .07 * abs(3 - i) if i != 3 else .22; a = .42 - .06 * abs(3 - i) + .02 * (i % 2); g[f'c{i}'] = grow(t, a, a + .32) * lean(F + rad(d), -25 * (1 - ramp(t, a, a + .32)))
    for i in range(5): a = .56 + .07 * ((i + 4) % 5); g[f'e{i}'] = grow(t, a, a + .16) * move(0, 0, -.3 * (1 - ramp(t, a, a + .16)))
    return merge(calm(0), g)
def death(t):
    g = {'water': move(0, 0, -.30 * ramp(t, .3, 1)) * size(1 - .25 * ramp(t, .4, 1), None, 1), 'frill': size(1 + .05 * ramp(t, .2, .8), None, 1 - .85 * ramp(t, .2, .8)) * move(0, 0, -.12 * ramp(t, .2, .8)), 'bed': size(1, None, 1 - .55 * ramp(t, .35, 1))}
    for i, (d, h) in enumerate(CO): a = .10 + .05 * ((i * 3) % 7); k = clamp((t - a) / .45) ** 2; g[f'c{i}'] = lean(F + rad(d + 9 * (i % 3 - 1)), (62 + 6 * (i % 3)) * k) * move(0, 0, -.22 * k) * size(1 - .42 * k)
    for i in range(5): a = .08 * i; s = bump(t, a, a + .12, a + .26); k = ramp(t, a + .10, a + .30); g[f'e{i}'] = size(1 + .18 * s - .12 * k, None, 1 + .15 * s - (.80, .93, .62, .92, .70)[i] * k) * ry((-14, 16, -18, 12, 20)[i] * k)
    k = ramp(t, .1, .35); g['cap'] = rx(50 * k) * move(0, .15 * k, 0); g['baby'] = size(1 - ramp(t, .1, .2)); return merge(calm(0), g)
m.clip('idle', 4.0, calm); m.clip('work', 3.0, work); m.clip('build', 3.0, build); m.clip('death', 1.5, death)
m.done()
