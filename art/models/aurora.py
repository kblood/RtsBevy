"""Aurora: white giant made of all three colours. A tall porcelain bell, a star for a head, six wings that take her white
light apart into six colours, and between her hands the crystal from which the beam comes. Her feet are far too small."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

PORC, CREAM, GOLD, LEAD, WHITE = '#f4f1ea', '#d9d4cc', '#e8b64a', '#2b2e3c', '#fffdf4'
RED, ORANGE, YELLOW, GREEN, BLUE, VIOLET = '#ff4438', '#ff8a2a', '#ffd23e', '#3fe07a', '#3f8cff', '#b05cff'


class Glass(Model):      # thrifty shapes, glass panes in lead lines, and bodies that fall apart into and join up from shards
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
    def spike(self, bone, base, tip, r, color, seg=4, flat=1.0, **kw):
        a, b = Vector(base), Vector(tip); d = (b - a).normalized(); s = Vector((1, 0, 0)) if abs(d.x) < .9 else Vector((0, 1, 0)); s = (s - d * s.dot(d)).normalized(); u = d.cross(s)
        self.raw([a + s * r * cos(2 * pi * i / seg) + u * r * flat * sin(2 * pi * i / seg) for i in range(seg)] + [b], [[i, (i + 1) % seg, seg] for i in range(seg)] + [list(range(seg))[::-1]], bone, color, **kw)
    def gem(self, bone, a, b, r, color, k=.4, seg=4, flat=1.0, **kw):          # crystal pointed at both ends
        a, b = Vector(a), Vector(b); d = (b - a).normalized(); s = Vector((1, 0, 0)) if abs(d.x) < .9 else Vector((0, 1, 0)); s = (s - d * s.dot(d)).normalized(); u = d.cross(s); c = a.lerp(b, k)
        self.raw([a] + [c + s * r * cos(2 * pi * i / seg) + u * r * flat * sin(2 * pi * i / seg) for i in range(seg)] + [b],
                 [[0, 1 + (i + 1) % seg, 1 + i] for i in range(seg)] + [[1 + i, 1 + (i + 1) % seg, seg + 1] for i in range(seg)], bone, color, **kw)
    def ring(self, bone, at, R, r, color, rot=None, n=14, seg=4, a0=0, a1=360, flat=1.0, thin=.12, **kw):      # lies flat unless rot turns it
        q = rot.q if rot else Quaternion(); at = Vector(at); full = a1 - a0 >= 360; v, f = [], []
        for i in range(n if full else n + 1):
            a = math.radians(a0 + (a1 - a0) * i / n); rr = r if full else r * (thin + (1 - thin) * sin(pi * i / n))
            for j in range(seg):
                b = 2 * pi * j / seg; v.append(at + q @ Vector(((R + rr * cos(b)) * cos(a), (R + rr * cos(b)) * sin(a), rr * flat * sin(b))))
        for i in range(n):
            for j in range(seg): f.append([i * seg + j, (i + 1) % (n if full else n + 1) * seg + j, (i + 1) % (n if full else n + 1) * seg + (j + 1) % seg, i * seg + (j + 1) % seg])
        self.raw(v, f, bone, color, **kw)
    def slab(self, bone, pts, thick, color, **kw):
        """Flat polygon in space, `thick` through."""
        p = [Vector(a) for a in pts]; n = len(p); no = Vector()
        for a, b in zip(p, p[1:] + p[:1]): no += (a - p[0]).cross(b - p[0])
        no = no.normalized() * thick / 2
        self.raw([a + no for a in p] + [a - no for a in p], [list(range(n)), list(range(2 * n - 1, n - 1, -1))] + [[n + i, n + (i + 1) % n, (i + 1) % n, i] for i in range(n)], bone, color, **kw)
    def pane(self, bone, pts, color, edge=.05, thick=.08, frame=LEAD, mirror=False, **kw):
        """Glass in its lead: a frame around the points, and one thin sheet of glass inside it that both sides show."""
        p = [Vector(a) for a in pts]; n = len(p); inner = []; no = Vector()
        for i, a in enumerate(p):       # move every corner inwards by `edge` from both of its sides
            u, w = (p[i - 1] - a).normalized(), (p[(i + 1) % n] - a).normalized(); s = max(u.cross(w).length, .45)
            inner.append(a + (u + w) * edge / s); no += (a - p[0]).cross(p[(i + 1) % n] - p[0])
        no = no.normalized() * thick / 2; f = []
        for i in range(n):
            j = (i + 1) % n; f += [[i, j, n + j, n + i], [2 * n + j, 2 * n + i, 3 * n + i, 3 * n + j], [2 * n + i, 2 * n + j, j, i]]
        self.raw([a + no for a in p] + [a + no for a in inner] + [a - no for a in p] + [a - no for a in inner], f, bone, frame, metal=frame != LEAD, mirror=mirror)
        self.raw([a + no * .8 for a in inner] + [a - no * .8 for a in inner], [list(range(n)), list(range(2 * n - 1, n - 1, -1))], bone, color, mirror=mirror, **kw)

    # ---- shards
    def shards(self, base, pieces):
        """For each piece: middle, turned points around it, moved frame."""
        d = self.deltas(base); own = {}
        for b in self.order: own[b] = b if b in pieces else own.get(self.bones[b][2])
        pts = {b: [] for b in pieces}
        for v, w in zip(self.v, self.w):
            b = max(w, key=w.get)
            if b not in self.hidden and own[b]: pts[own[b]].append(d[b] @ v)
        out = {}
        for b, p in pts.items():
            c = sum(p, Vector()) / max(len(p), 1); out[b] = (c, [x - c for x in p], d[b])
        return out
    def frames(self, base, want):
        """Pose in which the bones of `want` have these moved frames; the others keep to their parents."""
        pose, d = dict(base), {}
        for b in self.order:
            h, _, par = self.bones[b]; up = d[par] if par else Matrix()
            if b in want:
                l = up.inverted() @ want[b]; loc, q, s = l.decompose(); pose[b] = Pose(q, (l @ h) - h, s)
            p = pose.get(b) or (Pose(s=(.001,) * 3) if b in self.hidden else Pose())
            d[b] = up @ Matrix.Translation(h + p.loc) @ p.q.to_matrix().to_4x4() @ Matrix.Diagonal((*p.s, 1)) @ Matrix.Translation(-h)
        return pose
    def shatter(self, base, pieces, seconds, start=.18, force=.75, lights=()):
        """A death clip: every piece jumps off, tumbles, lands on its flat side and slides a little. lights go out."""
        rng = random.Random(7); info = {}
        for b, (c, p, d) in self.shards(base, pieces).items():
            best = None
            for _ in range(60):
                q = Quaternion((rng.gauss(0, 1), rng.gauss(0, 1), rng.gauss(0, 1), rng.gauss(0, 1))).normalized(); z = [(q @ x).z for x in p]
                if best is None or max(z) - min(z) < best[0]: best = (max(z) - min(z), q)
            out = Vector((c.x + rng.uniform(-.2, .2), c.y + rng.uniform(-.2, .2), 0)); out = out.normalized() * force * rng.uniform(.5, 1.25)
            info[b] = (c, p, d, best[1], out, rng.uniform(.3, 1.1), start * seconds + .10 * (1 - clamp(c.z / self.height)))
        def fn(t):
            s = t * seconds; want = {}
            for b, (c, p, d, q1, out, up, t0) in info.items():
                u = max(s - t0, 0); lo1 = -min((q1 @ x).z for x in p) + .01; T = (up + math.sqrt(up * up + 19.6 * max(c.z - lo1, 0.0) + .001)) / 9.8
                q = Quaternion().slerp(q1, clamp(u / T)); lo = -min((q @ x).z for x in p) + .01
                z = c.z + up * u - 4.9 * u * u
                if u > T: z = lo1 + .07 * abs(sin(pi * (u - T) / .2)) * clamp(1 - (u - T) / .4)
                elif u > 0: z = max(z, min(lo, c.z + .02))
                k = 1 - (1 - clamp(u / (T + .35))) ** 2
                want[b] = Matrix.Translation(Vector((c.x + out.x * k, c.y + out.y * k, z))) @ q.to_matrix().to_4x4() @ Matrix.Translation(-c) @ d
            pose = self.frames(base, want); k = 1 - ramp(s, start * seconds, start * seconds + .3) + .35 * bump(t, start * .4, start, start * 1.4)
            for b in lights: pose[b] = pose.get(b, Pose()) * size(max(k, .01))
            return pose
        return fn
    def gather(self, base, pieces, lights=(), far=.9):
        """A spawn clip: shards rise in a turning ring and join from below upwards, then the lamp lights."""
        rng = random.Random(3); sh = self.shards(base, pieces); top = max(c.z for c, _, _ in sh.values()); info = {b: Quaternion((rng.gauss(0, 1), rng.gauss(0, 1), rng.gauss(0, 1), rng.gauss(0, 1))).normalized() for b in sh}
        def fn(t):
            want = {}
            for i, (b, (c, p, d)) in enumerate(sh.items()):
                o = .32 * c.z / top; k = ramp(t, o, o + .52); r = (1 - k); a = 2 * pi * i / len(sh) + 2.6 * r; s = lerp(.02, 1, ramp(t, -.12 + o * .3, o + .28))
                at = c * k + Vector((cos(a) * far, sin(a) * far, .15 + c.z * .5)) * r
                want[b] = Matrix.Translation(at) @ Quaternion().slerp(info[b], r).to_matrix().to_4x4() @ Matrix.Diagonal((s, s, s, 1)) @ Matrix.Translation(-c) @ d
            pose = self.frames(base, want) if t < 1 else dict(base)
            for b in lights: pose[b] = pose.get(b, Pose()) * size(max(ramp(t, .74, .9) + .5 * bump(t, .74, .87, 1), .01))
            return pose
        return fn


m = Glass('aurora', 'Aurora', height=5.0, side='vit', about='Red, yellow and blue in one: white. Her beam sweeps the whole field, and she conducts it like an orchestra.')
G, DEEP = 1.0, '#ff7612'      # orange a little deeper, so that it keeps apart from the yellow

# ---- bones (she floats, toes just above the ground)
m.bone('root', (0, 0, 0), (0, 0, .3))
m.bone('hips', (0, 0, 2.05), (0, 0, 2.4), 'root')
m.bone('chest', (0, 0, 2.35), (0, 0, 3.1), 'hips')
m.bone('head', (0, -.04, 3.38), (0, -.04, 3.8), 'chest'); m.bone('lamp', (0, -.06, 3.78), (0, -.06, 4.1), 'head')
m.bone('halo', (0, .26, 3.90), (0, .26, 4.1), 'head')
m.bones_lr('leg', (.17, 0, 1.3), (.15, -.05, .2), 'hips')
SK = []
for i in range(6):
    a = math.radians(-90 + 60 * i); e = Vector((cos(a), sin(a), 0)); m.bone(f'sk{i}', e * .30 + Vector((0, 0, 2.05)), e * .8 + Vector((0, 0, .7)), 'hips'); SK.append((f'sk{i}', a, e))
m.bones_lr('arm', (.56, 0, 3.12), (1.02, .02, 2.62), 'chest'); m.bones_lr('fore', (1.02, .02, 2.62), (.56, -1.02, 2.74), 'arm')
PR = Vector((0, -1.42, 2.95))
m.bone('prism', PR, PR + Vector((0, 0, .4)), 'chest'); m.bone('ray', PR, PR + Vector((0, -.5, 0)), 'chest', hidden=True)

# ---- wings: name, side, angle from up, lean back, turn of the blade, length, width, colour
WINGS = [('w0', 1, 25, 12, 0, 2.35, 1.35, YELLOW), ('w1', 1, 68, 24, 4, 2.85, 1.50, GREEN), ('w2', 1, 104, 30, 66, 2.35, 1.35, BLUE),
         ('w3', -1, 25, 12, 0, 2.35, 1.35, DEEP), ('w4', -1, 68, 24, 4, 2.85, 1.50, RED), ('w5', -1, 104, 30, 66, 2.35, 1.35, VIOLET)]
ROOT = {0: (.20, .42, 3.10), 1: (.30, .44, 2.86), 2: (.26, .42, 2.58)}
WD = {}
def wing(n, k, ang, lean, turn, L, W, color):
    a, l = math.radians(ang), math.radians(lean); r = ROOT[int(n[1]) % 3]; R = Vector((r[0] * k, r[1], r[2]))
    d = Vector((sin(a) * cos(l) * k, sin(l), cos(a) * cos(l))).normalized(); c = Vector((cos(a) * k, 0, -sin(a))); c = (c - d * c.dot(d)).normalized()
    c = Quaternion(d, math.radians(turn * k)) @ c; WD[n] = (d, k)       # the rear edge goes up and out: the blade shows its face to the sky
    P = lambda u, v: R + d * (u * L) + c * (v * W + .16 * W - .42 * W * sin(pi * min(u, 1) * .62))
    U = [.06, .30, .54, .78, 1.14]; T = [.52, .88, 1.02, .74]; B = [.16, .40, .70, .84]
    m.bone(n, R, P(.5, 0), 'chest'); m.bone(n + 't', P(.56, 0), P(1, 0), n)
    pale = {YELLOW: '#fff3b8', GREEN: '#c8ffd8', BLUE: '#c4e0ff', DEEP: '#ffd0a0', RED: '#ffc4b4', VIOLET: '#e6ccff'}[color]
    for i in range(4):
        b = n if i < 2 else n + 't'; pts = [P(U[i], 0), P(U[i + 1], 0), P(U[i + 1] + (.06 if i < 3 else -.10), T[i]), P(U[i] + .07, B[i])]
        m.pane(b, pts, pale if i == 0 else color, edge=.06, thick=.07, glow=0 if i == 0 else G)
    for i, b in ((0, n), (2, n + 't')):
        m.tube([P(U[i] - .03, -.03), P(U[i + 1], -.03), P(U[i + 2], -.03)], [.085, .075, .06] if i == 0 else [.06, .05, .02], GOLD, b, seg=4, metal=True)
for w in WINGS: wing(*w)
m.ring('chest', (0, .36, 2.86), .30, .09, GOLD, rot=rx(90), n=10, metal=True); m.gem('chest', (0, .30, 2.86), (0, .62, 2.86), .20, WHITE, seg=6, glow=2)

# ---- the bell: six porcelain panels, the front and back ones in the player's colour
for i, (b, a, e) in enumerate(SK):
    t = Vector((-e.y, e.x, 0)); q = lambda r, s, z: e * r + t * s + Vector((0, 0, z))
    pts = [q(1.04, 0, .42), q(.92, .52, .90), q(.27, .155, 2.10), q(.27, -.155, 2.10), q(.92, -.52, .90)]
    m.pane(b, pts, TEAM if i in (0, 3) else PORC, edge=.085, thick=.14, frame=GOLD)
m.lathe('hips', (0, 0, 0), [(.30, 1.2), (.24, 1.9), (.30, 2.10)], LEAD, seg=6)
m.ring('hips', (0, 0, 2.10), .33, .085, GOLD, n=10, metal=True)
m.gem('leg_l', (.17, 0, 1.25), (.14, -.04, .22), .14, PORC, k=.35, seg=5, mirror=True); m.gem('leg_l', (.15, .06, .38), (.13, -.24, .04), .11, GOLD, k=.35, seg=5, metal=True, mirror=True)
# ---- chest and head
m.tube([(0, 0, 2.08), (0, -.02, 2.55), (0, -.02, 2.98), (0, 0, 3.26), (0, 0, 3.42)], [(.26, .22), (.38, .28), (.56, .34), (.40, .26), (.14, .13)], '#c98f2e', 'chest', seg=8, color2=GOLD, metal=True)
m.gem('chest', (0, -.30, 2.30), (0, -.30, 3.24), .30, PORC, k=.65, flat=.6)
m.gem('chest', (.40, 0, 3.02), (1.02, .02, 3.42), .24, GOLD, k=.45, seg=5, metal=True, mirror=True)
m.ball('lamp', (0, -.10, 3.84), (.34, .33, .36), WHITE, seg=8, rings=6, glow=2.2)
m.lathe('head', (0, -.04, 0), [(.16, 3.42), (.25, 3.54), (.22, 3.60)], GOLD, seg=8, metal=True)
for i in range(7):
    a = math.radians(-78 + 26 * i); e = Vector((sin(a), 0, cos(a))); m.gem('head', Vector((0, .14, 3.84)) + e * .22, Vector((0, .20, 3.84)) + e * (.74 if i % 2 else .98), .10, GOLD if i % 2 else PORC, k=.4, flat=.7, metal=bool(i % 2))
m.ring('halo', (0, .26, 3.90), .74, .10, TEAM, rot=rx(58), n=18, flat=1.1)
# ---- wide sleeves and small hands
m.tube([(.56, 0, 3.14), (1.02, .02, 2.62)], [.14, .16], PORC, 'arm_l', seg=6, mirror=True)
m.tube([(1.02, .02, 2.62), (.84, -.38, 2.66), (.68, -.75, 2.70)], [.13, .21, .32], PORC, 'fore_l', seg=6, mirror=True)
m.tube([(.72, -.66, 2.69), (.66, -.79, 2.705)], [.34, .36], TEAM, 'fore_l', seg=6, mirror=True)
m.gem('fore_l', (.70, -.70, 2.70), (.40, -1.36, 2.80), .15, GOLD, k=.45, seg=5, metal=True, mirror=True)
# ---- the crystal and the light
m.gem('prism', PR - Vector((0, 0, .52)), PR + Vector((0, 0, .58)), .32, WHITE, k=.5, seg=6, glow=3)
for i in range(3): e = Vector((cos(2 * pi * i / 3), sin(2 * pi * i / 3), 0)) * .58; m.gem('prism', PR + e - Vector((0, 0, .22)), PR + e + Vector((0, 0, .22)), .12, (RED, YELLOW, BLUE)[i], k=.5, glow=G)
m.tube([PR, PR + Vector((0, -.5, 0)), PR + Vector((0, -3.6, 0))], [.10, .20, .13], WHITE, 'ray', seg=6, glow=3)
for i in range(6): e = Vector((cos(pi / 3 * i), 0, sin(pi / 3 * i))); m.gem('ray', PR + Vector((0, -.2, 0)), PR + e * .75 + Vector((0, -.5, 0)), .08, WHITE, seg=3, glow=3)


def fold(n, deg, up=0):      # turns a wing towards the front, and (up) towards the sky within its own fan
    d, k = WD[n]; q = Quaternion(d.cross(Vector((0, -1, 0))).normalized(), math.radians(deg)); return Pose(q) * ry(-up * k)
def tail(p, s):              # the panels of the bell swing out by s degrees
    for i, (b, a, e) in enumerate(SK): p[b] = Pose(Quaternion(Vector((-e.y, e.x, 0)), math.radians(-s(i)))) * p.get(b, Pose())
    return p
def hands(p, y=0, z=0, w=0):
    for s, k in (('l', 1), ('r', -1)): m.reach(p, 'arm_' + s, 'fore_' + s, Vector((k * (.56 + w), -1.02 + y, 2.74 + z)), (k, .5, -.5))
    return p


def body(t, lift=.05):
    p = {'hips': move(0, 0, .07 + lift * wave(t)), 'chest': rx(1.5 * wave(t, .2)), 'head': rx(2 * wave(t, .3)), 'halo': move(0, 0, .03 * wave(t, .4)), 'lamp': size(1 + .05 * wave(t, 0, 2)),
         'leg_l': rx(5 * wave(t, .3)), 'leg_r': rx(5 * wave(t, .1))}
    return tail(p, lambda i: 2 + 2.5 * wave(t, -.2 + i * .08))


def idle(t):
    p = body(t); p['prism'] = move(0, 0, .05 * wave(t, .3)) * rz(120 * t)
    p['chest'] = p['chest'] * rz(5 * wave(t, .1)); p['head'] = p['head'] * rz(10 * wave(t, .0))
    for j, (n, *_) in enumerate(WINGS): w = wave(t, -.09 * (j % 3)); p[n] = fold(n, 5 + 6 * w, 2 * w); p[n + 't'] = fold(n, 6 * wave(t, -.09 * (j % 3) - .13))
    return hands(p, 0, .03 * wave(t, .25), .02 * wave(t, .5))


def walk(t):      # sails, bent forward, all six wings beating one after another
    p = body(t); b = wave(t); p['hips'] = move(0, 0, .20 + .10 * wave(t, -.12)) * rx(-15 - 2 * b); p['chest'] = rx(-3 + 2 * b); p['head'] = rx(12); p['halo'] = rx(-6 + 4 * wave(t, .2))
    p['leg_l'] = rx(-22 + 6 * wave(t, .2)); p['leg_r'] = rx(-28 + 6 * wave(t, .6)); p['prism'] = rz(120 * t)
    tail(p, lambda i: (-6, 2, 8, 14, 8, 2)[i] + 4 * wave(t, -.25 + i * .04))
    for j, (n, *_) in enumerate(WINGS): w = wave(t, -.10 * (j % 3)); x = .5 if j % 3 == 2 else 1; p[n] = fold(n, 2 + 25 * w * x, -6 * w); p[n + 't'] = fold(n, 20 * x * wave(t, -.10 * (j % 3) - .18))
    return hands(p, .10, -.05 + .04 * b, .04)


def fire(t, a, b, turn, big, secs):
    """Wings close around the crystal and gather their colours, burst open, light. a..b: while the beam is on."""
    q = idle(0); c = ramp(t, 0, a * .72) * (1 - ramp(t, a * .8, a)); on = ramp(t, a * .85, a) * (1 - ramp(t, b, b + (1 - b) * .8)); lit = ramp(t, a - .03, a) * (1 - ramp(t, b, b + .05))
    p = {'hips': move(0, .16 * on, .12 * c * big) * rz(turn(t) * .45) * rx(5 * c - 5 * on), 'chest': rz(turn(t) * .55) * rx(8 * c - 4 * on), 'head': rx(6 * c - 6 * on), 'halo': size(1 + .25 * on), 'lamp': size(1 - .25 * c + .35 * on),
         'leg_l': rx(18 * c - 12 * on), 'leg_r': rx(10 * c - 18 * on), 'prism': move(0, -.10 * on, .22 * c + .10 * on) * rz(240 * ramp(t, 0, 1)) * size(1 - .2 * c + .45 * on)}
    tail(p, lambda i: 6 * c * big + 9 * on)
    for j, (n, *_) in enumerate(WINGS): x = .5 if j % 3 == 2 else 1; p[n] = fold(n, x * (36 * c * (.6 + .4 * big) - (14 + 4 * sin(t * secs * 34 + j)) * on), 6 * on * big) * size(1 + .16 * on * big); p[n + 't'] = fold(n, x * (30 * c - 12 * on))
    k = max(c, on); p = blend(q, p, ramp(t, 0, .12) * (1 - ramp(t, .86, 1))); hands(p, .10 * c - .02 * on, .16 * c + .05 * on, .22 * c * big + .16 * on)
    if lit > .01: p['ray'] = rz(0) * move(0, -.10, .10) * size(1 + .2 * sin(t * secs * 50), lit, 1 + .2 * sin(t * secs * 50))
    return p


m.clip('idle', 3.0, idle)
m.clip('walk', 1.6, walk, speed=1.9)
m.clip('attack_a', 1.2, lambda t: fire(t, .42, .62, lambda t: 0, .7, 1.2))
m.attack('attack_a', 'White light', 'beam', .52, 6, WHITE, damage='light', bone='prism', at=tuple(PR), about='A ray of white light from the crystal.')
m.clip('special', 2.4, lambda t: fire(t, .30, .78, lambda t: track(t, (.05, 0), (.27, -50), (.32, -50), (.76, 50), (.80, 50), (.98, 0)), 1.0, 2.4))
m.attack('special', 'Sweep', 'beam', [.80, 1.05, 1.30, 1.55, 1.80], 8, WHITE, damage='light', bone='prism', at=tuple(PR), about='The beam sweeps a quarter of the field from her right to her left.')
P = [n + s for n, *_ in WINGS for s in ('', 't')] + [s[0] for s in SK] + ['chest', 'hips', 'head', 'halo', 'arm_l', 'arm_r', 'fore_l', 'fore_r', 'leg_l', 'leg_r']
m.clip('spawn', 1.2, m.gather(idle(0), P, ['lamp', 'prism'], far=2.2))
fall = m.shatter(idle(0), P, 1.6, start=.26, force=1.6, lights=['lamp', 'prism'])
def death(t):     # the light flares up in her, she trembles, and all her colours come apart
    p = fall(t); k = bump(t, 0, .16, .25)
    if t < .25:
        p = idle(0); p['hips'] = p['hips'] * move(.05 * k * sin(t * 160), 0, .22 * k) * rx(12 * k); p['head'] = p['head'] * rx(18 * k); p['lamp'] = size(1 + .7 * k); p['prism'] = p['prism'] * size(1 + .5 * k); p['halo'] = size(1 + .3 * k)
        for n, *_ in WINGS: p[n] = p[n] * fold(n, -16 * k + 5 * k * sin(t * 190))
    return p
m.clip('death', 1.6, death)
m.done()
