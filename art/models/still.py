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


m = Glass('still', 'Still', height=4.4, side='vit', about='A glass coil over a vent: Glow rises, cools and drips into the flask.')
C = Vector((-.22, .25, 0)); F = Vector((1.13, -1.1, .95)); GAS = '#5dffa0'
m.bone('root', (0, 0, 0), (0, 0, .3))
m.bone('exit', (0, -2.2, 0), (0, -2.2, .3), 'root')
m.bone('lamp', (0, 0, 3.9), (0, 0, 4.2), 'root')
m.bone('vent', C + Vector((0, 0, .05)), C + Vector((0, 0, .4)), 'root')
m.bone('gas', C + Vector((0, 0, .35)), C + Vector((0, 0, .9)), 'root')
m.bone('hood', C + Vector((0, 0, .9)), C + Vector((0, 0, 1.3)), 'root')
for i in range(3): m.bone(f'leg{i}', C + P(1.1, 75 + 120 * i, .8), C + P(1.1, 75 + 120 * i, 1.4), 'root')
m.bone('halo', C + Vector((0, 0, 3.42)), C + Vector((0, 0, 3.7)), 'root')
for i in range(3): m.bone(f'coil{i}', C + Vector((0, 0, 1.6 + .6 * i)), C + Vector((0, 0, 2.0 + .6 * i)), 'root')
m.bone('neck', (.85, -.82, 3.0), (1.1, -1.07, 2.6), 'root')
m.bone('flask', F, F + Vector((0, 0, .5)), 'root')
m.bone('juice', F + Vector((0, 0, -.4)), F, 'root')
for i in range(4): m.bone(f'bead{i}', C + Vector((0, 0, 1.6)), C + Vector((0, 0, 1.8)), 'root')

# ---- way of the gas: up the coil, which grows wider, out over the edge and down into the flask
TURNS, N = 3.0, 39
helix = [C + P(lerp(.50, 1.06, (k / N) ** .8), -45 + 360 * TURNS * k / N, lerp(1.35, 3.15, k / N)) for k in range(N + 1)]
top = [helix[-1], Vector((.80, -.77, 3.18)), Vector((1.05, -1.02, 2.95)), F + Vector((0, 0, 1.5)), F + Vector((0, 0, .60))]
way = helix + top[1:]; far = [0.0]
for a, b in zip(way, way[1:]): far.append(far[-1] + (b - a).length)
def along(k):
    d = k * far[-1]
    for a, b, x, y in zip(way, way[1:], far, far[1:]):
        if d <= y: return a.lerp(b, (d - x) / (y - x))
    return way[-1]

# ---- shapes
m.lathe('vent', (0, 0, 0), [(1.86, 0), (1.86, .12), (1.74, .18)], WHITE, seg=10)            # a round stage in the player's colour, so that the coil stands free
m.band('vent', (0, 0, .15), 1.22, 1.62, .12, TEAM, n=15)
m.band('vent', (0, 0, .10), 1.76, 1.90, .16, GOLD, n=10, metal=True)
m.lathe('vent', C, [(1.10, .1), (.88, .24), (.62, .38), (.45, .38)], '#4a4d60', seg=9, jitter=.05)
for i in range(3): m.spike('vent', C + P(.85, 30 + 120 * i, .05), C + P(1.12, 30 + 120 * i, .62), .22, WHITE, seg=5)
m.lathe('gas', C, [(.50, .30), (.36, .6), (.20, 1.0), (.17, 1.5), (.24, 2.9), (.36, 3.3), (.24, 3.7), (.03, 4.15)], GAS, seg=8, glow=2)
m.lathe('hood', C, [(.86, .80), (.90, .90), (.56, 1.12), (.34, 1.42), (.30, 1.42)], WHITE, seg=10)
m.band('hood', C + Vector((0, 0, .87)), .82, .98, .15, GOLD, n=10, metal=True)
for i in range(3):
    a = 75 + 120 * i; m.tube([C + P(1.36, a, 0), C + P(1.08, a, .75), C + P(1.10, a, 1.6), C + P(1.32, a, 3.40)], [.14, .10, .08, .10], GOLD, f'leg{i}', seg=5, metal=True)
for i in range(3):                                             # three short arcs hold the legs; a closed ring would hide the coil
    a = 75 + 120 * i; m.band('halo', C + Vector((0, 0, 3.42)), 1.24, 1.50, .14, TEAM, a0=a - 24, a1=a + 24, n=4)
    m.band('halo', C + Vector((0, 0, 3.42)), 1.48, 1.56, .20, GOLD, a0=a - 26, a1=a + 26, n=4, metal=True)
for i in range(3): m.tube(helix[i * 13:i * 13 + 14], .185, '#7df0b4', f'coil{i}', seg=5, color2='#c8ffe2')
m.tube(top, [.19, .20, .19, .16, .14], '#9df5c4', 'neck', seg=6)
m.tube([Vector((.72, -.69, 3.17)), Vector((.90, -.87, 3.14))], .26, GOLD, 'neck', seg=6, metal=True)
m.lathe('flask', F, [(.22, .38), (.17, .72), (.28, .80)], WHITE, seg=8)
m.band('flask', F + Vector((0, 0, .04)), .48, .60, .13, GOLD, n=10, metal=True)
m.ball('juice', F, .54, '#2fdc78', seg=10, rings=7, glow=2)
m.lathe('flask', F, [(.46, -.95), (.40, -.75), (.22, -.6), (.38, -.36)], WHITE, seg=8)
for i in range(4): m.ball(f'bead{i}', C + Vector((0, 0, 1.6)), .22, '#d8ffe6', seg=7, rings=5, glow=4)

# ---- clips
def flow(t, n, big):
    p = {}
    for i in range(4):
        k = (i / 4 + n * t / 4) % 1; s = big * clamp(min(k, 1 - k) * 9); p[f'bead{i}'] = Pose(loc=along(k) - m.bones[f'bead{i}'][0], s=(max(s, .001),) * 3)
    return p
def idle(t):
    p = flow(t, 1, .9); w = wave(t)
    p['gas'] = rz(45 * t) * size(1 + .06 * w, 1 + .06 * w, 1 + .08 * wave(t, .3)); p['halo'] = rx(3 * w) * ry(3 * wave(t, .25)); p['juice'] = size(1 + .02 * w)
    return p
def work(t):
    p = flow(t, 2, 1.3); w = wave(t, 0, 2)
    p['gas'] = rz(90 * t) * size(1.2 + .18 * w, 1.2 + .18 * w, 1.06 + .06 * w); p['halo'] = rx(9 * wave(t)) * ry(9 * wave(t, .25)) * move(0, 0, .08)
    p['juice'] = size(1.05 + .07 * w, 1.05 + .07 * w, 1.05 - .05 * w)
    for i in range(3): s = 1 + .07 * wave(t, -i / 5, 2); p[f'coil{i}'] = size(s, s, 1)
    return p
ORDER = [['leg0', 'leg1', 'leg2'], 'hood', 'coil0', 'coil1', 'coil2', ['flask', 'juice'], 'neck', 'halo', ['bead0', 'bead1', 'bead2', 'bead3']]
FALL = dict(neck=(0, .1, 80, 60), halo=(.03, .3, 8, 20), coil2=(.10, .3, 22, 40), coil1=(.16, .3, 14, -30), coil0=(.22, .2, 30, 20), hood=(.30, .3, 50, 0), flask=(.15, -.3, 80, 20),
            leg0=(.16, .1, -94, 0), leg1=(.24, .0, -84, 8), leg2=(.12, .2, -90, -10))
def death(t):
    p = m.shatter(t, 1.5, idle(0), FALL, {f'bead{i}': (0, .1) for i in range(4)}); k = ramp(t, .2, .8)
    p['juice'] = move(0, 0, -.5 * k) * size(1 + .3 * k, 1 + .3 * k, 1 - .92 * k); p['gas'] = size(1 - .2 * k, 1 - .2 * k, 1 - .88 * k); return p
m.clip('idle', 3.0, idle)
m.clip('work', 1.8, work)
m.clip('build', 3.0, lambda t: m.assemble(t, idle(0), ORDER, r=1.5, base=('vent', 'gas')))
m.clip('death', 1.5, death)
m.done()
