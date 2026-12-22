"""Pyre: a broad knight built like a stove, red glass on dark lead, who swings a censer of fire all around himself."""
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

RED, ROSE, WINE, FIRE, HOT = '#e02a20', '#ff6a52', '#a01a28', '#ff3a26', '#ffb48a'
m = Lean('pyre', 'Pyre', height=2.6, side='vit', about='Two red shards that agreed on something. A walking stove in armour, with a censer of fire on a chain.')

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('hips', (0, .02, 1.0), (0, .02, 1.2), 'root')
m.bone('chest', (0, .02, 1.20), (0, .02, 1.90), 'hips')
m.bone('head', (0, -.10, 2.06), (0, -.10, 2.3), 'chest')
m.bone('plume', (0, -.06, 2.50), (0, .05, 2.8), 'head')
m.bone('halo', (0, .24, 2.30), (0, .24, 2.5), 'chest')
m.bones_lr('pad', (.66, .02, 1.88), (.66, .02, 2.2), 'chest')
m.bones_lr('blaze', (.70, .04, 2.16), (.72, .06, 2.5), 'pad')
m.bones_lr('arm', (.68, .0, 1.80), (.98, .04, 1.46), 'chest')
m.bones_lr('fore', (.98, .04, 1.46), (.94, -.42, 1.34), 'arm')
m.bones_lr('thigh', (.27, .02, 1.0), (.37, -.14, .56), 'hips')
m.bones_lr('shank', (.37, -.14, .56), (.37, .06, .13), 'thigh')
m.bones_lr('foot', (.37, .06, .13), (.37, -.2, .05), 'shank')
m.bone('cape1', (0, .42, 1.92), (0, .66, 1.2), 'chest'); m.bone('cape2', (0, .66, 1.2), (0, .82, .4), 'cape1')
H = Vector((-.94, -.44, 1.32))
m.bone('ch1', H, H - Vector((0, 0, .32)), 'fore_r'); m.bone('ch2', H - Vector((0, 0, .32)), H - Vector((0, 0, .62)), 'ch1')
m.bone('cens', H - Vector((0, 0, .62)), H - Vector((0, 0, .9)), 'ch2'); m.bone('burn', H - Vector((0, 0, .80)), H - Vector((0, 0, .5)), 'cens')
m.bone('trail', (0, 0, 1.45), (0, 0, 1.6), 'root', hidden=True)

# ---- the stove: dark lead inside, red panes outside, the fire shows at the front
def ring(k, n=8):    # points of the torso; k: 0 bottom, 1 waist, 2 top
    r, z = ((.36, 1.02), (.60, 1.46), (.70, 1.90))[k]
    return [Vector((r * cos(2 * pi * (j + .5) / n), .02 + .76 * r * sin(2 * pi * (j + .5) / n), z)) for j in range(n)]
m.lathe('chest', (0, .02, 0), [(.34, 1.02), (.57, 1.46), (.67, 1.90), (.42, 1.93)], LEAD, seg=8, squash=.76, rot=rz(22.5))
A, B, C = ring(0), ring(1), ring(2)
for j in range(8):
    i = (j + 1) % 8; front = j == 5; side = j in (4, 6)
    m.pane('chest', [A[j], A[i], B[i], B[j]], .07, FIRE if front or side else WINE, inset=.05, **(dict(glow=1.3) if front or side else {}))
    m.pane('chest', [B[j], B[i], C[i], C[j]], .07, ROSE if front else RED if j % 2 else WINE, inset=.05)
m.raw([(-.16, -.44, 1.50), (.16, -.44, 1.50), (.13, -.56, 1.62), (0, -.60, 1.82), (-.13, -.56, 1.62), (0, -.40, 1.60)], [[0, 1, 2, 3, 4], [1, 0, 5], [2, 1, 5], [3, 2, 5], [4, 3, 5], [0, 4, 5]], 'chest', GOLD, metal=True)
m.torus('chest', (0, .02, 1.46), .60, .045, GOLD, n=8, metal=True, tilt=rz(22.5)) if False else m.tube([B[j % 8] for j in range(9)], .05, GOLD, 'chest', seg=4, cap=False, metal=True)
m.lathe('chest', (0, .0, 1.93), [(.60, 0), (.56, .07), (.24, .13)], WINE, seg=8, squash=.74, rot=rz(22.5))
m.lathe('hips', (0, .02, .86), [(.20, 0), (.38, .08), (.35, .20)], GOLD, seg=8, squash=.78, rot=rz(22.5), metal=True)
m.pane('hips', [(-.17, -.32, .50), (0, -.36, .36), (.17, -.32, .50), (.20, -.28, 1.0), (-.20, -.28, 1.0)], .06, TEAM)

# ---- pauldrons: two big domes of red panes that burn on top
for r in (0, 1):
    for j in range(7):
        q = lambda j, k: Vector((.70, .02, 1.86)) + ry(16).q @ Vector((lerp(.50, .30, k) * cos(2 * pi * j / 7) if k < 2 else 0, lerp(.52, .32, k) * sin(2 * pi * j / 7), (0, .27)[k]))
        if r == 0: m.pane('pad_l', [q(j, 0), q(j + 1, 0), q(j + 1, 1), q(j, 1)], .08, (RED, ROSE, RED, WINE, RED, WINE, ROSE)[j], inset=.035, back=False, shade=.2, mirror=True)
m.lathe('pad_l', (.70, .02, 1.86), [(.49, -.01), (.30, .25), (.10, .34)], LEAD, seg=7, rot=ry(16), mirror=True)
m.torus('pad_l', (.70, .02, 1.85), .52, .055, GOLD, n=7, tilt=ry(16), metal=True, mirror=True)
m.torus('pad_l', (.77, .02, 2.12), .25, .045, GOLD, n=7, seg=3, tilt=ry(16), metal=True, mirror=True)
for x, y, h, r in ((.78, .02, .50, .13), (.88, -.10, .27, .09), (.66, .12, .32, .09)):
    m.tube([(x, y, 2.10), (x + .02, y + .02, 2.12 + h * .4), (x + .02, y + .10, 2.12 + h)], [r * .8, r, .005], HOT if h > .4 else FIRE, 'blaze_l', seg=4, glow=2, mirror=True)

M0 = len(m.v)
# ---- head: a small pot helmet with a slit, a comb of flame, a ring behind it
m.lathe('head', (0, -.10, 2.00), [(.15, 0), (.20, .07), (.205, .25), (.13, .36)], PORC, seg=8, rot=rz(22.5))
m.box('head', (0, -.285, 2.185), (.25, .06, .065), FIRE, glow=2); m.box('head', (0, -.29, 2.09), (.05, .07, .16), GOLD, metal=True)
m.torus('head', (0, -.10, 2.25), .20, .035, GOLD, n=8, seg=4, metal=True)
m.raw([(0, -.26, 2.33), (.075, -.08, 2.33), (0, .12, 2.30), (-.075, -.08, 2.33), (0, -.20, 2.52), (0, .02, 2.68), (0, .20, 2.60)], [[0, 3, 2, 1], [0, 1, 4], [1, 5, 4], [1, 2, 6], [1, 6, 5], [3, 0, 4], [3, 4, 5], [2, 3, 6], [3, 5, 6]], 'plume', FIRE, glow=2)
for i in range(M0, len(m.v)): m.v[i] = Vector((0, -.10, 2.06)) + (m.v[i] - Vector((0, -.10, 2.00))) * 1.28
m.torus('halo', (0, .24, 2.30), .56, .075, TEAM, n=12, tilt=rx(34)); m.torus('halo', (0, .24, 2.30), .465, .035, GOLD, n=12, seg=3, tilt=rx(34), metal=True)

# ---- arms and legs: porcelain, gold knees
m.tube([(.70, .0, 1.80), (.97, .04, 1.48)], [.13, .10], PORC, 'arm_l', seg=6, mirror=True); m.gem('fore_l', (.98, .05, 1.45), .13, GOLD, metal=True, mirror=True)
m.tube([(.98, .0, 1.45), (.965, -.16, 1.41), (.945, -.34, 1.36)], [.09, .16, .13], PORC, 'fore_l', seg=6, mirror=True)
m.box('fore_l', (.94, -.44, 1.33), (.20, .20, .21), LEAD, rot=rx(-14), mirror=True)
m.tube([(.27, .02, 1.0), (.37, -.12, .58)], [.17, .13], PORC, 'thigh_l', seg=6, mirror=True); m.gem('shank_l', (.37, -.17, .56), .15, GOLD, seg=5, metal=True, mirror=True)
m.tube([(.37, -.12, .52), (.37, -.02, .34), (.37, .06, .12)], [.12, .18, .14], RED, 'shank_l', seg=6, mirror=True, color2=ROSE)
m.raw([(.20, .22, 0), (.54, .22, 0), (.52, -.34, 0), (.37, -.46, 0), (.22, -.34, 0), (.26, .16, .22), (.48, .16, .22), (.46, -.12, .18), (.28, -.12, .18)], [[4, 3, 2, 1, 0], [0, 1, 6, 5], [1, 2, 7, 6], [2, 3, 7], [3, 8, 7], [3, 4, 8], [4, 0, 5, 8], [5, 6, 7, 8]], 'foot_l', PORC, mirror=True)

# ---- the cape
CP = [(.42, .44, 1.96), (.60, .66, 1.25), (.76, .84, .42)]
for r in (0, 1):
    (w0, y0, z0), (w1, y1, z1) = CP[r], CP[r + 1]; wt = ({'cape1': 1}, {'cape1': .5, 'cape2': .5}, {'cape2': 1})
    for c in range(3):
        x0, x1 = (c / 3 * 2 - 1), ((c + 1) / 3 * 2 - 1); f = lambda x, w, y, z: (x * w, y - .13 * x * x, z - (.12 * (1 - x * x) if r == 1 and z == z1 else 0))
        m.pane([wt[r + 1], wt[r + 1], wt[r], wt[r]] * 2, [f(x1, w1, y1, z1), f(x0, w1, y1, z1), f(x0, w0, y0, z0), f(x1, w0, y0, z0)], .06, TEAM, shade=.16)
        if r: m.tube([f(x0, w1, y1, z1), f(x1, w1, y1, z1)], .05, GOLD, 'cape2', seg=3, metal=True)

# ---- censer: a gold cage full of fire on three big links
for b, z in (('ch1', -.08), ('ch1', -.24), ('ch2', -.40), ('ch2', -.55)): m.box(b, H + Vector((0, 0, z)), (.05, .09, .15) if z in (-.08, -.40) else (.09, .05, .15), GOLD, metal=True)
Z = H - Vector((0, 0, .86)); K = 1.25
m.lathe('cens', Z, [(.25 * K, .06 * K), (.21 * K, .15 * K), (.06 * K, .24 * K)], GOLD, seg=7, metal=True)
m.lathe('cens', Z, [(.06 * K, -.25 * K), (.21 * K, -.15 * K), (.25 * K, -.05 * K)], GOLD, seg=7, metal=True)
m.lathe('cens', Z, [(.215 * K, -.05 * K), (.215 * K, .06 * K)], HOT, seg=7, glow=2)
for i in range(4):
    a = i * pi / 2 + .5; m.spike('cens', Z + Vector((.26 * cos(a), .26 * sin(a), 0)), Z + Vector((.44 * cos(a), .44 * sin(a), 0)), .08, GOLD, metal=True)
for i, h in enumerate((.56, .38, .42)):
    a = i * 2.1; c = Z + Vector((.16 * cos(a), .16 * sin(a), .12)); m.tube([c, c + Vector((.05 * cos(a), .05 * sin(a), h * .45)), c + Vector((0, .03, h))], [.08, .115, .005], (FIRE, HOT, FIRE)[i], 'burn', seg=4, glow=2)
# the band of fire behind the swinging censer (it swings from its right side over the front)
N = 9
for i in range(N):
    a0, a1 = math.radians(178 - i * 24), math.radians(178 - (i + 1) * 24); w0, w1 = .36 * (1 - i / N) ** .8, .36 * (1 - (i + 1) / N) ** .8 + .01
    e = lambda a, r, z=0: (r * cos(a), r * sin(a), 1.45 + z)
    if i == 0: w0 = .10
    m.pane('trail', [e(a1, 2.05 - w1), e(a0, 2.05 - w0), e(a0, 2.05 + w0 * .8), e(a1, 2.05 + w1 * .8)][::-1], .07, HOT if i < 3 else FIRE, glow=2)
    if i < 7: m.spike('trail', e((a0 + a1) / 2, 2.1), e(a1 - .12, 2.35, .42 * (1 - i / N)), .13, FIRE, seg=4, glow=2)

# ================= motion =================
LEGS = [dict(u='thigh_l', l='shank_l', f='foot_l', phase=0), dict(u='thigh_r', l='shank_r', f='foot_r', phase=.5)]
HOLD, FIST = (-1.02, -.46, 1.46), (.86, -.30, 1.28)
def turn(p, bone, rot):
    d = m.deltas(p, m.bones[bone][2])[m.bones[bone][2]]; p[bone] = Pose(d.to_quaternion().inverted() @ rot.q, None, p[bone].s if bone in p else None)
def fire(t, k=1.0, back=0, n=3):
    return {'plume': rx(back + 5 * wave(t, .1, n)) * size(1, 1, k * (1 + .14 * wave(t, 0, n))), 'blaze_l': rx(back + 6 * wave(t, .4, n)) * size(k, k, k * (1 + .22 * wave(t, .3, n))),
            'blaze_r': rx(back + 6 * wave(t, .8, n)) * size(k, k, k * (1 + .22 * wave(t, .7, n))), 'burn': size(k, k, k * (1 + .2 * wave(t, .55, n)))}
def hands(p, r=HOLD, l=FIST):
    """Both in the chest's frame."""
    m.reach(p, 'arm_r', 'fore_r', m.point(p, 'chest', r), (-.7, .5, -.5)); m.reach(p, 'arm_l', 'fore_l', m.point(p, 'chest', l), (.8, .5, -.4)); return p
def hang(p, a=0, b=0, yaw=0, lag=1.25):
    """The chain: a swings it out to its right, b forward."""
    for i, c in enumerate(('ch1', 'ch2', 'cens')): k = (1, lag, lag * 1.05)[i]; turn(p, c, rz(yaw) * ry(a * k) * rx(b * k))
    return p
def idle(t):
    b = wave(t)
    p = merge(fire(t), {'hips': move(0, 0, -.015 + .015 * b), 'chest': rx(1.5 * b) * rz(3 * wave(t, .1)), 'head': rz(-9 * wave(t, .15)), 'halo': move(0, 0, .03 * b) * rz(15 * wave(t)), 'pad_l': ry(-2 * b), 'pad_r': ry(2 * b), 'cape1': rx(-2 + 2 * b), 'cape2': rx(4 * wave(t, -.2))})
    m.plant(p, LEGS); hands(p, (HOLD[0], HOLD[1], HOLD[2] + .03 * b)); return hang(p, 7 * wave(t, -.1), 9 * wave(t, .15))
def walk(t):
    """Heavy: the body drops on every step and leans over the leg that stands."""
    s = wave(t, .06); d = wave(t, .0, 2)
    p = merge(fire(t, 1, 14, 2), {'hips': move(-.07 * s, -.03, -.06 + .045 * d) * rx(-7) * ry(-4 * s) * rz(7 * s), 'chest': rx(-3 - 2 * d) * rz(-11 * s) * ry(2 * s), 'head': rx(7) * rz(5 * s), 'halo': rx(-3 * d), 'pad_l': ry(-5 * wave(t, -.1, 2)), 'pad_r': ry(5 * wave(t, -.1, 2)), 'cape1': rx(-12 + 3 * d), 'cape2': rx(-12 + 8 * wave(t, -.2, 2))})
    m.step(p, t, LEGS, .84, .19, .62); hands(p, (HOLD[0], HOLD[1] - .10 * s, HOLD[2]), (FIST[0], FIST[1] + .18 * s, FIST[2])); return hang(p, 6, 24 * wave(t, .42))
def swing(t):
    """Winds up behind itself, then turns once all the way round with the censer flying at the end of its arm."""
    w = bump(t, 0, .22, .36); o = track(t, (0, 0), (.20, .25), (.36, 1), (.68, 1), (.92, 0), (1, 0)); yaw = track(t, (0, 0), (.22, -46), (.44, 130), (.72, 360), (1, 360))
    if .22 < t < .72: yaw = lerp(track(t, (.22, -46), (.72, 360)), lerp(-46, 360, (t - .22) / .5), .6)
    settle = bump(t, .70, .80, 1)
    p = merge(fire(t, 1 + .35 * o, 26 * o), {'root': rz(yaw), 'hips': move(.10 * o, 0, -.10 * w - .12 * o) * ry(9 * o) * rx(-5 * w), 'chest': rz(-28 * w + 14 * o - 8 * settle) * ry(8 * o), 'head': rz(24 * w - 10 * o), 'halo': size(1 + .12 * o), 'pad_l': ry(-14 * o), 'pad_r': ry(16 * o), 'cape1': rx(-26 * o) * ry(-14 * o), 'cape2': rx(-30 * o) * ry(-16 * o)})
    m.reach(p, 'thigh_l', 'shank_l', m.point(p, 'root', (.37 + .22 * o, .06 + .14 * o, .13 + .16 * o)), m.point(p, 'root', (.4, -1, 0)), last='foot_l', last_pose=rz(yaw)); m.reach(p, 'thigh_r', 'shank_r', m.point(p, 'root', (-.33, .06, .13)), m.point(p, 'root', (-.4, -1, 0)), last='foot_r', last_pose=rz(yaw))
    hands(p, track(t, (0, HOLD), (.20, (-1.05, .15, 1.40)), (.36, (-1.36, -.10, 1.66)), (.68, (-1.36, -.12, 1.66)), (.90, HOLD), (1, HOLD)), track(t, (0, FIST), (.36, (1.25, .10, 1.62)), (.68, (1.25, .10, 1.62)), (1, FIST)))
    hang(p, track(t, (0, 0), (.20, 26), (.36, 84), (.66, 80), (.84, 14), (.92, -7), (1, 0)), -30 * w + 16 * settle * (1 - ramp(t, .8, 1)), yaw - 16 * o, 1.04)
    if .26 < t < .86: g = track(t, (.26, .01), (.40, 1), (.68, 1.02), (.86, 1.12)); p['trail'] = rz(18) * size(g, g, max(.02, g * (1 - ramp(t, .68, .86)))) if t < .80 else size(.001)
    return p
def death(t):
    """The fire goes down, it drops on its knees, the shoulders slide off, the head rolls away and the stove tips over."""
    a = bump(t, 0, .10, .28); kn = ramp(t, .12, .36); f = track(t, (0, 0), (.44, 0), (.66, 1), (.74, .95), (.82, 1), (1, 1)); out = 1 - ramp(t, .30, .85)
    p = merge(fire(t, max(.02, out * (1 + .5 * a)), 10 * a), {'hips': move(0, -.10 * f, -.46 * kn - .10 * f) * rx(7 * a - 14 * f), 'chest': rx(8 * a - 6 * kn - 58 * f) * rz(8 * f) * move(0, -.06 * f, -.14 * f), 'cape1': rx(-5 * kn + 10 * f), 'cape2': rx(12 * kn + 4 * f)})
    for s, x in (('_l', 1), ('_r', -1)):
        m.reach(p, 'thigh' + s, 'shank' + s, (x * .42, lerp(.06, .52, kn), .13), (x * .3, -1, -.3), last='foot' + s, last_pose=rx(-55 * kn))
    hands(p, track(t, (0, HOLD), (.12, (-1.1, -.5, 1.7)), (.40, (-1.0, -.46, 1.30)), (.70, (-1.05, -.35, 1.55)), (1, (-1.05, -.35, 1.55))), track(t, (0, FIST), (.12, (1.0, -.5, 1.8)), (.40, (.9, -.45, 1.35)), (.70, (1.1, -.3, 1.6)), (1, (1.1, -.3, 1.6))))
    for i, (b, to, rot, t0) in enumerate((('pad_l', (1.35, .10, .16), lambda k: ry(158 * k) * rz(30 * k), .30), ('pad_r', (-1.45, .25, .16), lambda k: ry(-20 * k) * rz(-50 * k), .36), ('head', (.45, -1.42, .20), lambda k: rz(-40 * k) * rx(-250 * k), .46), ('halo', (-.35, 1.15, .22), lambda k: rx(-26 * k) * rz(200 * k), .40))):
        k = clamp((t - t0) / .36)
        if k > 0:
            h = m.point({**p, b: Pose()}, b, m.bones[b][0]); z = lerp(h.z, to[2], k * k) + .5 * k * (1 - k); m.put(p, b, (lerp(h.x, to[0], k), lerp(h.y, to[1], k), z), rot(k), p[b].s if b in p else None)
    z = max(0, 1 - ramp(t, .10, .40)); hang(p, 0, 0)
    g = m.point(p, 'ch1', H); d = ramp(t, .16, .40)
    if d > 0:
        lay = max(0, min(88, 88 * ramp(t, .18, .42))); hang(p, lay, 0, 20 * d, 1.0)
        for c in ('ch1',): p[c] = p[c] * move(0, 0, 0)
        low = m.point(p, 'cens', Z).z - .32; m.put(p, 'ch1', (g.x, g.y, max(.10, g.z - max(0, min(low, 9)) * d) if low > 0 else g.z - low), rz(20 * d) * ry(lay))
        for c in ('ch2', 'cens'): turn(p, c, rz(20 * d) * ry(lay))
    return p
def spawn(t):
    """Two flames meet and the knight falls together out of them, from the feet up."""
    k = lambda a, b: track(t, (a, .02), (b, 1.12), (b + .10, 1.0)) if t > a else .02
    p = merge(fire(t, 1 + 1.4 * (1 - ramp(t, .35, .95))), {'hips': move(0, 0, -.25 * bump(t, .55, .66, .9))})
    m.plant(p, LEGS)
    a, b, c, d = k(0, .22), k(.16, .42), k(.36, .60), k(.46, .72)
    p['root'] = size(a) * rz(-60 * (1 - ramp(t, 0, .6)));
    p['chest'] = size(b) * move(0, 0, .9 * (1 - ramp(t, .16, .46)))
    hands(p); hang(p, 24 * wave(t, 0, 2) * (1 - t), 0, 0)
    p['pad_l'] = move(.9 * (1 - ramp(t, .34, .60)), 0, .4 * (1 - ramp(t, .34, .60))) * size(c); p['pad_r'] = move(-.9 * (1 - ramp(t, .34, .60)), 0, .4 * (1 - ramp(t, .34, .60))) * size(c)
    p['head'] = move(0, 0, .9 * (1 - ramp(t, .46, .72))) * size(d); p['halo'] = size(k(.62, .86)) * rz(180 * (1 - ramp(t, .6, 1)))
    return p
m.clip('idle', 2.8, idle); m.clip('walk', 1.10, walk, speed=.84 / (.62 * 1.10)); m.clip('attack_a', 1.2, swing); m.clip('death', 1.6, death); m.clip('spawn', 1.2, spawn)
m.attack('attack_a', 'Censer', 'area', .52, 2.2, FIRE, damage='fire', radius=2.4, effect='burn', bone='cens', at=tuple(Z), about='Turns once round and sets fire to everybody about it.')
m.done()
