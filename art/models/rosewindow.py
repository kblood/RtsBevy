"""Rose Window: the round window of a cathedral that got tired of its wall and left. Flies lying flat; the wheel of colours turns,
the heart turns the other way. It took the church's bell along, and a gargoyle that sits on the front rim and steers."""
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


m = Glass('rosewindow', 'Rose Window', height=2.0, side='vit', about='A cathedral window that has left its wall. Sends out swarms of shards; the gargoyle at the front believes it is steering.')
G, Z = .95, 1.25
def pol(a, r, z=0): a = math.radians(a); return Vector((r * cos(a), r * sin(a), z))

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .3))
m.bone('hull', (0, 0, Z), (0, 0, Z + .4), 'root')
for i in range(4): m.bone(f'rim{i}', pol(90 * i - 90, 1.8, Z), pol(90 * i - 90, 1.8, Z + .3), 'hull')
m.bone('wheel', (0, 0, Z), (0, 0, Z + .3), 'hull')
for i in range(6): m.bone(f'pet{i}', pol(60 * i, 1.1, Z), pol(60 * i, 1.5, Z), 'wheel')
m.bone('heart', (0, 0, Z + .2), (0, 0, Z + .5), 'hull'); m.bone('star', (0, 0, Z + .38), (0, 0, Z + .7), 'heart')
for i in range(12): m.bone(f'dart{i}', pol(30 * i + 15, 2.02, Z), pol(30 * i + 15, 2.4, Z), 'hull')
m.bone('bell', (0, 0, Z - .1), (0, 0, Z - .5), 'hull'); m.bone('clap', (0, 0, Z - .55), (0, 0, Z - 1.1), 'bell')
m.bone('garg', (0, -1.80, Z + .12), (0, -1.9, Z + .4), 'hull'); m.bone('ghead', (0, -2.10, Z + .62), (0, -2.5, Z + .62), 'garg'); m.bones_lr('gwing', (.12, -1.72, Z + .42), (.6, -1.5, Z + .7), 'garg')
m.bones_lr('rib', (.42, 1.86, Z), (.46, 2.35, Z), 'hull'); m.bones_lr('ribb', (.46, 2.35, Z), (.5, 2.9, Z - .05), 'rib')

# ---- rim: stone and the player's colour in turns
for i in range(4):
    c = 90 * i - 90
    for a0, a1, col, r, h in ((c - 45, c - 15, TEAM, .15, .85), (c - 15, c + 15, PORC, .17, 1.0), (c + 15, c + 45, TEAM, .15, .85)):
        v, f = [], []; n = 3
        for j in range(n + 1):
            a = a0 + (a1 - a0) * j / n
            v += [pol(a, 1.80 - r, Z - .13 * h), pol(a, 1.80 + r, Z - .13 * h), pol(a, 1.80 + r, Z + .08 * h), pol(a, 1.80 + r * .5, Z + .15 * h), pol(a, 1.80 - r, Z + .12 * h)]
        for j in range(n): f += [[5 * j + q, 5 * j + 5 + q, 5 * j + 5 + (q + 1) % 5, 5 * j + (q + 1) % 5][::-1] for q in range(5)]
        f += [[0, 1, 2, 3, 4], [5 * n + q for q in (4, 3, 2, 1, 0)]]; m.raw(v, f, f'rim{i}', col)
    for a in (c - 45, c - 15, c + 15): m.gem(f'rim{i}', pol(a, 1.58, Z + .05), pol(a, 2.02, Z + .05), .13, GOLD, k=.5, flat=1.3, metal=True)

# ---- wheel: twelve pointed windows, twice through the colours, highest in the middle
COL = [RED, ORANGE, YELLOW, GREEN, BLUE, VIOLET]
def zz(r): return Z + .24 - .20 * (r - .6)
for i in range(12):
    a = 30 * i; b = f'pet{i // 2 if i % 2 == 0 else (i // 2)}'; e, t = pol(a, 1), Vector((-pol(a, 1).y, pol(a, 1).x, 0))
    P = lambda r, s: e * r + t * s + Vector((0, 0, zz(r)))
    m.pane(b, [P(.62, .13), P(.62, -.13), P(1.28, -.31), P(1.50, -.20), P(1.66, 0), P(1.50, .20), P(1.28, .31)][::-1], COL[i % 6], edge=.05, thick=.09, glow=G)
# ---- heart: six white petals around the light
for i in range(6):
    e = pol(60 * i + 30, 1); t = Vector((-e.y, e.x, 0)); Q = lambda r, s, z: e * r + t * s + Vector((0, 0, Z + z))
    m.pane('heart', [Q(.10, 0, .36), Q(.42, .21, .30), Q(.66, 0, .22), Q(.42, -.21, .30)], '#ffe08a' if i % 2 else '#ff9cc4', edge=.055, thick=.08, frame=LEAD, glow=.7)
m.ring('heart', (0, 0, Z + .20), .60, .06, GOLD, n=12, metal=True)
m.gem('star', (0, 0, Z + .12), (0, 0, Z + .80), .17, WHITE, k=.45, seg=6, glow=2.2)

# ---- darts: the swarm waits on the rim
for i in range(12):
    a = 30 * i + 15; m.gem(f'dart{i}', pol(a, 1.90, Z), pol(a, 2.52, Z), .17, COL[(i + 3) % 6], k=.35, flat=.6, glow=G)
# ---- the bell below
m.tube([(0, 0, Z + .1), (0, 0, Z - .38)], [.05, .05], LEAD, 'bell', seg=4)
m.lathe('bell', (0, 0, 0), [(.44, Z - .98), (.36, Z - .84), (.27, Z - .58), (.22, Z - .40), (.08, Z - .32)], GOLD, seg=10, metal=True)
m.gem('clap', (0, 0, Z - .80), (0, 0, Z - 1.18), .13, WHITE, k=.6, seg=5, glow=2.4)
# ---- gargoyle: dark lead, a lamp for a face, golden wings
Y, STONE = -1.80, '#59607c'
def g(x, y, z): return (x * 1.45, Y + y * 1.45, Z + .12 + (z - .12) * 1.45)
m.tube([g(0, .24, .20), g(0, .02, .38), g(0, -.20, .46)], [.26, .31, .20], STONE, 'garg', seg=6)
m.tube([g(.15, -.10, .34), g(.21, -.28, .10)], [.12, .14], STONE, 'garg', seg=5, mirror=True); m.ball('garg', g(.20, .14, .20), (.16, .23, .19), STONE, seg=6, rings=4, mirror=True)
m.ball('ghead', g(0, -.32, .54), (.27, .29, .25), STONE, seg=7, rings=5, color2='#7c86a8'); m.ball('ghead', g(0, -.47, .52), (.17, .16, .15), YELLOW, seg=6, rings=4, glow=2.4)
m.spike('ghead', g(.10, -.28, .64), g(.32, -.14, .96), .12, GOLD, metal=True, mirror=True)
m.pane('gwing_l', [g(.10, .02, .44), g(.66, -.06, .86), g(.80, .20, .62), g(.60, .24, .50), g(.46, .34, .46), g(.14, .26, .40)], '#fff6e0', edge=.07, thick=.07, frame=GOLD, mirror=True)
m.tube([g(0, .30, .22), g(0, .50, .40), g(.10, .54, .64)], [.09, .07, .02], STONE, 'garg', seg=4)
# ---- ribbons at the back
for a, b, q, w0, w1 in (('rib_l', (.42, 1.86, Z), (.46, 2.35, Z), .15, .16), ('ribb_l', (.46, 2.35, Z), (.52, 2.95, Z - .05), .16, .17)):
    p, q = Vector(b), Vector(q); x = Vector((1, 0, 0)); o = [p - x * w0, q - x * w1] + ([q + (q - p) * -.18] if a == 'ribb_l' else []) + [q + x * w1, p + x * w0]
    m.slab(a, o, .05, TEAM, mirror=True)


def fly(t, spin=180, wob=1.0):
    p = {'hull': move(0, 0, .07 * wave(t)) * rx(2.2 * wob * wave(t, .1)) * ry(2.2 * wob * wave(t, .35)), 'wheel': rz(spin * t), 'heart': rz(-120 * t) * move(0, 0, .03 * wave(t, .3)), 'star': size(1 + .10 * wave(t, 0, 2)),
         'bell': rx(6 * wob * wave(t, -.1)), 'clap': rx(12 * wob * wave(t, -.25))}
    for i in range(12): p[f'dart{i}'] = move(0, 0, .07 * wave(t, -i / 6))
    for s, k in (('l', 1), ('r', -1)): p['rib_' + s] = rx(10 * wave(t, -.2 + .1 * k)) * rz(4 * k); p['ribb_' + s] = rx(18 * wave(t, -.45 + .1 * k))
    return p


def idle(t):      # the gargoyle looks out to both sides, and shakes its wings
    p = fly(t); p['ghead'] = rz(track(t, (0, 0), (.10, 40), (.32, 40), (.48, -40), (.70, -40), (.82, 0), (1, 0))) * rx(4 * wave(t, 0, 2)); f = bump(t, .78, .84, .97) * sin(t * 80)
    for s, k in (('l', 1), ('r', -1)): p['gwing_' + s] = ry(-k * (4 * wave(t) + 22 * f))
    return p


def walk(t):      # leans into the wind; the gargoyle lies flat with its ears back
    p = fly(t, 180, .5); p['hull'] = move(0, 0, .10 + .06 * wave(t)) * rx(-13 - 1.5 * wave(t, .1)) * ry(2.5 * wave(t, .3)); p['bell'] = rx(-14 + 5 * wave(t, .1)); p['clap'] = rx(-8 + 12 * wave(t, 0))
    p['garg'] = rx(-8); p['ghead'] = rx(14 + 3 * wave(t, .2))
    for s, k in (('l', 1), ('r', -1)): p['gwing_' + s] = rz(24 * k) * ry(k * (6 + 8 * wave(t, .1, 2))); p['rib_' + s] = rx(16 + 8 * wave(t, .1 * k)); p['ribb_' + s] = rx(-6 + 20 * wave(t, -.25 + .1 * k))
    return p


def attack(t):    # the bell strikes, the darts leave the rim, turn round in the air and fly off as a swarm; new ones grow
    p = fly(0); r = bump(t, 0, .22, .42); s = bump(t, .36, .46, .85); p['wheel'] = rz(180 * ramp(t, .05, .95)); p['heart'] = rz(-120 * ramp(t, 0, 1)); p['star'] = size(1 + .5 * s)
    p['hull'] = p['hull'] * move(0, .20 * s, .16 * r) * rx(9 * r - 13 * s); p['bell'] = p['bell'] * rx(30 * r - 38 * s + 14 * bump(t, .6, .75, 1)); p['clap'] = p['clap'] * rx(-34 * r + 40 * s)
    p['garg'] = rx(12 * r - 10 * s); p['ghead'] = rx(14 * r - 8 * s)
    for q, k in (('l', 1), ('r', -1)): p['gwing_' + q] = p.get('gwing_' + q, Pose()) * ry(-k * (28 * r - 30 * s)); p['rib_' + q] = p['rib_' + q] * rx(14 * s)
    if t <= 0 or t >= 1: return p
    d = m.deltas(p); want = {}
    for i in range(12):
        b = f'dart{i}'; a = 30 * i + 15; c = pol(a, 2.12, Z); at = d[b] @ c; k = ramp(t, .04 + .008 * i, .30 + .008 * i); go = .36 + .02 * (i * 5 % 12) 
        out = pol(a, 1); q1 = out.rotation_difference(Vector((0, -1, .10)).normalized()) if abs(out.y + 1) > .01 else Quaternion()
        w = 2 * pi * i / 12 + 2.0 * k; ring = Vector((1.25 * cos(w), -1.7, Z + .95 + .55 * sin(w))); g = clamp((t - go) / .22); pos = at.lerp(ring, k) + Vector((0, 0, .5 * sin(pi * k))) + Vector((-.35 * cos(w), -4.2, -.5)) * g * g
        if t < go + .22: want[b] = Matrix.Translation(pos) @ Quaternion().slerp(q1, k).to_matrix().to_4x4() @ Matrix.Diagonal((*[1 + .75 * k - .9 * ramp(g, .75, 1)] * 3, 1)) @ Matrix.Translation(-c)
        else: p[b] = p[b] * size(max(.01, ramp(t, .74 + .012 * i, .86 + .012 * i)))
    return m.frames(p, want)


m.clip('idle', 3.0, idle)
m.clip('walk', 1.6, walk, speed=2.2)
m.clip('attack_a', 1.2, attack)
m.attack('attack_a', 'Swarm of shards', 'projectile', .52, 7, '#fff0c8', damage='light', bone='hull', at=(0, -1.9, Z + .8), about='Twelve shards leave the rim and fly at one enemy.')
P = [f'rim{i}' for i in range(4)] + [f'pet{i}' for i in range(6)] + [f'dart{i}' for i in range(12)] + ['heart', 'bell', 'garg', 'rib_l', 'rib_r']
m.clip('spawn', 1.2, m.gather(idle(0), P, ['star', 'clap'], far=2.4))
crash = m.shatter(idle(0), P, 1.6, start=.30, force=1.0, lights=['star', 'clap'])
def death(t):     # the wheel jams, everything shakes like a dropped plate, the gargoyle flaps for its life, then the lead gives way
    if t >= .29: return crash(t)
    p = fly(0); k = bump(t, 0, .18, .29); a = t * 75; p['hull'] = p['hull'] * move(0, 0, -.15 * k) * rx(13 * k * sin(a)) * ry(13 * k * cos(a)); p['wheel'] = rz(14 * k * sin(t * 110)); p['heart'] = rz(-40 * k); p['star'] = size(1 + .9 * k)
    p['bell'] = rx(40 * k * sin(a * .8)); p['ghead'] = rx(26 * k)
    for s, q in (('l', 1), ('r', -1)): p['gwing_' + s] = ry(-q * 40 * k * sin(t * 130))
    return p
m.clip('death', 1.6, death)
m.done()
