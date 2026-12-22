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


m = Glass('crucible', 'Crucible', height=4.8, side='vit', about='Three streams of coloured glass meet in one bowl: shards may fuse in pairs.')
m.bone('root', (0, 0, 0), (0, 0, .3))
m.bone('exit', (0, -3.2, 0), (0, -3.2, .3), 'root')
m.bone('lamp', (0, 0, 3.4), (0, 0, 3.7), 'root')
m.bone('foot', (0, 0, 0), (0, 0, .3), 'root')
for i in range(3): m.bone(f'bowl{i}', P(.9, -90 + 120 * i, .4), P(1.5, -90 + 120 * i, 1.0), 'root')
m.bone('pool', (0, 0, 1.12), (0, 0, 1.4), 'root')
m.bone('halo', (0, 0, .75), (0, 0, 1.0), 'root')
m.bone('star', (0, 0, 2.7), (0, 0, 3.1), 'root')
ARMS = [('yel', 90, YEL), ('red', -150, RED), ('blu', -30, BLUE)]
for n, a, c in ARMS:
    m.bone(n + '_leg', P(2.45, a, .1), P(2.4, a, 1.8), 'root')
    m.bone(n + '_jar', P(1.95, a, 3.2), P(1.2, a, 3.1), 'root')
    m.bone(n + '_run', P(.95, a, 2.75), P(.75, a, 1.2), 'root')

# ---- bowl and pool: a colour wheel, pairs mix between the streams, white in the middle
m.lathe('foot', (0, 0, 0), [(1.25, 0), (1.15, .18), (.70, .40), (.60, .60)], WHITE, seg=12)
m.band('foot', (0, 0, .10), 1.18, 1.34, .16, GOLD, n=12, metal=True)
for i in range(3):
    a = -90 + 120 * i; m.shell(f'bowl{i}', a - 58, a + 58, [(.62, .42), (1.30, .74), (1.66, 1.18)], .10, WHITE, cols=4)
    m.band(f'bowl{i}', (0, 0, 1.20), 1.48, 1.76, .18, GOLD, a0=a - 58, a1=a + 58, n=4, metal=True)
WHEEL = [(-30, BLUE), (30, GRN), (90, YEL), (150, ORA), (210, RED), (270, VIO)]
for a, c in WHEEL:
    v, f = [], []
    for i, (r, z) in enumerate(((.40, 1.32), (.92, 1.22), (1.44, 1.16))):
        for j in range(3): v.append(P(r, a - 28.5 + 28.5 * j - 34 * (1 - r / 1.4), z))
    for i in range(2):
        for j in range(2): f.append([i * 3 + j, (i + 1) * 3 + j, (i + 1) * 3 + j + 1, i * 3 + j + 1])
    m.raw(v, f, 'pool', c, glow=2)
m.ball('pool', (0, 0, 1.26), (.46, .46, .24), '#fff6e0', seg=10, rings=5, glow=4)
# ---- arcs in the player's colour between the legs
for a in (-90, 30, 150):
    m.band('halo', (0, 0, .75), 1.82, 2.28, .12, TEAM, a0=a - 40, a1=a + 40, n=6)
    m.band('halo', (0, 0, .75), 2.24, 2.36, .20, GOLD, a0=a - 42, a1=a + 42, n=6, metal=True)
# ---- three pourers
for n, a, c in ARMS:
    leg, jar, run = n + '_leg', n + '_jar', n + '_run'
    sd = P(1, a + 90)
    m.beam(leg, [P(2.36, a, 0), P(2.42, a, .9), P(2.40, a, 1.8), P(2.24, a, 2.5), P(1.98, a, 2.95)], sd, [(.50, .56), (.42, .40), (.38, .34), (.40, .32), (.52, .30)], WHITE)
    m.beam(leg, [P(2.62, a, .35), P(2.62, a, .9), P(2.57, a, 1.8), P(2.40, a, 2.52)], sd, [(.26, .10), (.26, .10), (.24, .10), (.24, .10)], c)
    m.beam(leg, [P(2.36, a, 0), P(2.37, a, .26)], sd, [(.66, .64), (.60, .60)], GOLD, metal=True)
    m.tube([P(2.62, a, 3.72), P(2.45, a, 3.62), P(2.1, a, 3.42), P(1.72, a, 3.22), P(1.38, a, 3.04), P(1.18, a, 2.95)], [.30, .55, .68, .60, .34, .24], c, jar, seg=8)
    m.tube([P(1.22, a, 2.97), P(.98, a, 2.84)], [.27, .36], GOLD, jar, seg=8, metal=True)
    m.tube([P(2.70, a, 3.77), P(2.40, a, 3.60)], [.30, .57], WHITE, jar, seg=8)
    ax = Vector((P(1, a).x, P(1, a).y, .52)).normalized(); sd = P(1, a + 90); up = sd.cross(ax)
    if up.z < 0: up = -up
    mid = [(P(2.45, a, 3.62), .55), (P(2.1, a, 3.42), .68), (P(1.72, a, 3.22), .60), (P(1.38, a, 3.04), .34)]
    for d in (up, sd, -sd, -up): m.tube([c0 + d * (r0 + .0) for c0, r0 in mid], .055, LEAD, jar, seg=3, metal=True)
    m.tube([P(2.17, a, 3.46), P(2.02, a, 3.38)], [.74, .74], GOLD, jar, seg=8, metal=True)
    m.tube([P(1.05, a, 2.88), P(.86, a, 2.66), P(.76, a, 2.1), P(.72, a, 1.2)], [.20, .20, .17, .22], c, run, seg=6, glow=2)
m.lathe('star', (0, 0, 2.7), [(.02, -.55), (.30, 0), (.02, .55)], '#fff6e0', seg=6, glow=4)

# ---- clips
def idle(t):
    p = {'pool': rz(360 * t), 'halo': move(0, 0, .06 * wave(t)), 'star': rz(120 * t) * move(0, 0, .10 * wave(t, .25))}
    for i, (n, a, c) in enumerate(ARMS): p[n + '_run'] = size(.55 + .06 * wave(t, i / 3, 2), .55 + .06 * wave(t, i / 3, 2), 1); p[n + '_jar'] = move(0, 0, .04 * wave(t, i / 3))
    return p
def work(t):
    p = {'pool': rz(720 * t) * size(1, 1, 1.0) * move(0, 0, .05 * (1 + wave(t, 0, 3))), 'halo': rz(120 * t) * move(0, 0, .1 * (1 + wave(t))), 'star': rz(240 * t) * move(0, 0, .25 * wave(t)) * size(1.3 + .3 * wave(t, 0, 2))}
    for i, (n, a, c) in enumerate(ARMS):
        k = .5 + .5 * wave(t, i / 3); ax = Vector((-sin(math.radians(a)), cos(math.radians(a)), 0))
        p[n + '_jar'] = Pose(Quaternion(ax, math.radians(-12 * k))) * move(0, 0, .12 * k); p[n + '_run'] = size(.75 + .75 * k, .75 + .75 * k, 1)
    return p
ORDER = [['bowl0', 'bowl1', 'bowl2'], 'pool', 'yel_leg', ['red_leg', 'blu_leg'], 'halo', 'yel_jar', ['red_jar', 'blu_jar'], ['yel_run', 'red_run', 'blu_run'], 'star']
FALL = dict(star=(0, .4, 90, 60), halo=(.05, .2, 8, 30), bowl0=(.30, .75, 58, 14), bowl1=(.36, 1.0, 74, -25), bowl2=(.40, .9, -38, 20))
for i, n in enumerate(('yel', 'red', 'blu')): FALL[n + '_jar'] = (.06 + .1 * i, (.55, 1.0, -.9)[i], (70, 100, -60)[i], (50, -70, 40)[i]); FALL[n + '_leg'] = (.18 + .1 * i, (-.1, .1, .2)[i], (-78, 86, 84)[i], (0, 24, -30)[i])
def death(t):
    p = m.shatter(t, 1.5, idle(0), FALL, {n + '_run': (0, .15) for n in ('yel', 'red', 'blu')}); k = ramp(t, .25, .8)
    p['pool'] = rz(60 * t) * move(.05 * k, -.15 * k, -.50 * k) * size(1 - .25 * k, 1 - .3 * k, 1 - .6 * k); return p
m.clip('idle', 6.0, idle)
m.clip('work', 3.0, work)
m.clip('build', 3.0, lambda t: m.assemble(t, idle(0), ORDER, base=('foot',)))
m.clip('death', 1.5, death)
m.done()
