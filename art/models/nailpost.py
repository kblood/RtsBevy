"""Nailpost: a cart that puts its legs down and lifts a twin nail gun with a drum of giant nails."""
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
def between(t, A, B, W):       # every bone goes from pose A to pose B in its own part of the time
    n = Pose(); out = {}
    for b in [*A, *(x for x in B if x not in A)]: out[b] = blend({b: A.get(b, n)}, {b: B.get(b, n)}, ramp(t, *W.get(b, (0, 1))))[b]
    return out

m = Lean('nailpost', 'Nailpost', height=3.15, side='rig', about='Gun tower on a cart: two barrels shoot iron nails out of a turning drum.')
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('base', (0, 0, .35), (0, 0, .6), 'root')
m.bone('axle_f', (0, -.40, .27), (.3, -.40, .27), 'root'); m.bone('axle_r', (0, .40, .27), (.3, .40, .27), 'root')
m.bone('legs_f', (0, -.30, .62), (0, -.60, .3), 'base'); m.bone('legs_r', (0, .30, .62), (0, .60, .3), 'base')
m.bone('post', (0, 0, .7), (0, 0, 1.4), 'base'); m.bone('turret', (0, 0, 1.55), (0, 0, 2.0), 'post')
m.bone('gun', (0, -.05, 1.90), (0, -.6, 1.90), 'turret'); m.bone('drum', (0, .34, 2.05), (0, .34, 2.4), 'turret')
m.bone('flag', (.33, .30, 2.55), (.33, .70, 2.55), 'turret'); m.bone('flash', (0, -1.36, 1.93), (0, -1.6, 1.93), 'gun', hidden=True)
m.bone('exit', (0, -1.1, 0), (0, -1.1, .3), 'root'); m.bone('lamp', (0, -.42, 2.22), (0, -.42, 2.4), 'turret')
# ---- cart
m.slab('base', cut(-.62, .34, .62, .74, .10), -.36, .36, ORANGE); m.slab('base', cut(-.66, .46, .66, .58, .04), -.40, .40, CREAM)
hazard(m, 'base', (-.32, -.65, .42), (.32, -.65, .42), 4, (0, .10, .15))
for b, y in (('axle_f', -.40), ('axle_r', .40)):
    for s in (1, -1): m.wheel(b, s * .47, y, .27, .27, .18, teeth=6)
for b, s in (('legs_f', -1), ('legs_r', 1)):
    for x in (1, -1):
        m.tube([(x * .24, s * .30, .66), (x * .46, s * .60, .52), (x * .58, s * .64, .08)], [.09, .10, .07], DARK, b, seg=5); m.box(b, (x * .58, s * .62, .05), (.28, .28, .10), YEL)
# ---- post and turret
m.lathe('post', (0, 0, 0), [(.30, .70), (.26, .80), (.21, 1.45)], STEEL, seg=8, metal=True)
for z in (.98, 1.24): m.lathe('post', (0, 0, 0), [(.30, z), (.29, z + .13)], BLACK if z < 1 else YEL, seg=8)
m.lathe('post', (0, 0, 0), [(.24, 1.42), (.42, 1.50), (.42, 1.60)], DARK, seg=10)
side = [(-.40, 1.62), (.42, 1.62), (.52, 1.80), (.46, 2.08), (.10, 2.20), (-.30, 2.16), (-.46, 1.95)]
m.slab('turret', side, -.34, .34, ORANGE)
for s in (1, -1): m.slab('turret', [(-.34, 1.68), (.36, 1.68), (.42, 1.82), (.36, 2.02), (.06, 2.11), (-.26, 2.08), (-.38, 1.93)], s * .33, s * .43, CREAM)
m.slab('turret', [(-.44, 2.10), (.04, 2.17), (.04, 2.29), (-.50, 2.22)], -.48, .48, 'TEAM')
for s in (1, -1):
    m.tube([(s * .20, -.05, 1.93), (s * .20, -1.22, 1.93)], [.14, .13], '#c3ced9', 'gun', seg=7, metal=True); m.tube([(s * .20, -1.14, 1.93), (s * .20, -1.36, 1.93)], [.19, .19], BLACK, 'gun', seg=7)
    m.box('gun', (s * .20, -.86, 1.93), (.35, .18, .35), YEL)
    m.spike('flash', (s * .20, -1.36, 1.93), (s * .20, -2.05, 1.93), .26, '#ffa02e', seg=5, glow=4)
m.box('gun', (0, -.40, 1.86), (.16, .30, .16), DARK)
# ---- drum of nails, heads up
m.lathe('drum', (0, .34, 0), [(.34, 1.98), (.38, 2.04), (.38, 2.26), (.34, 2.30)], BRASS, seg=12, metal=True)
for i in range(6):
    a = 2 * pi * i / 6; x, y = .245 * cos(a), .34 + .245 * sin(a)
    m.tube([(x, y, 2.24), (x, y, 2.45)], .045, STEEL, 'drum', seg=4); m.lathe('drum', (x, y, 0), [(.115, 2.44), (.115, 2.52)], '#d7dee6', seg=6, metal=True)
m.lathe('drum', (0, .34, 0), [(.10, 2.29), (.08, 2.40)], DARK, seg=6)
m.lathe('turret', (0, -.42, 2.32), [(.10, 0), (.14, .14)], BRASS, seg=7, rot=rx(-90), metal=True); m.lathe('turret', (0, -.55, 2.32), [(.12, 0), (.07, .05)], WARM, seg=7, rot=rx(-90), glow=3); m.box('turret', (0, -.36, 2.25), (.10, .10, .12), DARK)
m.tube([(-.40, .22, 1.9), (-.40, .22, 2.85)], .03, DARK, 'turret', seg=4); m.bones['flag'] = (Vector((-.40, .24, 2.72)), Vector((-.40, .6, 2.72)), 'turret')
m.plate('flag', [(0, -.13), (.42, 0), (0, .13)], .06, 'TEAM', at=(-.40, .23, 2.72), rot=rz(90))

# the head is a size larger than the cart: at fifty dots one has to see what it is and where it aims
HEAD, O, K = {'turret', 'gun', 'drum', 'flag', 'flash', 'lamp'}, Vector((0, 0, 1.52)), 1.22
def grown(p): return O + (Vector(p) - O) * K
m.v = [grown(v) if set(w) & HEAD else v for v, w in zip(m.v, m.w)]
for b in HEAD: m.bones[b] = (grown(m.bones[b][0]), grown(m.bones[b][1]), m.bones[b][2])

F = {}
P = {'base': move(0, 0, .08), 'legs_f': rx(150), 'legs_r': rx(-150), 'post': move(0, 0, -.72), 'gun': rx(0) * move(0, .34, 0), 'drum': move(0, -.0, -.22), 'flag': size(.001)}
P['legs_f'] = size(.9, .9, .9) * rx(152) * move(0, .02, .04); P['legs_r'] = size(.9, .9, .9) * rx(-152) * move(0, -.02, .04)
W = {'legs_f': (.05, .30), 'legs_r': (.12, .37), 'base': (.25, .42), 'post': (.38, .72), 'gun': (.66, .84), 'drum': (.74, .92), 'flag': (.84, .98)}
def build(t):
    p = between(t, P, F, W); return merge(p, {'drum': rz(360 * ramp(t, .72, .99)), 'post': move(0, 0, .06 * bump(t, .62, .72, .80)), 'gun': rx(6 * bump(t, .8, .86, .95))})
def idle(t): return {'flag': rz(16 * wave(t, 0, 2)), 'gun': rx(2.5 * wave(t)), 'drum': rz(4 * wave(t, 0, 1)), 'post': size(1, 1, 1 + .008 * wave(t, 0, 2))}
def work(t): return {'flag': rz(20 * wave(t, 0, 2)), 'drum': rz(360 * t), 'gun': move(0, .06 * (1 - cos(4 * pi * t)) / 2, 0), 'post': size(1, 1, 1 + .015 * wave(t, 0, 2))}
def walk(t): return merge(P, {'axle_f': rx(-360 * t), 'axle_r': rx(-360 * t), 'base': move(0, 0, .018 * wave(t, 0, 3)) * rx(1.6 * wave(t, 0, 2)) * ry(1.2 * wave(t, 0, 1))})
def attack(t):
    k = track(t, (0, 0), (.14, -.05), (.20, 1), (.55, .25), (1, 0))
    return {'gun': move(0, .24 * k, 0) * rx(5 * k), 'post': rx(4.5 * k), 'drum': rz(360 * ramp(t, .24, .95)), 'flash': size(1.25 * bump(t, .13, .19, .36)), 'flag': rz(22 * wave(t) * (1 - t)), 'lamp': Pose()}
def death(t):
    s = track(t, (0, 0), (.12, 1), (.25, -1), (.36, 0)); k = ramp(t, .22, .62); e = ramp(t, .45, .8); q = e + .10 * bump(t, .78, .86, .96)
    return {'base': ry(4 * s) * ry(12 * k) * move(0, 0, -.22 * k), 'post': ry(74 * k * k) * move(.05 * k, 0, -.12 * e), 'turret': ry(18 * e) * rz(-24 * e), 'gun': rx(-20 * q), 'drum': move(.32 * e, .22 * e, -.05 * e) * ry(24 * e) * rz(240 * e), 'legs_f': rx(20 * k), 'legs_r': rx(-14 * k),
            'axle_f': move(-.16 * e, -.10 * e, -.0) * ry(-28 * e), 'axle_r': move(0, .08 * e, 0), 'flag': rz(40 * s)}
m.clip('idle', 3.0, idle); m.clip('work', 1.2, work); m.clip('walk', 1.1, walk, speed=2 * pi * .27 / 1.1); m.clip('build', 3.0, build); m.clip('death', 1.5, death)
m.clip('attack_a', .7, attack); m.attack('attack_a', 'Nails', 'projectile', .13, 12, '#d7dee6', bone='gun', at=grown((0, -1.38, 1.93)), about='Two iron nails at once.')
m.done()
