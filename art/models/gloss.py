"""Gloss: a porcelain footman with a lamp for a head, who carries a bowed pane of blue stained glass larger than himself."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

PORC, GOLD, LEAD, SHADE = '#f4f1ea', '#e8b64a', '#2b2e3c', '#cfcad0'


class Lean(Model):
    """Thrifty shapes, and `pane`: a flat piece of glass, sharp-edged, from points in space."""
    def raw(self, verts, faces, weights, color, **kw):       # flat ends of tubes and lathes: one polygon and no middle point
        n = getattr(self, 'ends', 0); self.ends = 0
        if n:
            b = len(verts) - 1 - n; faces = [list(range(n, 0, -1))] + faces[n:-n] + [list(range(b, b + n))]
            faces = [[i - 1 for i in f] for f in faces]; verts = verts[1:-1]; weights = weights if isinstance(weights, str) else weights[1:-1]
        super().raw(verts, faces, weights, color, **kw)
    def lathe(self, bone, at, profile, color, seg=8, **kw):
        self.ends = seg; super().lathe(bone, at, profile, color, seg=seg, **kw)
    def ball(self, bone, at, r, color, seg=6, rings=4, **kw): super().ball(bone, at, r, color, seg=seg, rings=rings, **kw)
    def tube(self, path, radii, color, bones, seg=5, **kw):
        self.ends = seg if kw.get('cap', True) else 0; super().tube(path, radii, color, bones, seg=seg, **kw)
    def spike(self, bone, base, tip, r, color, seg=4, flat=1.0, turn=0, **kw):
        a, b = Vector(base), Vector(tip); d = (b - a).normalized(); s = (Vector((1, 0, 0)) if abs(d.x) < .9 else Vector((0, 1, 0))); s = (s - d * s.dot(d)).normalized(); u = d.cross(s); n = seg
        self.raw([a + s * r * cos(2 * pi * i / n + turn) + u * r * flat * sin(2 * pi * i / n + turn) for i in range(n)] + [b], [[i, (i + 1) % n, n] for i in range(n)] + [list(range(n))[::-1]], bone, color, **kw)
    def gem(self, bone, at, r, color, seg=6, up=1.0, down=1.0, **kw):
        """Cut stone: a girdle and two points."""
        at = Vector(at); r = (r, r, r) if isinstance(r, (int, float)) else r
        v = [at + Vector((r[0] * cos(2 * pi * i / seg), r[1] * sin(2 * pi * i / seg), 0)) for i in range(seg)] + [at + Vector((0, 0, r[2] * up)), at - Vector((0, 0, r[2] * down))]
        self.raw(v, [[i, (i + 1) % seg, seg] for i in range(seg)] + [[(i + 1) % seg, i, seg + 1] for i in range(seg)], bone, color, **kw)
    def box(self, bone, at, size3, color, rot=None, taper=1.0, **kw):
        q = rot.q if rot else Quaternion(); x, y, z = (s / 2 for s in size3); k = taper
        self.raw([Vector(at) + q @ Vector(p) for p in ((-x, -y, -z), (x, -y, -z), (x, y, -z), (-x, y, -z), (-x * k, -y * k, z), (x * k, -y * k, z), (x * k, y * k, z), (-x * k, y * k, z))],
                 [[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], bone, color, **kw)
    def pane(self, bone, pts, th, color, inset=0.0, out=0.0, back=True, **kw):
        """Points counter-clockwise seen from outside. inset: metres in from the edge; out: moved along the outward side."""
        pts = [Vector(p) for p in pts]; k = len(pts); c = sum(pts, Vector()) / k
        n = Vector()
        for a, b in zip(pts, pts[1:] + pts[:1]): n += (a - c).cross(b - c)
        n.normalize()
        if inset: pts = [c + (p - c) * max(0, 1 - inset * 1.25 / max((p - c).length, 1e-6)) for p in pts]
        v = [p + n * (out + th / 2) for p in pts] + [p + n * (out - th / 2) for p in pts]
        f = [list(range(k))] + ([list(range(2 * k - 1, k - 1, -1))] if back else []) + [[(i + 1) % k, i, i + k, (i + 1) % k + k] for i in range(k)]
        self.raw(v, f, bone, color, **kw)
    def torus(self, bone, at, R, r, color, axis='z', n=10, seg=4, a0=0.0, a1=2 * pi, tilt=None, **kw):
        at = Vector(at); q = tilt.q if tilt else Quaternion()
        f = {'z': lambda a: (cos(a), sin(a), 0), 'y': lambda a: (cos(a), 0, sin(a)), 'x': lambda a: (0, cos(a), sin(a))}[axis]
        self.tube([at + q @ (Vector(f(lerp(a0, a1, i / n))) * R) for i in range(n + 1)], r, color, bone, seg=seg, cap=a1 - a0 < 6.28, **kw)
    # ---- poses
    def put(self, p, bone, target, rot=None, s=None):
        """Sets `bone` so that its head is at `target` with turn `rot`, both in model space. Parents first."""
        par = self.bones[bone][2]; d = self.deltas(p, par)[par] if par else Matrix(); h = self.bones[bone][0]
        p[bone] = Pose(d.to_quaternion().inverted() @ (rot.q if rot else Quaternion()), d.inverted() @ Vector(target) - h, s); return p


def fly(m, bone, t, t0, t1, to, rot, up=.3):
    """A piece thrown to `to` (its bone head ends there), turning by rot(k), with one small bounce. Its parent stays at rest."""
    k = clamp((t - t0) / (t1 - t0)); h = m.bones[bone][0]; d = Vector(to) - h
    if k < .8: j = k / .8; z = d.z * j * j + up * 4 * j * (1 - j)
    else: j = (k - .8) / .2; z = d.z + .10 * up * 4 * j * (1 - j)
    return move(d.x * smooth(k) , d.y * smooth(k), z) * rot(min(k / .8, 1.0))

BLUE, SKY, ICE, DEEP = '#3f8cff', '#86c4ff', '#cfe8ff', '#1f49b8'
m = Lean('gloss', 'Gloss', height=2.0, side='vit', about='Carries a pane larger than itself and is very careful with it. Nobody else should be careful with it.')

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('hips', (0, .26, .80), (0, .26, .98), 'root')
m.bone('chest', (0, .26, .98), (0, .22, 1.36), 'hips')
m.bone('head', (0, .18, 1.50), (0, .18, 1.76), 'chest')
m.bone('lamp', (0, .16, 1.72), (0, .16, 1.86), 'head')
m.bone('halo', (0, .22, 1.80), (0, .22, 2.0), 'head')
m.bones_lr('tail', (.13, .40, 1.28), (.24, .78, .50), 'chest')
m.bones_lr('arm', (.27, .20, 1.36), (.47, .16, 1.10), 'chest')
m.bones_lr('fore', (.47, .16, 1.10), (.46, -.30, 1.10), 'arm')
m.bones_lr('thigh', (.15, .26, .80), (.21, .13, .45), 'hips')
m.bones_lr('shank', (.21, .13, .45), (.21, .34, .08), 'thigh')
m.bones_lr('foot', (.21, .34, .08), (.21, .16, .03), 'shank')
m.bone('pane', (0, -.42, .05), (0, -.42, .4), 'root')
RAD, CY, TOP = 1.30, .72, 12
def P(a, z): a = math.radians(a); return Vector((RAD * sin(a), CY - RAD * cos(a) + .10 * z, z))
ANG = [-50, -30, -10, 10, 30, 50]
ZS = [[.16, .60, 1.05, 1.46], [.05, .50, 1.18, 1.66], [.04, .62, 1.20, 1.76], [.04, .62, 1.20, 1.76], [.05, .50, 1.18, 1.66], [.16, .60, 1.05, 1.46]]
DA = [[0, 0, 0, 0], [0, 5, -4, 3], [0, -3, -3, -4], [0, 3, 3, 4], [0, -5, 4, -3], [0, 0, 0, 0]]
def node(c, r): return P(ANG[c] + DA[c][r], ZS[c][r])
PIECE = {(0, 0): 0, (1, 0): 0, (2, 0): 1, (3, 0): 2, (4, 0): 2, (0, 1): 3, (1, 1): 6, (2, 1): 6, (3, 1): 6, (4, 1): 4, (0, 2): 3, (1, 2): 5, (2, 2): 5, (3, 2): 5, (4, 2): 4}
for i in range(7):
    cells = [k for k, v in PIECE.items() if v == i]; c = sum((node(a + x, b + y) for a, b in cells for x, y in ((0, 0), (1, 0), (1, 1), (0, 1))), Vector()) / (4 * len(cells))
    m.bone(f's{i}', c, c + Vector((0, 0, .15)), 'pane')
m.bone('gust', (0, -.6, .9), (0, -.6, 1.1), 'root', hidden=True)
m.bones_lr('ward', (.99, -.10, .1), (.99, -.10, .5), 'root', hidden=True)

# ---- the pane: a bowed wall of stained glass, a shining star in the middle of dark and light blues
COL = {(0, 0): DEEP, (1, 0): BLUE, (2, 0): BLUE, (3, 0): BLUE, (4, 0): DEEP, (0, 1): SKY, (1, 1): ICE, (2, 1): DEEP, (3, 1): ICE, (4, 1): SKY,
       (0, 2): DEEP, (1, 2): SKY, (2, 2): BLUE, (3, 2): SKY, (4, 2): DEEP}
for (c, r), i in PIECE.items():
    q = [node(c, r), node(c + 1, r), node(c + 1, r + 1), node(c, r + 1)]; b = f's{i}'
    m.pane(b, q, .05, LEAD); m.pane(b, q, .12, COL[c, r], inset=.045, shade=.16, **(dict(glow=1.3) if c == 2 and r != 1 else {}))
    for a, e, on in ((q[0], q[1], r == 0), (q[1], q[2], c == 4), (q[2], q[3], r == 2), (q[3], q[0], c == 0)):
        if on: m.tube([a, e], *((.10, TEAM, b) if a is q[2] and r == 2 else (.052, GOLD, b)), seg=4 if a is q[2] and r == 2 else 3, metal=True)
F = (P(0, .91) + Vector((0, -.07, 0)))
m.lathe('s6', F, [(.34, 0), (.31, .05)], GOLD, seg=10, rot=rx(84), metal=True); m.lathe('s6', F + Vector((0, -.04, 0)), [(.28, 0), (.24, .05)], TEAM, seg=8, rot=rx(84))
m.gem('s6', F + Vector((0, -.085, 0)), (.10, .035, .15), BLUE, seg=4, glow=3)
for k in (1, -1): m.torus('s6', (.425 * k, -.35, 1.10), .08, .03, GOLD, axis='x', n=4, seg=3, metal=True)

# ---- the carrier: a thin porcelain footman in a tail coat, a lamp for a head
m.lathe('hips', (0, .26, .72), [(.07, 0), (.16, .07), (.12, .20)], PORC, seg=8, squash=.85)
m.torus('hips', (0, .26, .93), .125, .035, GOLD, n=6, seg=3, metal=True)
m.lathe('chest', (0, .25, .94), [(.10, 0), (.20, .20), (.26, .38), (.20, .50), (.08, .56)], PORC, seg=8, squash=.72, rot=rx(-6))
m.pane('chest', [(-.10, .06, 1.10), (.10, .06, 1.10), (.15, .02, 1.36), (-.15, .02, 1.36)], .06, BLUE)
m.lathe('chest', (0, .20, 1.45), [(.12, 0), (.05, .08)], GOLD, seg=6, metal=True)
m.lathe('head', (0, .18, 1.55), [(.07, 0), (.18, .06), (.19, .10)], GOLD, seg=6, metal=True)
m.lathe('lamp', (0, .18, 1.645), [(.15, 0), (.19, .10), (.15, .19)], BLUE, seg=6, glow=3)
for i in range(6): a = i * pi / 3; m.tube([(.19 * cos(a), .18 + .19 * sin(a), 1.63), (.19 * cos(a), .18 + .19 * sin(a), 1.85)], .022, LEAD, 'head', seg=3)
m.lathe('head', (0, .18, 1.83), [(.23, 0), (.20, .05), (.07, .13), (.02, .24)], PORC, seg=6)
m.torus('halo', (0, .24, 1.80), .38, .06, TEAM, n=10, tilt=rx(24)); m.torus('halo', (0, .24, 1.80), .31, .026, GOLD, n=10, seg=3, tilt=rx(24), metal=True)
m.gem('chest', (.28, .20, 1.36), (.14, .13, .10), PORC, mirror=True)
m.tube([(.29, .20, 1.33), (.46, .16, 1.12)], [.055, .045], PORC, 'arm_l', mirror=True); m.gem('fore_l', (.47, .16, 1.10), .075, GOLD, seg=5, metal=True, mirror=True)
m.tube([(.47, .12, 1.10), (.465, -.08, 1.10), (.46, -.24, 1.10)], [.045, .075, .05], PORC, 'fore_l', mirror=True); m.box('fore_l', (.46, -.29, 1.10), (.11, .12, .14), LEAD, mirror=True)
m.tube([(.15, .26, .78), (.21, .14, .47)], [.085, .06], PORC, 'thigh_l', mirror=True); m.gem('shank_l', (.21, .12, .46), .085, GOLD, seg=5, metal=True, mirror=True)
m.tube([(.21, .14, .43), (.21, .27, .24), (.21, .34, .09)], [.055, .075, .045], PORC, 'shank_l', mirror=True)
m.raw([(.13, .42, 0), (.29, .42, 0), (.27, .06, 0), (.15, .06, 0), (.17, .38, .13), (.25, .38, .13)], [[3, 2, 1, 0], [0, 1, 5, 4], [1, 2, 5], [2, 3, 4, 5], [3, 0, 4]], 'foot_l', LEAD, mirror=True)
m.pane('tail_l', [(.02, .40, 1.32), (.02, .60, .86), (.06, .84, .42), (.36, .80, .50), (.34, .56, .92), (.25, .37, 1.36)], .05, TEAM, mirror=True)
m.tube([(.05, .85, .42), (.37, .81, .50)], .035, GOLD, 'tail_l', seg=4, metal=True, mirror=True)

# ---- light: the shock of the shove, and the two shields of the guard
for i, (r, z, w) in enumerate(((.95, .92, .34), (1.25, .92, .24))):
    for a in (-42, -14, 14):
        q = lambda a, z: (r * sin(math.radians(a)), .1 - r * cos(math.radians(a)), z)
        m.pane('gust', [q(a, z - w * (1 - abs(a) / 60)), q(a + 28, z - w * (1 - abs(a + 28) / 60)), q(a + 28, z + w * (1 - abs(a + 28) / 60)), q(a, z + w * (1 - abs(a) / 60))], .05, BLUE, glow=2)
for a, z0, z1, h0, h1 in ((54, .15, .20, 1.40, 1.15), (76, .22, .40, 1.12, .75)):
    m.pane('ward_l', [P(a, z0), P(a + 20, z1), P(a + 20, h1), P(a, h0)], .08, BLUE, inset=.04, glow=1.3, mirror=True)

# ================= motion =================
LEGS = [dict(u='thigh_l', l='shank_l', f='foot_l', phase=0), dict(u='thigh_r', l='shank_r', f='foot_r', phase=.5)]
GRIP = (.425, -.33, 1.10)
def grip(p, k=1.0):
    for s, x in (('_l', 1), ('_r', -1)): m.reach(p, 'arm' + s, 'fore' + s, m.point(p, 'pane', (GRIP[0] * x, GRIP[1], GRIP[2])), (x * .8, .3, -.6))
    return p
def soft(t, sw=1.0, back=0):
    return {'tail_l': rx(-back + 5 * sw * wave(t, -.2)) * ry(-3 * sw * wave(t)), 'tail_r': rx(-back + 5 * sw * wave(t, .1)) * ry(-3 * sw * wave(t)), 'halo': rz(30 * wave(t, 0)) * move(0, 0, .015 * wave(t, .2)), 'lamp': size(1 + .05 * wave(t, 0, 2))}
def idle(t):
    """Peeps over its pane, first on one side, then on the other."""
    k = track(t, (0, 0), (.14, 1), (.36, 1), (.56, -1), (.78, -1), (.95, 0), (1, 0)); b = wave(t, 0, 2)
    p = merge(soft(t), {'hips': move(.05 * k, 0, .012 * b), 'chest': ry(9 * k) * rx(-2 + b), 'head': ry(5 * k) * rz(-16 * k) * move(.05 * k, 0, .05 * abs(k)), 'pane': ry(-1.5 * k)})
    m.plant(p, LEGS); return grip(p)
def walk(t):
    b = wave(t, .10, 2); s = wave(t, .05)
    p = merge(soft(t, 1.6, 9), {'hips': move(-.03 * s, -.02, -.035 + .025 * b) * rx(-8) * rz(5 * s), 'chest': rx(-6) * rz(-7 * s), 'head': rx(10) * ry(5 * s), 'pane': move(0, -.02, .09 + .03 * wave(t, -.02, 2)) * ry(3.5 * s) * rx(3 + 1.5 * b)})
    m.step(p, t, LEGS, .62, .15); return grip(p)
def shove(t):
    c, s = bump(t, 0, .34, .46), bump(t, .36, .48, .95)
    p = merge(soft(t, .4, 26 * s - 10 * c), {'hips': move(0, .10 * c - .42 * s, -.12 * c - .10 * s) * rx(10 * c - 20 * s), 'chest': rx(6 * c - 12 * s), 'head': rx(16 * s - 6 * c), 'pane': move(0, .16 * c - .62 * s, .10 * c + .12 * s) * rx(9 * c - 7 * s)})
    f = s
    m.reach(p, 'thigh_l', 'shank_l', (.21, .34 - .62 * f, .08 + .12 * bump(t, .34, .41, .48) + .08 * bump(t, .7, .82, .95)), last='foot_l'); m.reach(p, 'thigh_r', 'shank_r', (-.21, .34 + .10 * c, .08), last='foot_r')
    if .40 < t < .85: g = (t - .40) / .45; p['gust'] = move(0, -.35 - .75 * smooth(g), 0) * size((.6 + .7 * g) * (1 - ramp(g, .72, 1)), 1, (.7 + .4 * g) * (1 - ramp(g, .6, 1)))
    return grip(p)
def guard(t):
    """Lifts the pane, sets it down hard: two more of light spring up beside it."""
    c, s = bump(t, 0, .22, .36), ramp(t, .30, .38) * (1 - ramp(t, .84, 1))
    p = merge(soft(t, .5, -14 * c), {'hips': move(0, -.03 * s, .05 * c - .16 * s) * rx(6 * c - 8 * s), 'chest': rx(8 * c - 8 * s), 'head': rx(8 * c - 4 * s) * move(0, 0, -.05 * s), 'halo': size(1 + .5 * s), 'pane': move(0, 0, .30 * c - .02 * s) * rx(5 * c)})
    m.plant(p, LEGS)
    g = track(t, (.32, 0), (.46, 1.12), (.54, 1), (.82, 1), (.95, 0))
    if g > .01: p['ward_l'] = rz(-70 * (1 - min(g, 1))) * size(g, g, g); p['ward_r'] = rz(70 * (1 - min(g, 1))) * size(g, g, g)
    return grip(p)
END = {0: ((-.85, -.75, .07), 88, 30), 1: ((.05, -1.0, .06), 86, -25), 2: ((.95, -.65, .07), 92, -50), 3: ((-1.15, -.05, .08), 80, 75), 4: ((1.15, .10, .08), 84, -80), 5: ((-.30, -1.35, .07), -88, 20), 6: ((.30, -.45, .12), -84, -14)}
def death(t):
    """The pane bursts; the footman stands with empty hands for a moment, then falls over backwards, and its lamp rolls away."""
    k = ramp(t, .34, .72) ** 1.6; e = bump(t, .02, .14, .34); arms = ramp(t, .04, .16)
    p = merge(soft(t, .4 * (1 - k), 0), {'hips': move(0, .30 * k, -.66 * k) * rx(-6 * e + 84 * k), 'chest': rx(6 * e + 6 * k), 'tail_l': rx(-20 * k) * ry(14 * k), 'tail_r': rx(-20 * k) * ry(-14 * k)})
    for s, x in (('_l', 1), ('_r', -1)):
        p['arm' + s] = ry(x * -46 * k) * rx(18 * arms) * ry(x * 14 * arms); p['fore' + s] = rx(26 * arms - 30 * k)
        p['thigh' + s] = rx(30 * k + 8 * k * x) * ry(x * 12 * k); p['shank' + s] = rx(-34 * k - 14 * x * k)
    for i, (to, tip, turn) in END.items():
        p[f's{i}'] = fly(m, f's{i}', t, .05 + .012 * i, .52 + .03 * (i % 4), to, lambda k: rz(turn * k) * rx(tip * k), .28 + .06 * (i % 3))
    if t > .66:
        g = clamp((t - .66) / .28); a = m.point({**p, 'head': Pose()}, 'head', m.bones['head'][0]); q = smooth(g)
        m.put(p, 'head', (lerp(a.x, .55, q), lerp(a.y, 1.35, q), lerp(a.z, .20, min(1, g * 2))), rx(90) * ry(260 * q) if g < 0 else Pose((ry(20 * q) * rz(-150 * q) * rx(90)).q))
    if t > .60:           # he is porcelain: arms and legs break off where he hits the ground
        g = clamp((t - .60) / .26)
        for b, to, yaw in (('arm_l', (1.05, .95, .10), 60), ('arm_r', (-.85, 1.50, .10), -100), ('thigh_l', (.62, .10, .11), 40), ('thigh_r', (-.75, .30, .11), -75), ('tail_l', (.95, 1.75, .06), 50), ('tail_r', (-1.15, .85, .06), -60)):
            q0 = {c: v for c, v in p.items() if c != b}; q0[b] = Pose(p[b].q if b in p else None); d = m.deltas(q0, b)[b]; a = d @ m.bones[b][0]; q = d.to_quaternion()
            h, e, _ = m.bones[b]; end = rz(yaw).q @ (e - h).rotation_difference(Vector((0, -1, 0)))
            m.put(p, b, (lerp(a.x, to[0], g), lerp(a.y, to[1], g), lerp(a.z, to[2], g) + .9 * g * (1 - g)), Pose(q.slerp(end, smooth(g))))
        for s in ('_l', '_r'): p['fore' + s] = Pose((p['fore' + s].q).slerp(rx(25).q, g)); p['shank' + s] = Pose(p['shank' + s].q.slerp(rx(-30).q, g))
    p['lamp'] = size(1 - .75 * ramp(t, .85, 1) + .2 * wave(t, 0, 9) * bump(t, .6, .8, 1)); p['halo'] = merge({'h': move(0, 0, 0)}, {'h': size(1 - .35 * ramp(t, .6, .75))})['h']
    return p
def spawn(t):
    """The footman unfolds out of the light, the shards of the pane fly in, he catches it."""
    g = ramp(t, 0, .42); p = merge(soft(t, .5), {'hips': move(0, 0, -.45 * (1 - g)) * size(max(.05, g)), 'pane': move(0, 0, .16 * bump(t, .62, .74, .9))})
    m.plant(p, LEGS)
    if g < .98:
        for b in ('thigh_l', 'thigh_r', 'shank_l', 'shank_r', 'foot_l', 'foot_r'): p[b] = Pose()
        p['hips'] = move(0, 0, -.7 * (1 - g)) * size(max(.05, g))
    for i in range(7):
        k = ramp(t, .10 + .05 * i, .46 + .05 * i); a = i * 2.4; j = 1 - k
        p[f's{i}'] = move(1.3 * sin(a) * j, -.9 * j * cos(a), (1.0 + .3 * (i % 3)) * j) * rz(200 * j) * rx(120 * j) * size(max(.02, min(1, k * 2.5)))
    return grip(p)
m.clip('idle', 3.0, idle); m.clip('walk', .84, walk, speed=.62 / (.6 * .84)); m.clip('attack_a', .95, shove); m.clip('special', 1.4, guard); m.clip('death', 1.5, death); m.clip('spawn', 1.1, spawn)
m.attack('attack_a', 'Shove', 'melee', .45, 1.6, SKY, effect='push', bone='pane', at=(0, -.65, .9), about='Runs its pane into them and pushes them back.')
m.attack('special', 'Guard', 'self', .5, 0, BLUE, radius=3.0, effect='shield', bone='pane', at=(0, -.65, .9), about='Sets the pane down: two more of light spring up beside it.')
m.done()
