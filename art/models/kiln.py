import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

WHITE, GOLD, LEAD, CLEAR = '#f4f1ea', '#e8b64a', '#2b2e3c', '#cfe6ea'
RED, YEL, BLUE, ORA, GRN, VIO = '#ff4438', '#ffd23e', '#3f8cff', '#ff8a2a', '#3fe07a', '#b05cff'
def P(r, a, z=0.0): a = math.radians(a); return Vector((r * cos(a), r * sin(a), z))      # a = -90 is the front


class Glass(Model):       # thrifty shapes for buildings of glass: panes in lead, flat rings, curved shells. All bones hang on root.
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
    def slab(self, bone, pts, thick, color, **kw):
        """Flat plate from 3D points, counter-clockwise seen from outside."""
        pts = [Vector(p) for p in pts]; n = len(pts); nor = Vector((0, 0, 0))
        for a, b in zip(pts, pts[1:] + pts[:1]): nor += a.cross(b)
        o = nor.normalized() * thick / 2
        self.raw([p + o for p in pts] + [p - o for p in pts], [list(range(n)), list(range(2 * n - 1, n - 1, -1))] + [[i, n + i, n + (i + 1) % n, (i + 1) % n] for i in range(n)], bone, color, **kw)
    def pane(self, bone, pts, color, lead=.09, thick=.10, frame=LEAD, **kw):
        """Coloured glass in a frame of lead (or gold)."""
        pts = [Vector(p) for p in pts]; c = sum(pts, Vector()) / len(pts)
        self.slab(bone, pts, thick, frame, metal=frame != WHITE)
        self.slab(bone, [p + (c - p).normalized() * min(lead * 1.5, (c - p).length * .6) for p in pts], thick + .06, color, **kw)
    def beam(self, bone, path, side, sizes, color, **kw):
        """Beam with square edges along points: sizes are (width along side, depth) at each point."""
        path = [Vector(p) for p in path]; side = Vector(side); n = len(path); v = []
        for i, p in enumerate(path):
            u = (path[min(i + 1, n - 1)] - path[max(i - 1, 0)]).normalized().cross(side); w, d = sizes[i]
            v += [p - side * w / 2 - u * d / 2, p + side * w / 2 - u * d / 2, p + side * w / 2 + u * d / 2, p - side * w / 2 + u * d / 2]
        f = [[3, 2, 1, 0], [n * 4 - 4, n * 4 - 3, n * 4 - 2, n * 4 - 1]] + [[i * 4 + k, i * 4 + (k + 1) % 4, i * 4 + 4 + (k + 1) % 4, i * 4 + 4 + k] for i in range(n - 1) for k in range(4)]
        self.raw(v, f, bone, color, **kw)
    def band(self, bone, at, r0, r1, h, color, a0=0, a1=360, n=16, rot=None, **kw):
        """Flat ring or a piece of one: from radius r0 to r1, h high."""
        q = rot.q if rot else Quaternion(); at = Vector(at); full = a1 - a0 >= 360; m = n if full else n + 1; v = []
        for i in range(m):
            a = a0 + (a1 - a0) * i / n
            v += [at + q @ P(r, a, z) for r, z in ((r0, -h / 2), (r1, -h / 2), (r1, h / 2), (r0, h / 2))]
        f = [[i * 4 + k, (i + 1) % m * 4 + k, (i + 1) % m * 4 + (k + 1) % 4, i * 4 + (k + 1) % 4] for i in range(n) for k in range(4)]
        if not full: f += [[0, 1, 2, 3], [m * 4 - 1, m * 4 - 2, m * 4 - 3, m * 4 - 4]]
        self.raw(v, f, bone, color, **kw)
    def shell(self, bone, a0, a1, profile, thick, color, cols=2, at=(0, 0, 0), **kw):
        """Piece of a turned shape between two angles, profile of (radius, height) from low to high."""
        at = Vector(at); n = len(profile); m = cols + 1; v = []
        for d in (0, thick): v += [at + P(max(r - d, .02), a0 + (a1 - a0) * j / cols, z) for r, z in profile for j in range(m)]
        o = n * m; f = []
        for i in range(n - 1):
            for j in range(cols):
                a, b, c, d = i * m + j, i * m + j + 1, (i + 1) * m + j + 1, (i + 1) * m + j
                f += [[a, b, c, d], [o + d, o + c, o + b, o + a]]
            a, d = i * m, (i + 1) * m; f.append([a, d, o + d, o + a]); a += cols; d += cols; f.append([d, a, o + a, o + d])
        for j in range(cols):
            f.append([j + 1, j, o + j, o + j + 1]); a = (n - 1) * m + j; f.append([a, a + 1, o + a + 1, o + a])
        self.raw(v, f, bone, color, **kw)

    # ---- clips every glass building has
    def ground(self, pose):
        """Lifts every piece that would sink into the ground."""
        if not hasattr(self, 'mine'):
            self.mine = {b: [] for b in self.order}
            for v, w in zip(self.v, self.w): self.mine[next(iter(w))].append(v - self.bones[next(iter(w))][0])
        for b, p in pose.items():
            if self.mine[b] and p.s.x > .05:
                low = self.bones[b][0].z + p.loc.z + min((p.q @ Vector((v.x * p.s.x, v.y * p.s.y, v.z * p.s.z))).z for v in self.mine[b])
                if low < .01: p.loc = p.loc + Vector((0, 0, .01 - low))
        return pose
    def assemble(self, t, end, order, r=2.4, last=.97, base=()):
        """build: shards circle round the place and join from below upwards. base: grow where they stand. order: bones, or lists of bones that come together."""
        out = {b: Pose(p.q, p.loc, p.s) for b, p in end.items()}; n = len(order); step = (last - .46) / max(n - 1, 1); i = 0
        for g, bs in enumerate(order):
            for b in ([bs] if isinstance(bs, str) else bs):
                i += 1; k = ramp(t, .12 + g * step, .12 + g * step + .34); h = self.bones[b][0]; e = end.get(b, Pose()); home = h + e.loc
                if k >= 1: continue
                a1 = math.degrees(math.atan2(home.y, home.x)) if home.xy.length > .1 else i * 137.5
                a0 = a1 - 150 - 160 * t * (1 - k); r1 = home.xy.length; hov = .45 + .5 * ((i * .618) % 1) + .12 * wave(t, i * .3, 3)
                at = P(lerp(r * (.72 + .28 * ((i * .37) % 1)), r1, k), lerp(a0, a1, k), lerp(hov, home.z, k) + .9 * sin(pi * k))
                s = lerp(.3, 1, smooth(k * 1.15)); w = 1 - k
                p = rx(70 * w) * ry(130 * w * (1 if i % 2 else -1)) * Pose(e.q, at - h, e.s * s); out[b] = p
        for b in base: s = lerp(.35, 1, ramp(t, 0, .26)); out[b] = end.get(b, Pose()) * size(s)
        return self.ground(out)
    def shatter(self, t, secs, start, falls, gone=()):
        """death. falls: bone -> (delay, outward metres, tilt degrees outward, turn). gone: lights that go out."""
        out = {b: Pose(p.q, p.loc, p.s) for b, p in start.items()}
        for b, (d, away, tilt, turn) in falls.items():
            h = self.bones[b][0]; e = start.get(b, Pose()); T = max(0, (t - d) * secs); u = h.xy.normalized() if h.xy.length > .05 else Vector((.3, -1)).normalized()
            k = clamp((t - d) / .42); axis = Vector((-u.y, u.x, 0))       # the top falls outwards
            out[b] = Pose(Quaternion(axis, math.radians(tilt * k * k)) @ Quaternion((0, 0, 1), math.radians(turn * k)) @ e.q, e.loc + Vector((u.x, u.y, 0)) * away * k + Vector((0, 0, -4.6 * T * T)), e.s)
        for b, (d0, d1) in dict(gone).items(): out[b] = out.get(b, start.get(b, Pose())) * size(1 - ramp(t, d0, d1))
        return self.ground(out)


m = Glass('kiln', 'Kiln', height=4.8, side='vit', about='Glass oven with three coloured doors: Flint, Glint and Gloss step out of the fire.')
HOT = '#ffb054'
m.bone('root', (0, 0, 0), (0, 0, .3))
m.bone('exit', (0, -3.2, 0), (0, -3.2, .3), 'root')
m.bone('lamp', (0, -.2, 4.4), (0, -.2, 4.7), 'root')
m.bone('base', (0, 0, 0), (0, 0, .3), 'root')
m.bone('core', (0, 0, .3), (0, 0, 1.2), 'root')
PET = [30, 90, 150, -30, -90, -150]
for i, a in enumerate(PET): m.bone(f'petal{i}', P(1.55, a, .3), P(1.75, a, 1.4), 'root')
DOORS = [('red', -150, RED), ('yel', -90, YEL), ('blu', -30, BLUE)]
for n, a, c in DOORS:
    m.bone(n, P(1.9, a, .2), P(1.9, a, 1.6), 'root'); m.bone(n + '_leaf', P(2.5, a, 2.0), P(2.5, a, .6), 'root')
m.bone('pipe', (0, .05, 4.15), (.7, 1.2, 5.4), 'root')
m.bone('halo', (0, 0, 3.05), (0, 0, 3.35), 'root')
m.bone('drop', (0, 0, 3.95), (0, 0, 4.5), 'root')

# ---- plinth, fire inside, shell of six porcelain petals with the fire showing between them
m.lathe('base', (0, 0, 0), [(2.85, 0), (2.85, .12), (2.1, .16), (1.95, .28)], WHITE, seg=12)
m.band('base', (0, 0, .10), 2.72, 2.92, .16, GOLD, n=12, metal=True)
for a0, a1 in ((-129, -111), (-69, -51), (-8, 16), (164, 188)): m.band('base', (0, 0, .15), 2.12, 2.62, .12, TEAM, a0=a0, a1=a1, n=2)
m.lathe('core', (0, 0, 0), [(1.45, .28), (1.60, 1.3), (1.30, 2.2), (.72, 2.95)], '#ff7a24', seg=12, glow=2)
prof = [(1.62, .28), (1.78, 1.25), (1.46, 2.25), (.80, 3.02)]
for i, a in enumerate(PET):
    m.shell(f'petal{i}', a - 26, a + 26, [(r - .05, z) for r, z in prof], .06, LEAD, cols=2, metal=True)
    m.shell(f'petal{i}', a - 22, a + 22, [(r + .04, z + .03) for r, z in prof], .10, WHITE, cols=2)
# ---- three chapels, each with a roof and a door of its own glass
def chapel(b, a, c):
    f = P(1, a); s = Vector((-f.y, f.x, 0)); up = Vector((0, 0, 1)); at = lambda x, y, z: f * y + s * x + up * z
    arch = [(-.66, .1), (-.66, 1.25), (0, 2.30), (.66, 1.25), (.66, .1)]
    for (x0, z0), (x1, z1), glass in zip(arch, arch[1:], (0, 1, 1, 0)):
        q = [at(x1, 2.40, z1), at(x0, 2.40, z0), at(x0, 1.15, z0), at(x1, 1.15, z1)][::-1]
        if glass: m.pane(b, q, c, lead=.09, thick=.10, glow=1.2)
        else: m.slab(b, q, .12, WHITE)
    m.slab(b, [at(x, 2.34, z) for x, z in arch][::-1], .06, '#fff0c4', glow=3)
    big = [(-.78, .0), (-.78, 1.32), (-.52, 1.98), (0, 2.5), (.52, 1.98), (.78, 1.32), (.78, .0)]
    n = len(big); v = [at(x, y, z) for y in (2.36, 2.56) for l in (big, [(x * .72, z * .86) for x, z in big]) for x, z in l]
    fs = []
    for i in range(n - 1): fs += [[14 + i + 1, 14 + i, 21 + i, 21 + i + 1], [i + 1, i, 14 + i, 14 + i + 1], [7 + i, 7 + i + 1, 21 + i + 1, 21 + i]]
    m.raw(v, [f[::-1] for f in fs], b, GOLD, metal=True)
    m.box(b, at(0, 2.44, .1), (1.0, .56, .2), WHITE, rot=rz(a + 90))
    leaf = [(-.56, .2), (-.56, 1.12), (-.36, 1.70), (0, 2.13), (.36, 1.70), (.56, 1.12), (.56, .2)]
    m.pane(b + '_leaf', [at(x, 2.45, z) for x, z in leaf][::-1], c, lead=.06, thick=.08, glow=1.2)
for n, a, c in DOORS: chapel(n, a, c)
# ---- crown, halo in the player's colour, the gather of molten glass
m.lathe('halo', (0, 0, 2.92), [(.92, 0), (.98, .16), (.72, .24)], GOLD, seg=12, metal=True)
for i in range(6): m.spike('halo', P(.88, 60 * i, 3.05), P(1.0, 60 * i, 3.62), .13, GOLD, seg=4, metal=True)
m.lathe('core', (0, 0, 3.1), [(.70, .0), (.62, .09)], '#ffe08a', seg=10, glow=4)
for i in range(6):                                             # a cape of six leaves: no flat ring, other houses have those
    a = 60 * i; m.shell('halo', a - 27, a + 27, [(1.68, 2.56), (1.30, 2.92), (.84, 3.16)], .08, TEAM, cols=2)
    m.band('halo', (0, 0, 2.54), 1.60, 1.74, .11, GOLD, a0=a - 27, a1=a + 27, n=2, metal=True)
m.ball('drop', (0, 0, 3.95), (.50, .50, .56), '#ff9a3c', seg=10, rings=7, glow=2.5)
m.tube([(0, .05, 4.15), (.28, .55, 4.72), (.66, 1.24, 5.5)], [.13, .09, .09], GOLD, 'pipe', seg=6, metal=True)
m.tube([(.26, .52, 4.68), (.36, .70, 4.88)], [.16, .16], WHITE, 'pipe', seg=6)
m.tube([(.62, 1.17, 5.42), (.74, 1.38, 5.66)], [.15, .11], WHITE, 'pipe', seg=6)

# ---- clips
def idle(t):
    w = wave(t); p = {'halo': rz(0) * rx(3 * wave(t, .25)) * ry(3 * w) * move(0, 0, .06 * w), 'drop': move(0, 0, .10 * wave(t, .2)) * size(1 + .04 * w, 1 + .04 * w, 1 - .05 * w)}
    p['pipe'] = move(0, 0, .10 * wave(t, .2)) * rz(4 * w)
    for i, a in enumerate(PET): p[f'petal{i}'] = move(*(P(.03 * (1 + wave(t, i / 6)), a)))
    return p
def work(t):
    b = wave(t, -.25) * .5 + .5; p = idle(0)
    p['halo'] = rz(360 * t) * move(0, 0, .15 * b)
    p['drop'] = move(0, 0, .15 + .55 * b) * size(1 + .55 * b, 1 + .55 * b, 1 + .3 * wave(t, 0, 2) + .3 * b)
    p['pipe'] = move(0, 0, .15 + .95 * b) * rz(14 * wave(t)) * rx(-10 * b)
    for i, a in enumerate(PET): p[f'petal{i}'] = move(*P(.06 + .16 * b, a)) * Pose(Quaternion((-sin(math.radians(a)), cos(math.radians(a)), 0), math.radians(5 * b)))
    p['core'] = size(1 + .05 * b, 1 + .05 * b, 1 + .03 * b)
    for i, (n, a, c) in enumerate(DOORS):
        k = bump((t + 1 - i / 3) % 1, .02, .2, .42); p[n + '_leaf'] = size(1, 1, 1 - .85 * k)
    return p
ORDER = ['petal1', ['petal0', 'petal2'], ['petal3', 'petal4', 'petal5'], ['red', 'blu'], 'yel', ['red_leaf', 'blu_leaf', 'yel_leaf'], 'halo', ['drop', 'pipe']]
FALL = dict(drop=(0, .5, 0, 0), halo=(.10, .5, 14, 40), pipe=(.04, .3, 60, 30), red=(.22, -1.3, 80, 14), blu=(.28, -1.2, 80, -16), yel=(.18, -1.0, 88, 6),
            red_leaf=(.05, -.1, 89, 20), blu_leaf=(.1, -.2, 89, -25), yel_leaf=(.02, .1, 89, 30))
for i in range(6): FALL[f'petal{i}'] = (.10 + .04 * ((i * 5) % 6), -1.35 + .15 * (i % 3), 82 + 3 * i, 12 * (-1) ** i) if i % 2 else (.14 + .02 * i, .2, -70 - 4 * i, 10)
FALL['petal1'] = (.12, .5, -76, 24)          # the rear leaf falls in, too: outside it stood up like a spire
def death(t):
    p = m.shatter(t, 1.5, idle(0), FALL, {'drop': (.25, .6)}); k = ramp(t, .15, .8); p['core'] = size(1 + .15 * k, 1 + .15 * k, 1 - .93 * k); return m.ground(p)
m.clip('idle', 3.0, idle)
m.clip('work', 2.4, work)
m.clip('build', 3.0, lambda t: m.assemble(t, idle(0), ORDER, base=('base', 'core')))
m.clip('death', 1.5, death)
m.done()
