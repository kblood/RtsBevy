"""Glint: yellow archer in a bell of glass panes and a pointed cap; her bow is a hoop of light that she shoots through."""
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


YEL, SUN, AMBER, RAY = '#ffd23e', '#ffe26a', '#e79a1c', '#fffbe0'
m = Glass('glint', 'Glint', height=1.7, side='vit', about='An archer whose bow is a hoop of light. Shoots straight through it and is never impressed by the result.')

# ---- bones (she floats; the panes of the skirt end at z = .06)
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('hips', (0, 0, .78), (0, 0, .92), 'root')
SK = []
for i in range(5):
    a = math.radians(-90 + 72 * i + 36); e = Vector((cos(a), sin(a), 0)); m.bone(f'sk{i}', e * .10 + Vector((0, 0, .82)), e * .26 + Vector((0, 0, .1)), 'hips'); SK.append((f'sk{i}', a, e))
m.bone('chest', (0, 0, .90), (0, 0, 1.15), 'hips')
m.bone('quiver', (0, .14, 1.02), (0, .30, 1.4), 'chest')
m.bone('head', (0, 0, 1.24), (0, 0, 1.45), 'chest'); m.bone('lamp', (0, -.08, 1.35), (0, -.2, 1.35), 'head')
m.bone('cap', (0, .02, 1.44), (0, .1, 1.6), 'head'); m.bone('feather', (.10, .06, 1.50), (.2, .4, 1.8), 'cap')
m.bones_lr('arm', (.18, 0, 1.16), (.36, .06, .95), 'chest'); m.bones_lr('fore', (.36, .06, .95), (.40, -.20, .80), 'arm')
H = Vector((.40, -.20, .80)); HR = Vector((-.40, -.20, .80)); R = .50
m.bone('bow', H, H - Vector((0, 0, .3)), 'fore_l')
m.bone('arrow', HR, HR + Vector((0, -.3, 0)), 'fore_r', hidden=True)
m.bone('flash', (-.06, -.55, 1.14), (-.06, -.8, 1.14), 'root', hidden=True)

# ---- bell of glass panes
m.lathe('hips', (0, 0, 0), [(.05, .22), (.12, .60), (.13, .82), (.09, .92)], LEAD, seg=6)
for b, a, e in SK:
    q = Quaternion((0, 0, 1), a + pi / 2) @ rx(13).q; pose = Pose(q); o = e * .11 + Vector((0, 0, .84))
    m.pane(b, [(0, -.80), (.20, -.55), (.085, 0), (-.085, 0), (-.20, -.55)], .035, YEL, at=o, rot=pose, inset=.8)
m.ring('hips', (0, 0, .85), .13, .045, TEAM, n=8, flat=1.3)
# ---- chest, quiver of sunrays
m.tube([(0, 0, .88), (0, -.01, 1.08), (0, 0, 1.22)], [(.09, .08), (.18, .13), (.08, .07)], PORC, 'chest', seg=6)
m.gem('chest', (0, -.13, .96), (0, -.12, 1.18), .06, YEL, k=.6, flat=.6, metal=True)
m.tube([(.04, .15, .98), (.0, .20, 1.24)], [.07, .10], GOLD, 'quiver', seg=6, metal=True)
for x, z, l in ((-.16, 1.62, 0), (0, 1.70, 0), (.16, 1.62, 0)): m.gem('quiver', (x * .3, .20, 1.16), (x * 1.4, .40, z - .06), .055, SUN, k=.75, glow=1.5)
# ---- lamp head under a pointed cap with a ray for a feather
m.ball('lamp', (0, -.02, 1.35), (.125, .13, .125), YEL, seg=8, rings=5, glow=2)
m.lathe('head', (0, 0, 0), [(.10, 1.20), (.13, 1.26)], GOLD, seg=8, metal=True)
m.raw([(0, -.36, 1.45), (.21, -.02, 1.46), (.17, .20, 1.50), (-.17, .20, 1.50), (-.21, -.02, 1.46), (0, .10, 1.72), (0, .02, 1.40)],
      [[0, 1, 5], [1, 2, 5], [2, 3, 5], [3, 4, 5], [4, 0, 5], [1, 0, 6], [2, 1, 6], [3, 2, 6], [4, 3, 6], [0, 4, 6]], 'cap', TEAM)
m.gem('feather', (.13, -.02, 1.47), (.22, .52, 1.80), .06, PORC, k=.6, flat=.4)
# ---- arms
m.gem('arm_l', (.10, 0, 1.14), (.34, .02, 1.22), .09, GOLD, k=.45, seg=5, metal=True, mirror=True)
m.tube([(.18, 0, 1.16), (.36, .06, .95)], [.055, .05], GOLD, 'arm_l', seg=5, mirror=True)
m.tube([(.36, .06, .95), H], [.075, .04], PORC, 'fore_l', seg=5, mirror=True)
# ---- the hoop: hangs under the hand at rest
HC = H - Vector((0, 0, R))
m.ring('bow', HC, R, .07, SUN, rot=rx(-90), n=16, glow=2)
m.ball('bow', H, .075, GOLD, seg=6, rings=4, metal=True)
for i in range(1, 8):
    a = pi / 2 + 2 * pi * i / 8; e = Vector((cos(a), 0, sin(a))); m.spike('bow', HC + e * R, HC + e * (R + (.26 if i % 2 == 0 else .15)), .085, GOLD, seg=4, flat=.7, metal=True)
m.gem('arrow', HR + Vector((0, .10, 0)), HR + Vector((0, -1.15, 0)), .12, RAY, k=.85, glow=3)
for i in range(6):
    a = 2 * pi * i / 6; m.gem('flash', (-.06, -.55, 1.14), (-.06 + .55 * cos(a), -.62, 1.14 + .55 * sin(a)), .10, RAY, seg=3, glow=3)
m.gem('flash', (-.06, -.40, 1.14), (-.06, -2.0, 1.14), .13, RAY, k=.25, glow=3)          # the ray leaves


def arms(p, hand_l, bow, hand_r, arrow=None, k=1.0):
    m.reach(p, 'arm_l', 'fore_l', hand_l, (.6, .6, -.4), last='bow', last_pose=bow)
    m.reach(p, 'arm_r', 'fore_r', hand_r, (-.8, .5, .1), last='arrow', last_pose=arrow or Pose())
    if arrow and k > .01: p['arrow'] = p['arrow'] * size(k)
    else: p.pop('arrow')
    return p


def body(t, swing=6.0):
    p = {'hips': move(0, 0, .03 + .03 * wave(t)) * rz(-8), 'chest': rx(1.5 * wave(t, .2)), 'head': rz(10) * rx(2 * wave(t, .3)), 'feather': rx(7 * wave(t, .35)), 'quiver': rz(3 * wave(t, .1)), 'lamp': size(1 + .05 * wave(t, 0, 2))}
    for i, (b, a, e) in enumerate(SK): s = swing * (.4 + .6 * wave(t, -.2 + i * .1)); p[b] = Pose(Quaternion(Vector((-e.y, e.x, 0)), math.radians(-s)))
    return p
LH, RH = Vector((.50, -.16, 1.03)), Vector((-.32, -.12, .86))


def idle(t):      # lets the hoop swing under her hand; looks after it, then away
    p = body(t); look = bump(t, .3, .42, .7); p['head'] = p['head'] * rz(28 * look) * ry(8 * look); w = wave(t)
    return arms(p, LH + Vector((.02 * w, 0, .03 * wave(t, .1))), rz(24 + 8 * w) * ry(9 * wave(t, .1)), RH + Vector((0, 0, .02 * w)))


def walk(t):      # sails along, bell and feather trailing, the hoop out like a rudder
    p = body(t, 4); b = wave(t); p['hips'] = move(0, 0, .06 + .04 * b) * rx(-16 - 2 * b) * ry(3 * wave(t, .25)); p['head'] = rx(13); p['feather'] = rx(-12 + 9 * wave(t, .2)); p['chest'] = rx(-3 * b)
    for i, (n, a, e) in enumerate(SK): p[n] = rx(-13 + 9 * wave(t, -.22)) * p[n]
    return arms(p, Vector((.56, -.02, 1.08 + .03 * b)), rz(30) * rx(-22 + 9 * wave(t, -.15)) * ry(-14), Vector((-.44, .10, .92 + .03 * wave(t, .3))))


AH = Vector((.44, -.46, 1.20))
def attack(t):    # hoop up before her, a ray drawn back through it, let go
    p0 = idle(0); up = ramp(t, .02, .26) * (1 - ramp(t, .74, 1)); d = ramp(t, .24, .48) * (1 - ramp(t, .50, .54)); r = bump(t, .49, .55, .82); back = 1 - ramp(t, .74, 1)
    p = body(0); p['hips'] = p['hips'] * move(0, .10 * r + .04 * d, .03 * up) * rx(7 * r + 3 * d) * rz(-10 * up); p['chest'] = rz(4 * up); p['head'] = rz(10 + 4 * up) * rx(4 * up + 6 * r); p['feather'] = rx(16 * r)
    p['quiver'] = rx(-8 * r)
    for i, (n, a, e) in enumerate(SK): p[n] = rx(-12 * r) * p[n]
    out = ramp(t, .12, .30) * (1 - ramp(t, .70, .92)); lh = LH.lerp(AH, up) + Vector((0, .10 * r, .10 * sin(pi * up)))
    q = Quaternion().slerp(Quaternion((0, 1, 0), pi / 2), up); bow = Pose(q) if up > .999 else Pose(rz(24 * (1 - up)).q @ q)
    ctr = Vector((-.06, -.40, 1.20)); rh = RH.lerp(ctr, ramp(t, .04, .24)).lerp(Vector((-.16, .16, 1.22)), d)
    if t > .5: rh = Vector((-.16, .16, 1.22)).lerp(Vector((-.40, .20, 1.10)), ramp(t, .5, .58)).lerp(RH, ramp(t, .68, 1))
    k = ramp(t, .16, .30) if t < .505 else 0
    p = arms(p, lh, bow, rh, Pose(), k); s = 1 + .22 * out - .16 * d + .22 * r; p['bow'] = p['bow'] * size(s, 1 + .3 * r, s)
    p['bow'].loc += m.deltas(p, 'fore_l')['fore_l'].to_3x3().inverted() @ Vector((-.10 * out, -.42 * out - .10 * d, .10 * out))      # the hoop leaves her hand and floats before her
    if .48 < t < .72: g = bump(t, .48, .54, .72); p['flash'] = move(0, -.30, .10) * size(g * 1.1 + .01, .4 + 1.1 * ramp(t, .48, .58), g * 1.1 + .01)
    return p


m.clip('idle', 2.8, idle)
m.clip('walk', 1.4, walk, speed=2.6)
m.clip('attack_a', 1.1, attack)
m.attack('attack_a', 'Ray', 'projectile', .56, 6, YEL, damage='light', bone='root', at=(-.06, -.95, 1.25), about='A ray of light through the hoop.')
P = [s[0] for s in SK] + ['chest', 'hips', 'quiver', 'head', 'cap', 'feather', 'arm_l', 'arm_r', 'fore_l', 'fore_r', 'bow']
m.clip('spawn', 1.0, m.gather(idle(0), P, ['lamp']))
m.clip('death', 1.4, m.shatter(idle(0), P, 1.4, lights=['lamp']))
m.done()
