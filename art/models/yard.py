"""Yard: a crawler that sits down, folds its decks out and raises hopper, dial and crane."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

ORANGE, CREAM, DARK, STEEL, BRASS, YEL, BLACK, WARM, SALT, WOOD, RUBBER = \
    '#f07a2a', '#f3e3c0', '#3f4756', '#9aa7b5', '#d9a441', '#ffc62e', '#23262e', '#ffd27a', '#ffdfe6', '#a8703c', '#2c2f38'

class Lean(Model):       # thrifty shapes: flat ends in one polygon, few sides on small things, sharp boxes, `slab` for wagon bodies
    def raw(self, verts, faces, weights, color, **kw):
        n = getattr(self, 'ends', 0); self.ends = 0
        if n:
            b = len(verts) - 1 - n; faces = [list(range(n, 0, -1))] + faces[n:-n] + [list(range(b, b + n))]
            faces = [[i - 1 for i in f] for f in faces]; verts = verts[1:-1]; weights = weights if isinstance(weights, str) else weights[1:-1]
        super().raw(verts, faces, weights, color, **kw)
    def lathe(self, bone, at, profile, color, seg=10, **kw):
        self.ends = seg; super().lathe(bone, at, profile, color, seg=seg, **kw)
    def tube(self, path, radii, color, bones, seg=6, **kw):
        self.ends = seg if kw.get('cap', True) else 0; super().tube(path, radii, color, bones, seg=seg, **kw)
    def box(self, bone, at, size3, color, rot=None, bevel=0, taper=1.0, **kw):
        if bevel: return super().box(bone, at, size3, color, rot=rot, bevel=bevel, taper=taper, **kw)
        q = rot.q if rot else Quaternion(); x, y, z = (s / 2 for s in size3); k = taper
        self.raw([Vector(at) + q @ Vector(p) for p in ((-x, -y, -z), (x, -y, -z), (x, y, -z), (-x, y, -z), (-x * k, -y * k, z), (x * k, -y * k, z), (x * k, y * k, z), (-x * k, y * k, z))],
                 [[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], bone, color, **kw)
    def slab(self, bone, outline, a, b, color, axis='x', rot=None, at=(0, 0, 0), **kw):
        """An outline pulled from a to b along an axis: (y,z) for x, (x,z) for y, (x,y) for z."""
        o = list(outline); n = len(o)
        if (sum(p[0] * q[1] - q[0] * p[1] for p, q in zip(o, o[1:] + o[:1])) < 0) != (axis == 'y'): o.reverse()
        f = {'x': lambda p, c: (c, p[0], p[1]), 'y': lambda p, c: (p[0], c, p[1]), 'z': lambda p, c: (p[0], p[1], c)}[axis]
        q = rot.q if rot else Quaternion(); at = Vector(at)
        self.raw([at + q @ Vector(f(p, c)) for c in (a, b) for p in o],
                 [list(range(n))[::-1], list(range(n, 2 * n))] + [[i, (i + 1) % n, n + (i + 1) % n, n + i] for i in range(n)], bone, color, **kw)
    def wheel(self, bone, x, y, z, r, w, hub=CREAM, teeth=8, tyre=RUBBER):
        """Tyre with coarse blocks, so one sees it roll; a square hub cap."""
        g = [(y + r * k * cos(2 * pi * (i + d) / teeth), z + r * k * sin(2 * pi * (i + d) / teeth)) for i in range(teeth) for d, k in ((0, .88), (.12, 1), (.5, 1), (.62, .88))]
        self.slab(bone, g, x - w / 2, x + w / 2, tyre)
        s = 1 if x > 0 else -1
        self.slab(bone, [(y + r * .62 * cos(pi * i / 4), z + r * .62 * sin(pi * i / 4)) for i in range(8)], x, x + s * (w / 2 + .03), hub)
        self.box(bone, (x + s * (w / 2 + .05), y, z), (.06, r * .95, r * .26), DARK)

def cut(x0, z0, x1, z1, c):     # a box outline with cut corners
    return [(x0 + c, z0), (x1 - c, z0), (x1, z0 + c), (x1, z1 - c), (x1 - c, z1), (x0 + c, z1), (x0, z1 - c), (x0, z0 + c)]
def arch(cx, z, rx_, h, n=7, foot=0):      # a barrel roof
    return ([(cx + rx_, z - foot), ] if foot else []) + [(cx + rx_ * cos(pi * i / n), z + h * sin(pi * i / n)) for i in range(n + 1)] + ([(cx - rx_, z - foot)] if foot else [])
def hazard(m, bone, a, b, n, thick):       # yellow and black blocks from a to b
    a, b = Vector(a), Vector(b); d = (b - a) / n
    for i in range(n):
        s = [abs(d[k]) if abs(d[k]) > 1e-4 else thick[k] for k in range(3)]
        m.box(bone, a + d * (i + .5), s, YEL if i % 2 == 0 else BLACK)
def turn(axis, a): return Pose(Quaternion(axis, math.radians(a)))
def bounce(t, a, b): return ramp(t, a, b) ** 2 - .06 * bump(t, b, b + .07, b + .14)
def between(t, A, B, W):       # every bone goes from pose A to pose B in its own part of the time
    n = Pose(); out = {}
    for b in [*A, *(x for x in B if x not in A)]: out[b] = blend({b: A.get(b, n)}, {b: B.get(b, n)}, ramp(t, *W.get(b, (0, 1))))[b]
    return out

m = Lean('yard', 'Yard', height=7.4, side='rig', about='Main building of the Rigfolk: a crawler with a workshop, a crane, scales and a hopper for salt. Makes Mules.')
JIB = (-1.15, 1.75, 5.0); TIP = (-1.15, -1.1, 7.2); UP = math.degrees(math.atan2(2.2, 2.85)); ROPE = 2.0; N = Vector((0, -.80, .60))   # N: the way the dial looks
m.bone('root', (0, 0, 0), (0, 0, .3))
m.bone('hull', (0, .2, .6), (0, .2, 1.4), 'root')
m.bone('axle_f', (0, -2.75, .60), (.5, -2.75, .60), 'root'); m.bone('axle_r', (0, 2.95, .60), (.5, 2.95, .60), 'root')
m.bone('deck_l', (1.95, .2, 1.0), (2.9, .2, 1.0), 'hull'); m.bone('deck_r', (-1.95, .2, 1.0), (-2.9, .2, 1.0), 'hull')
m.bone('door', (0, -2.6, 2.5), (0, -2.6, 3.0), 'hull'); m.bone('ramp', (0, -2.6, .62), (0, -3.4, .3), 'hull')
m.bone('hopper', (1.15, 1.35, 2.0), (1.15, 1.35, 3.5), 'hull'); m.bone('salt', (1.15, 1.35, 4.0), (1.15, 1.35, 4.6), 'hopper')
m.bone('crane', (-1.15, 1.75, 2.0), (-1.15, 1.75, 4.0), 'hull'); m.bone('jib', JIB, (JIB[0], JIB[1], JIB[2] + .6), 'crane')
m.bone('cable', TIP, (TIP[0], TIP[1], TIP[2] + .5), 'jib'); m.bone('hook', (TIP[0], TIP[1], TIP[2] - ROPE), (TIP[0], TIP[1], TIP[2] - ROPE + .4), 'cable')
m.bone('box', (TIP[0], TIP[1], TIP[2] - ROPE - .3), (TIP[0], TIP[1], TIP[2] - ROPE), 'hook', hidden=True)
m.bone('dial', (2.85, -.05, 1.1), (2.85, -.05, 1.7), 'deck_l'); m.bone('needle', (2.85, -.13, 3.05), (2.85, -.13, 3.4), 'dial')
m.bone('crates', (-2.85, .3, 1.1), (-2.85, .3, 1.6), 'deck_r')
m.bone('exit', (0, -3.95, 0), (0, -3.95, .4), 'root'); m.bone('lamp', (0, -2.8, 3.0), (0, -2.8, 3.3), 'hull')

# ---- crawler: two belts, toothed drums that roll round their ends
belt = [(-2.75, .08), (2.95, .08), (3.33, .24), (3.47, .60), (3.33, .96), (2.95, 1.10), (-2.75, 1.10), (-3.13, .96), (-3.27, .60), (-3.13, .24)]
for s in (1, -1):
    m.slab('root', belt, s * 1.02, s * 1.88, RUBBER)
    for y in (-1.3, .1, 1.5): m.slab('root', [(y + .42 * cos(pi * i / 4), .56 + .42 * sin(pi * i / 4)) for i in range(8)], s * 1.80, s * 1.96, STEEL)
    for b, y in (('axle_f', -2.75), ('axle_r', 2.95)):
        for x0, x1 in ((1.10, 1.80),):
            m.slab(b, [(y + r * cos(2 * pi * (i + d) / 8), .60 + r * sin(2 * pi * (i + d) / 8)) for i in range(8) for d, r in ((0, .50), (.12, .60), (.42, .60), (.54, .50))], s * x0, s * x1, STEEL)
        m.slab(b, [(y + .34 * cos(pi * i / 4), .60 + .34 * sin(pi * i / 4)) for i in range(8)], s * 1.85, s * 1.97, CREAM); m.box(b, (s * 1.99, y, .60), (.08, .56, .16), ORANGE)
# ---- hull with a workshop in front
m.slab('hull', cut(-2.4, .5, 2.9, 1.15, .12), -1.95, 1.95, DARK)
m.slab('hull', cut(-2.4, 1.1, 2.9, 2.0, .10), -1.90, 1.90, ORANGE)
m.slab('hull', [(-2.44, 1.50), (2.94, 1.50), (2.94, 1.70), (-2.44, 1.70)], -1.94, 1.94, CREAM)
m.slab('hull', cut(-.4, 1.98, 2.75, 2.10, .04), -1.78, 1.78, STEEL)
for y in (-2.33, -1.33): m.slab('lamp', arch(0, 1.98, 1.84, 1.27), y, y + .82, 'TEAM', axis='y')       # the roof rides on `lamp`, so that it can come off
for y in (-2.42, -1.42, -.42): m.slab('lamp', arch(0, 1.98, 1.93, 1.36), y - .09, y + .09, CREAM, axis='y')
m.slab('hull', cut(-2.38, 1.99, -.45, 2.05, .02), -1.7, 1.7, BLACK)      # what one sees when the roof is gone
for x, a in ((-1.1, 20), (.1, -30), (1.0, 12)): m.box('hull', (x, -1.4, 2.30), (.24, 1.5, .24), STEEL, rot=rz(a) * rx(a * .4))
m.slab('hull', arch(0, 1.98, 1.80, 1.22, foot=1.42), -2.52, -2.40, CREAM, axis='y')
m.slab('hull', [(-1.0, .62), (1.0, .62), (1.0, 2.5), (-1.0, 2.5)], -2.55, -2.50, '#ffb45a', axis='y', glow=1.2)
for s in (1, -1): hazard(m, 'hull', (s * 1.13, -2.6, .55), (s * 1.13, -2.6, 2.55), 5, (.26, .24, 0))
m.box('lamp', (0, -2.62, 2.64), (2.6, .3, .24), DARK)
for i in range(4): m.box('door', (0, -2.60, .85 + .47 * i), (2.0, .10, .47), ORANGE if i % 2 else '#d9651d')
for x in (-.62, .62):
    m.lathe('lamp', (x, -2.50, 2.93), [(.16, 0), (.25, .2), (.22, .24)], BRASS, seg=8, rot=rx(-90), metal=True); m.lathe('lamp', (x, -2.72, 2.93), [(.20, 0), (.12, .06)], WARM, seg=8, rot=rx(-90), glow=3)
m.slab('ramp', [(-2.6, .62), (-3.65, .10), (-3.65, 0), (-2.6, .46)], -1.0, 1.0, DARK)
for k in (.2, .5, .8): m.box('ramp', (0, lerp(-2.6, -3.65, k), lerp(.62, .10, k) + .03), (1.8, .14, .08), YEL, rot=rx(-26))
# ---- decks that fold out of the sides
for s, b in ((1, 'deck_l'), (-1, 'deck_r')):
    m.slab(b, cut(-1.75, .96, 2.35, 1.10, .04), s * 1.98, s * 3.62, '#c9b48c'); m.slab(b, cut(-1.85, .88, 2.45, 1.02, .04), s * 1.96, s * 3.68, ORANGE)
    for y in (-1.45, .3, 2.05): m.slab(b, [(s * 1.98, .90), (s * 1.98, .46), (s * 2.25, .46), (s * 3.45, .90)], y - .10, y + .10, DARK, axis='y')
    hazard(m, b, (s * 3.62, -1.85, 1.06), (s * 3.62, 2.45, 1.06), 8, (.16, 0, .14))
# scales: plate and a great dial
m.slab('deck_l', cut(2.1, -1.65, 3.5, -.45, .2), 1.08, 1.24, STEEL, axis='z', metal=True); m.slab('deck_l', cut(2.3, -1.45, 3.3, -.65, .15), 1.22, 1.28, DARK, axis='z')
m.tube([(2.85, .15, 1.1), (2.85, .1, 2.9)], [.20, .15], DARK, 'dial', seg=6)
tilt = rx(-math.degrees(math.atan2(.60, .80))) ; face = rx(90) * Pose(); q = rx(-53)
C = Vector((2.85, .0, 3.05))
m.lathe('dial', C - N * .16, [(.72, 0), (.82, .05), (.82, .20), (.70, .24)], BRASS, seg=14, rot=q, metal=True)
m.lathe('dial', C + N * .05, [(.68, 0), (.68, .05)], '#fff6e2', seg=14, rot=q)
U = Vector((0, .60, .80)); X = Vector((1, 0, 0))
for a in (-120, -80, -40, 0, 40, 80, 120):
    d = U * cos(math.radians(a)) + X * sin(math.radians(a)); m.box('dial', C + N * .11 + d * .54, (.09, .20, .04), '#e0462a' if a > 50 else BLACK, rot=Pose(q.q @ rz(-a).q))
m.bones['needle'] = (C + N * .13, C + N * .13 + U * .3, 'dial')
m.raw([C + N * .13 + p for p in (X * -.09, X * .09, U * .55, U * -.16, N * .05)], [[0, 4, 2], [4, 1, 2], [3, 4, 0], [3, 1, 4], [0, 2, 1, 3]], 'needle', '#e0462a')
# ---- hopper
m.lathe('hopper', (1.15, 1.35, 0), [(.42, 1.8), (.50, 2.5), (1.38, 3.75), (1.42, 4.2)], CREAM, seg=8, rot=None)
m.lathe('hopper', (1.15, 1.35, 0), [(1.42, 4.05), (1.54, 4.1), (1.54, 4.32), (1.30, 4.34)], ORANGE, seg=8)
for x in (.35, 1.95):
    for y in (.55, 2.15): m.box('hopper', (x, y, 2.85), (.17, .17, 1.8), DARK)
m.lathe('salt', (1.15, 1.35, 0), [(1.28, 4.30), (.85, 4.62), (.30, 4.95)], SALT, seg=8, jitter=.06)
for x, y, h, a in ((.7, 1.0, .5, 20), (1.6, 1.2, .45, -25), (1.2, 1.9, .4, 10)): m.spike('salt', (x, y, 4.35), (x + a * .01, y - .1, 4.6 + h), .22, '#ff9fc0', seg=5)
# ---- crane
m.box('crane', (-1.15, 1.75, 3.2), (.52, .52, 3.4), YEL, rot=None)
for z in (2.7, 3.5, 4.3): m.box('crane', (-1.15, 1.75, z), (.60, .60, .20), BLACK)
m.slab('crane', cut(1.15, 4.55, 2.6, 5.05, .1), -1.65, -.65, ORANGE); m.box('crane', (-1.15, 2.65, 4.85), (1.1, .5, .8), DARK)
m.box('crane', (-1.72, 1.35, 5.0), (.62, .85, .95), CREAM); m.box('crane', (-1.72, 1.33, 5.12), (.68, .70, .42), '#8fd0e0'); m.box('crane', (-1.72, 1.35, 5.53), (.80, 1.05, .14), 'TEAM')
J, T = Vector(JIB), Vector(TIP); D = (T - J).normalized(); H = Vector((0, -D.z, -D.y)) * -1
for x in (-.2, .2): m.tube([J + X * x, T + X * x * .5], [.10, .08], YEL, 'jib', seg=4)
m.tube([J + H * -.45 + D * .5, T - H * .02], [.09, .07], YEL, 'jib', seg=4)
for k in (.18, .38, .58, .78): m.box('jib', J.lerp(T, k) - H * .12 * (1 - k), (.48, .16, .34 * (1.2 - k)), BLACK, rot=rx(UP))
m.slab('jib', [(T.y + .22 * cos(pi * i / 4), T.z + .22 * sin(pi * i / 4)) for i in range(8)], T.x - .13, T.x + .13, STEEL)
m.tube([(T.x, T.y, T.z), (T.x, T.y, T.z - ROPE)], .05, BLACK, 'cable', seg=4)
h = T.z - ROPE; m.box('hook', (T.x, T.y, h - .02), (.32, .26, .34), ORANGE); m.tube([(T.x, T.y, h - .15), (T.x + .16, T.y, h - .32), (T.x, T.y, h - .48), (T.x - .17, T.y, h - .36)], [.07, .08, .07, .04], STEEL, 'hook', seg=5)
def crate(bone, x, y, z, s=.72):
    m.box(bone, (x, y, z + s * .4), (s, s, s * .8), WOOD); m.box(bone, (x, y, z + s * .4), (s * 1.06, s * .2, s * .84), ORANGE); m.lathe(bone, (x, y, 0), [(s * .46, z + s * .78), (s * .2, z + s * 1.15)], SALT, seg=5)
crate('box', T.x, T.y, h - 1.0); crate('crates', -2.80, .95, 1.1, .85); crate('crates', -2.95, 1.95, 1.1, .7)
m.slab('deck_r', cut(-3.45, -1.05, -2.25, .25, .25), 1.08, 1.15, YEL, axis='z'); m.slab('deck_r', cut(-3.32, -.92, -2.38, .12, .2), 1.13, 1.17, DARK, axis='z')      # where the Mules set down their boxes
for x, h in ((-.12, 3.5), (.16, 3.15)): m.tube([(x, 2.55, 2.0), (x, 2.55, h)], .13, DARK, 'hull', seg=6); m.tube([(x, 2.55, h - .1), (x, 2.55, h + .08)], .18, BRASS, 'hull', seg=6, metal=True)
m.box('hull', (0, 2.95, 1.35), (2.2, .12, .5), DARK); m.box('hull', (0, .25, 2.16), (.8, .7, .14), ORANGE)

# ---- poses
def rope(lift, k): return {'jib': rx(lift), 'cable': rx(-lift) * size(1, 1, k), 'hook': size(1, 1, 1 / k)}
SIDE = -37
F = {'crane': rz(SIDE), **rope(0, 1), 'needle': turn(N, 60), 'dial': Pose()}
P = {'hull': move(0, 0, .50), 'deck_l': ry(-90), 'deck_r': ry(90), 'ramp': rx(116), 'hopper': move(0, 0, -1.75), 'salt': size(.75, .75, .15) * move(0, 0, -.1),
     'crane': move(0, 0, -1.62), **rope(-UP + 1, .16), 'dial': rx(-88) * move(0, .9, .22), 'needle': turn(N, 60), 'crates': size(.001)}
P['dial'] = size(.001); 
W = {'hull': (.0, .16), 'deck_l': (.10, .32), 'deck_r': (.16, .38), 'ramp': (.22, .42), 'hopper': (.34, .60), 'salt': (.72, .92), 'crane': (.44, .74), 'jib': (.62, .90), 'cable': (.62, .90), 'hook': (.62, .90), 'dial': (.50, .70), 'crates': (.76, .92)}
def build(t):
    p = between(t, P, F, W); j = lerp(-UP + 1, 0, ramp(t, .62, .90)); k = lerp(.16, 1, ramp(t, .70, .95)); p.update(rope(j, k))
    p['needle'] = turn(N, 60 + 40 * bump(t, .72, .82, .98)); p['root'] = ry(.8 * sin(t * 60) * bump(t, .02, .15, .4))
    return p
def idle(t):
    p = {**F}; p['crane'] = rz(SIDE + 9 * wave(t)); p.update(rope(0, 1 + .06 * wave(t, 0, 2))); p['needle'] = turn(N, 60 + 7 * wave(t, 0, 2)); p['hull'] = size(1, 1, 1 + .004 * wave(t, 0, 2))
    return p
def work(t):
    p = {}; a = track(t, (0, SIDE), (.10, SIDE), (.26, SIDE), (.44, 76), (.66, 76), (.90, SIDE), (1, SIDE))
    k = track(t, (0, 1), (.13, 2.5), (.26, 1), (.48, .92), (.66, .9), (.9, 1), (1, 1)); l = track(t, (0, 0), (.26, 0), (.44, 9), (.66, 9), (.9, 0), (1, 0))
    p['crane'] = rz(a); p.update(rope(l, k)); on = ramp(t, .11, .14) * (1 - ramp(t, .56, .62)); p['box'] = size(on) * ry(110 * ramp(t, .50, .56))
    p['needle'] = turn(N, track(t, (0, 60), (.13, 60), (.2, -80), (.5, -40), (.62, 100), (.75, 45), (.85, 65), (1, 60)))
    p['salt'] = size(1 + .10 * bump(t, .54, .62, .95), 1 + .10 * bump(t, .54, .62, .95), 1 + .35 * bump(t, .54, .62, .98)); p['door'] = size(1, 1, 1 - .92 * bump(t, .25, .5, .8))
    p['hull'] = size(1, 1, 1 + .008 * wave(t, 0, 8)); return p
def walk(t):
    return merge(P, {'axle_f': rx(-360 * t), 'axle_r': rx(-360 * t), 'hull': move(0, 0, .03 * wave(t, 0, 4)) * rx(.7 * wave(t, 0, 2)) * ry(.6 * wave(t, .0, 2)), 'crane': rz(1.5 * wave(t, 0, 2))})
def drop(p, bone, mid, target, rot, k, arc=.5):
    """A part breaks off: at k = 1 its rest point `mid` lies at `target` (model space) and it is turned by `rot`."""
    h, _, par = m.bones[bone]; h = Vector(h); a = p.get(bone, Pose()); d = m.deltas(p, par)[par]; q = d.to_quaternion().inverted() @ rot.q
    to = d.inverted() @ Vector(target) - h - q @ Vector([x * s for x, s in zip(Vector(mid) - h, a.s)])
    p[bone] = Pose(a.q.slerp(q, k), a.loc.lerp(to, k) + Vector((0, 0, arc * 4 * k * (1 - k))), a.s)
    return p
def death(t):
    s = track(t, (0, 0), (.12, 1), (.24, -1), (.34, .6), (.45, 0)); k = ramp(t, .25, .62); e = ramp(t, .5, .85); j = -UP * 1.25 * ramp(t, .15, .6)
    p = {**F, 'hull': ry(2.5 * s) * ry(-9 * k) * rx(6 * k) * move(0, 0, -.50 * k), 'crane': rz(SIDE + 14 * k) * ry(-34 * e) * rx(-30 * e) * move(-.2 * e, 0, -1.3 * e), 'hopper': ry(58 * e) * rx(-14 * e) * move(.5 * e, -.1 * e, -.75 * e),
         'salt': size(1 + .06 * e, 1 + .06 * e, 1 - .1 * e) * move(.42 * e, 0, -.06 * e), 'deck_l': ry(24 * ramp(t, .35, .7)), 'deck_r': ry(-8 * ramp(t, .3, .55)), 'dial': ry(34 * ramp(t, .4, .75)) * rx(-20 * ramp(t, .4, .75)),
         'needle': turn(N, 60 - 700 * smooth(t)), 'door': ry(13 * k) * move(.05 * k, -.08 * k, -.25 * k), 'crates': ry(-20 * e) * move(-.15 * e, 0, 0), 'ramp': rx(-3 * k), 'axle_f': rx(5 * k)}
    p.update(rope(j, 1 - .55 * ramp(t, .15, .6)))
    return drop(p, 'lamp', (0, -1.42, 1.98), (.75, -2.75, .75), rz(24) * ry(30) * rx(-10), bounce(t, .2, .68), .9)
m.clip('idle', 4.0, idle); m.clip('work', 4.0, work); m.clip('walk', 2.8, walk, speed=2 * pi * .60 / 2.8); m.clip('build', 3.0, build); m.clip('death', 1.5, death)
m.done()
