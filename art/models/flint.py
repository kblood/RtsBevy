"""Flint: red duellist on one skate with two blades of glass as long as herself, a lamp in a fencing hood, a team plume and sash."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

PORC, GOLD, LEAD = '#f4f1ea', '#e8b64a', '#2b2e3c'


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
    def pane(self, bone, outline, thick, color, at=(0, 0, 0), rot=None, frame=LEAD, inset=.8, glow=0, **kw):    # glass in a lead frame
        n = len(outline); cx, cz = sum(p[0] for p in outline) / n, sum(p[1] for p in outline) / n
        self.plate(bone, outline, thick * .6, frame, at, rot, **{k: v for k, v in kw.items() if k != 'color2'})
        self.plate(bone, [(cx + (x - cx) * inset, cz + (z - cz) * inset) for x, z in outline], thick * 1.9, color, at, rot, glow=glow, metal=not glow, **kw)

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


RED, HOT = '#e8352b', '#ff3020'
m = Glass('flint', 'Flint', height=1.8, side='vit', about='A duellist of red glass on one skate. Salutes before every fight, wanted or not.')

# ---- bones (front -Y; blades lie forward at rest)
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('hips', (0, 0, .82), (0, 0, .95), 'root')
m.bone('leg', (0, 0, .82), (0, 0, .30), 'hips'); m.bone('skate', (0, 0, .22), (0, -.2, .05), 'leg')
m.bone('chest', (0, 0, .92), (0, 0, 1.25), 'hips')
m.bone('core', (0, -.10, 1.16), (0, -.2, 1.16), 'chest')
m.bone('head', (0, 0, 1.34), (0, 0, 1.55), 'chest'); m.bone('lamp', (0, -.06, 1.47), (0, -.2, 1.47), 'head')
m.bone('plume', (0, .06, 1.66), (0, .28, 1.80), 'head'); m.bone('plume2', (0, .28, 1.80), (0, .56, 1.70), 'plume')
m.bones_lr('sash', (.07, .09, .92), (.13, .34, .84), 'hips'); m.bones_lr('tail', (.13, .34, .84), (.18, .62, .70), 'sash')
m.bones_lr('arm', (.20, 0, 1.24), (.46, 0, 1.12), 'chest')
m.bones_lr('blade', (.46, 0, 1.12), (.46, -1.1, 1.12), 'arm')
m.bone('arc', (0, 0, 1.0), (0, 0, 1.2), 'root', hidden=True)

# ---- one leg, one skate
m.tube([(0, 0, .90), (0, 0, .74), (0, .02, .46), (0, 0, .24)], [(.10, .09), (.19, .15), (.10, .09), (.045, .045)], RED, 'leg', seg=6, metal=True)
for s in (1, -1): m.gem('leg', (0, -.03 * s, .30), (0, -.09 * s, .92), .13, PORC, k=.72, flat=.62)
m.ring('skate', (0, 0, .25), .075, .035, GOLD, n=7, seg=3, metal=True)
m.plate('skate', [(-.40, .16), (-.22, .01), (.20, .01), (.34, .10), (.07, .15), (.04, .26), (-.04, .26), (-.09, .13)], .12, PORC, rot=rz(90))
# ---- chest
m.tube([(0, 0, .88), (0, 0, .98), (0, -.01, 1.20), (0, 0, 1.31)], [(.10, .09), (.09, .08), (.21, .14), (.10, .09)], RED, 'chest', seg=6, metal=True)
m.ring('chest', (0, 0, .92), .115, .04, GOLD, n=7, seg=3, metal=True)
m.gem('core', (0, -.13, .99), (0, -.15, 1.29), .075, HOT, k=.62, flat=.6, glow=2)
m.lathe('chest', (0, 0, 0), [(.19, 1.27), (.10, 1.36)], PORC, seg=6, squash=.8)
# ---- head: a porcelain fencing hood with a lamp in it, team plume
m.lathe('head', (0, .02, 0), [(.10, 1.36), (.17, 1.45), (.165, 1.56), (.07, 1.70)], PORC, seg=8)
m.ball('lamp', (0, -.105, 1.49), (.115, .10, .115), HOT, seg=7, rings=4, glow=2)
m.ring('head', (0, -.07, 1.49), .135, .03, GOLD, rot=rx(-90), n=9, seg=3, metal=True)
m.tube([(0, -.04, 1.64), (0, .10, 1.80), (0, .32, 1.82), (0, .60, 1.62)], [(.05, .07), (.08, .12), (.09, .11), (.02, .02)], TEAM, ['plume', 'plume2'], seg=5, up=(1, 0, 0))
# ---- shoulders, sash
for s in (1,):
    m.gem('arm_l', (.10, .02, 1.22), (.52, .05, 1.36), .165, TEAM, k=.35, seg=5, flat=.7, mirror=True)
    m.tube([(.24, 0, 1.22), (.46, 0, 1.12)], [.045, .04], GOLD, 'arm_l', seg=5, mirror=True)
m.tube([(.05, .06, .94), (.13, .32, .88), (.19, .66, .72)], [(.05, .025), (.10, .03), (.13, .025)], TEAM, ['sash_l', 'tail_l'], seg=4, up=(1, 0, 0), mirror=True)
# ---- the blades: long leaves of glass, gold guard
B = [(0, -.30), (.09, -.05), (.18, .30), (.13, .85), (-.02, 1.26), (-.07, .80), (-.08, .2), (-.06, -.05)]
for s, b in ((1, 'blade_l'), (-1, 'blade_r')):
    o = B if s > 0 else [(-x, z) for x, z in reversed(B)]
    m.pane(b, o, .075, HOT, at=(.46 * s, 0, 1.12), rot=rx(-90), inset=.8, glow=1.5)
    m.ball(b, (.46 * s, 0, 1.12), .085, GOLD, seg=6, rings=4, metal=True)
m.ring('arc', (0, 0, 1.0), 1.10, .16, HOT, n=12, a0=-215, a1=-20, seg=3, flat=.25, glow=2)


def base(t, k=1.0):
    """En garde: left blade out front and low, right blade cocked over the head."""
    b = wave(t)
    return {'hips': rz(28) * move(0, 0, .03 + .02 * b) * rx(3), 'chest': rz(-6) * rx(-4 + 1.5 * b), 'head': rz(-20) * rx(2 * b), 'leg': rx(-5 + 2 * b),
            'arm_l': rz(-10) * ry(8 + 3 * b), 'blade_l': rz(-4) * rx(-14 + 4 * b), 'arm_r': ry(30 + 3 * b) * rz(-24), 'blade_r': rz(-112) * rx(30 + 5 * wave(t, .1)),
            'plume': rx(4 * wave(t, .15)), 'plume2': rx(8 * wave(t, .3)), 'core': size(1 + .06 * b),
            **{f'sash{s}': rz(5 * wave(t, .2 + i * .2)) * rx(4 * wave(t, .1)) for i, s in enumerate(('_l', '_r'))}, **{f'tail{s}': rz(9 * wave(t, .4 + i * .2)) * rx(8 * wave(t, .3)) for i, s in enumerate(('_l', '_r'))}}


def idle(t):      # now and then a salute: the front blade up before the lamp and out again
    s, f = bump(t, .30, .44, .62), bump(t, .52, .62, .78)
    salute = {'hips': rz(6), 'chest': rx(3), 'head': rx(4), 'arm_l': ry(8) * rz(44), 'blade_l': rx(92)}
    p = blend(base(t), {**base(t), **salute}, s); p['blade_l'] = p['blade_l'] * rz(28 * f); p['arm_l'] = p['arm_l'] * rz(20 * f)
    return p


def walk(t):      # skates: long strokes from side to side, blades swept back
    a = wave(t); b = wave(t, .12); d = {}
    d.update({'hips': move(.09 * a, 0, -.08 + .025 * abs(wave(t, .25))) * rz(-14 * b) * rx(-20) * ry(-13 * b), 'chest': rx(-8) * rz(10 * b), 'head': rx(20) * rz(6 * b) * ry(8 * b), 'leg': rx(-10 - 5 * wave(t, 0, 2)) * ry(6 * a),
              'skate': rx(26 + 5 * wave(t, 0, 2)) * rz(10 * b), 'core': size(1), 'plume': rx(-10 + 5 * wave(t, 0, 2)), 'plume2': rx(-4 + 10 * wave(t, .2, 2))})
    for s, k in (('_l', 1), ('_r', -1)):
        d['arm' + s] = ry(10 * k) * rz(34 * k + 8 * b); d['blade' + s] = rz(124 * k + 10 * b) * ry(-14 * k)
        d['sash' + s] = rx(14 + 4 * wave(t, .2, 2)) * rz(8 * a); d['tail' + s] = rx(12 + 8 * wave(t, .4, 2)) * rz(14 * wave(t, -.12))
    return d


def attack(t):    # winds up, then one whole pirouette on the skate with both blades out
    p0 = base(0); wide = {**p0, 'hips': move(0, -.22, .06) * rx(-10), 'chest': rx(-4), 'head': rx(6), 'leg': rx(8),
        'arm_l': ry(-6), 'blade_l': rz(62) * rx(0), 'arm_r': ry(6), 'blade_r': rz(-62), 'plume': rx(-14), 'plume2': rx(-10), 'sash_l': rx(16), 'sash_r': rx(16), 'tail_l': rx(14), 'tail_r': rx(14)}
    coil = {**p0, 'hips': move(0, .10, -.02) * rx(8) * rz(10), 'chest': rz(-26), 'arm_l': rz(-46), 'blade_l': rz(-30) * rx(20), 'arm_r': ry(40) * rz(20), 'blade_r': rx(40) * rz(-50), 'leg': rx(-10)}
    p = blend(p0, coil, ramp(t, 0, .24)); p = blend(p, wide, ramp(t, .24, .38)); p = blend(p, p0, ramp(t, .72, 1))
    turn = -360 * track(t, (.22, 0), (.68, 1)); q = Quaternion((0, 0, 1), math.radians(turn)); h = p['hips']; p['hips'] = Pose(q @ h.q, h.loc, h.s)
    if .30 < t < .74: p['arc'] = rz(turn + 40) * move(0, -.22, .1) * size(max(ramp(t, .30, .42) * (1 - ramp(t, .60, .74)), .01))
    return p


m.clip('idle', 3.0, idle)
m.clip('walk', 1.1, walk, speed=3.0)
m.clip('attack_a', .9, attack)
m.attack('attack_a', 'Pirouette', 'melee', .42, 1.5, HOT, about='One whole turn with both blades out.')
P = ['leg', 'skate', 'chest', 'head', 'plume', 'sash_l', 'sash_r', 'arm_l', 'arm_r', 'blade_l', 'blade_r']
m.clip('spawn', 1.0, m.gather(base(0), P, ['lamp', 'core']))
m.clip('death', 1.4, m.shatter(base(0), P, 1.4, lights=['lamp', 'core']))
m.done()
