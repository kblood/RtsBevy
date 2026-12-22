"""Bunkhouse: a wagon whose upper floor rises; bunks and washing lines fold out of its sides."""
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

m = Lean('bunkhouse', 'Bunkhouse', height=5.0, side='rig', about='Double-decker sleeping wagon: its bunks make room for more crew.')
SKIN, RED = '#c98a5e', '#d9472b'
m.bone('root', (0, 0, 0), (0, 0, .3)); m.bone('hull', (0, 0, .6), (0, 0, 1.2), 'root')
m.bone('axle_f', (0, -.95, .42), (.4, -.95, .42), 'root'); m.bone('axle_r', (0, .95, .42), (.4, .95, .42), 'root')
m.bone('upper', (0, 0, 1.8), (0, 0, 2.6), 'hull'); m.bone('roof', (0, 0, 2.85), (0, 0, 3.3), 'upper')
m.bone('bed1', (.92, .5, .92), (1.5, .5, .92), 'hull'); m.bone('bed2', (1.0, -.5, 2.0), (1.5, -.5, 2.0), 'upper'); m.bone('sleeper', (1.35, -.6, 2.15), (1.35, -.6, 2.5), 'bed2')
L0, L1 = Vector((-1.12, -1.15, 4.95)), Vector((1.12, 1.25, 4.95)); LA = math.degrees(math.atan2(L1.y - L0.y, L1.x - L0.x))
hang = lambda k: L0.lerp(L1, k) - Vector((0, 0, .30 * 4 * k * (1 - k)))
m.bone('zzz', (1.36, .05, 2.6), (1.36, .05, 3.0), 'bed2', hidden=True)
m.bone('line', (0, 0, 3.0), (0, 0, 3.6), 'roof')
for i, k in enumerate((.20, .52, .82)): m.bone(f'cloth{i + 1}', hang(k), hang(k) - Vector((0, 0, .5)), 'line')
m.bone('steps', (0, -1.45, .62), (0, -1.75, .1), 'hull'); m.bone('moon', (0, -1.86, 3.33), (0, -1.86, 3.8), 'roof'); m.bone('bed3', (-.92, .5, .92), (-1.5, .5, .92), 'hull'); m.bone('puff', (-.45, .95, 4.25), (-.45, .95, 4.5), 'roof', hidden=True)
m.bone('exit', (0, -2.1, 0), (0, -2.1, .3), 'root'); m.bone('lamp', (0, -1.6, 2.2), (0, -1.6, 2.5), 'upper')
# ---- wagon below
for b, y in (('axle_f', -.95), ('axle_r', .95)):
    for s in (1, -1): m.wheel(b, s * .92, y, .42, .42, .22, teeth=8)
m.slab('hull', cut(-1.45, .50, 1.45, .78, .08), -.84, .84, DARK)
m.slab('hull', cut(-1.42, .74, 1.42, 1.86, .06), -.88, .88, ORANGE)
m.box('hull', (0, 0, 1.80), (1.84, 2.92, .14), CREAM)
m.box('hull', (0, -1.44, 1.22), (.86, .08, 1.0), CREAM); m.box('hull', (0, -1.47, 1.18), (.64, .08, .90), 'TEAM'); m.box('hull', (0, -1.51, 1.42), (.32, .05, .24), WARM, glow=2)
m.slab('steps', [(-1.45, .66), (-1.70, .16), (-1.70, .02), (-1.45, .44)], -.42, .42, WOOD)
def window(b, x, y, z, w, h):
    s = 1 if x > 0 else -1
    m.box(b, (x, y, z), (.06, w + .20, h + .20), ORANGE if b == 'upper' else CREAM); m.box(b, (x + s * .03, y, z), (.06, w, h), WARM, glow=2)
window('hull', .89, -.80, 1.34, .52, .46); window('hull', -.89, -.75, 1.34, .52, .46); window('hull', -.89, .55, 1.34, .7, .46)
# ---- upper floor, it slides over the lower one
m.slab('upper', cut(-1.50, 1.84, 1.50, 2.88, .05), -.98, .98, CREAM)
m.slab('upper', [(-1.53, 1.84), (1.53, 1.84), (1.53, 2.02), (-1.53, 2.02)], -1.01, 1.01, ORANGE)
window('upper', .99, .85, 2.46, .62, .44)
for x in (-.48, .48): m.box('upper', (x, -1.51, 2.46), (.62, .06, .66), ORANGE); m.box('upper', (x, -1.54, 2.46), (.44, .06, .48), WARM, glow=2)
m.box('upper', (0, 0, 2.90), (1.8, 2.8, .06), BLACK)       # what one sees when the roof is gone: bunks
for x, y in ((-.5, .6), (.45, .7), (-.4, -.75)): m.box('upper', (x, y, 2.98), (.6, 1.0, .14), '#fff6e2'); m.box('upper', (x, y - .2, 3.03), (.66, .55, .14), YEL)
for y0, y1, c in ((-1.54, -.68, ORANGE), (-.56, .42, 'TEAM'), (.54, 1.54, ORANGE)): m.slab('roof', arch(0, 2.84, 1.22, 1.02), y0, y1, c, axis='y')
for y in (-1.60, -.62, .48, 1.60): m.slab('roof', arch(0, 2.84, 1.29, 1.10), y - .07, y + .07, CREAM, axis='y')
m.box('roof', (.50, 1.02, 3.76), (.62, .56, .10), '#ffd9a0', rot=ry(24) * rz(8))
m.tube([(-.45, .95, 3.4), (-.45, .95, 4.25)], .12, DARK, 'roof', seg=6); m.lathe('roof', (-.45, .95, 0), [(.24, 4.18), (.10, 4.38)], BRASS, seg=6, metal=True)
m.ball('puff', (-.45, .95, 4.60), .26, '#e8e6ea', seg=6, rings=4)
# a crescent moon as the sign of sleep
mo = [(.42 * cos(math.radians(a)), .42 * sin(math.radians(a))) for a in range(60, 301, 30)]; mi = [(.21 + .32 * cos(math.radians(a)), .32 * sin(math.radians(a))) for a in range(270, 89, -30)]
pts = mo + mi; n = len(mo); k = len(mi); q = rx(6) * ry(-18); MO = Vector((-.04, -1.86, 3.44))
f = [Vector((x, d, z)) for d in (-.09, .09) for x, z in mo + mi]; T = n + k
faces = []
for i in range(n - 1):
    a, b = n + k - 1 - round(i * (k - 1) / (n - 1)), n + k - 1 - round((i + 1) * (k - 1) / (n - 1))
    faces += [[i, a, b, i + 1] if a != b else [i, a, i + 1]]; faces += [[x + T for x in reversed(faces[-1])]]
for i in range(T): j = (i + 1) % T; faces.append([i, j, j + T, i + T])
m.slab('roof', arch(0, 2.88, 1.10, .96), -1.76, -1.66, '#2f3a5c', axis='y')
m.raw([MO + q.q @ v for v in f], faces, 'moon', '#ffe08a', glow=2)
# ---- bunks
def bed(b, x0, y0, y1, z, wool='TEAM'):
    s = 1 if x0 > 0 else -1; x1 = x0 + .78 * s; c = (x0 + x1) / 2; y = (y0 + y1) / 2
    m.box(b, (c, y, z), (.78, y1 - y0, .12), WOOD); m.box(b, (c, y, z + .12), (.68, y1 - y0 - .10, .14), '#fff6e2')
    m.box(b, (c, y - .24, z + .20), (.76, (y1 - y0) * .62, .14), wool, taper=.92); m.box(b, (c, y - .24 + (y1 - y0) * .29, z + .24), (.77, .16, .12), CREAM)
    m.box(b, (c, y1 - .25, z + .24), (.52, .32, .16), '#ffffff', taper=.8)
    m.box(b, (x1 - .03 * s, y0 + .03, z + .1), (.10, .10, .50), DARK); m.box(b, (x1 - .03 * s, y1 - .03, z + .1), (.10, .10, .50), DARK)
bed('bed1', .90, -.35, 1.45, .92, '#ef9a3c'); bed('bed3', -.90, -.35, 1.45, .92, YEL); bed('bed2', .98, -1.45, .35, 2.02)
m.ball('sleeper', (1.36, -.62, 2.26), (.30, .55, .20), 'TEAM', seg=7, rings=4); m.ball('sleeper', (1.36, .06, 2.40), .17, SKIN, seg=7, rings=5); m.spike('sleeper', (1.36, .12, 2.46), (1.52, .42, 2.52), .17, RED, seg=6)
for b, x, s, z, ys in (('bed1', .90, 1, .86, (-.2, 1.3)), ('bed3', -.90, -1, .86, (-.2, 1.3)), ('bed2', .98, 1, 1.96, (-1.3, .2))):
    for y in ys: m.slab(b, [(x, z), (x, z - .34), (x + s * .12, z - .34), (x + s * .66, z)], y - .05, y + .05, DARK, axis='y')
for dx, dz, k in ((0, 0, 1.0), (.34, .52, .66)):       # snores
    for px, pz, w, a in ((0, .17, .40, 0), (0, -.17, .40, 0), (0, 0, .44, -42)): m.box('zzz', (1.30 + dx + px * k, .05, 2.95 + dz + pz * k), (w * k, .10, .10 * k), '#ffffff', rot=ry(a), glow=1.5)
# ---- washing over the roof
for p in (L0, L1): m.tube([(p.x, p.y, 2.9), (p.x, p.y, 5.05)], .06, DARK, 'line', seg=4); m.box('line', (p.x, p.y, 5.0), (.42, .10, .10), DARK, rot=rz(LA + 90))
m.tube([hang(k) for k in (0, .2, .5, .8, 1)], .04, CREAM, 'line', seg=3)
R = rz(LA)
m.plate('cloth1', [(-.44, -.84), (.44, -.80), (.42, 0), (-.42, 0)], .10, 'TEAM', at=hang(.20), rot=R)
m.plate('cloth2', [(-.24, -.74), (.24, -.74), (.25, -.32), (.46, -.40), (.50, -.12), (.2, 0), (-.2, 0), (-.50, -.12), (-.46, -.40), (-.25, -.32)], .12, '#ffffff', at=hang(.52), rot=R)
c = hang(.82); m.box('cloth3', c - Vector((0, 0, .20)), (.52, .10, .40), RED, rot=R)
for x in (-.16, .16): m.box('cloth3', c + R.q @ Vector((x, 0, -.58)), (.20, .10, .44), RED, rot=R)

F = {}
P = {'hull': move(0, 0, .16), 'upper': move(0, 0, -.98), 'bed1': ry(-90), 'bed3': ry(90), 'bed2': ry(-90) * move(0, 0, .0), 'sleeper': size(.001), 'line': size(1, 1, .02), 'cloth1': size(.001), 'cloth2': size(.001), 'cloth3': size(.001), 'steps': rx(118), 'moon': size(.001)}
P['bed2'] = ry(-90) * size(.98)
W = {'hull': (.0, .12), 'upper': (.10, .42), 'steps': (.20, .36), 'bed1': (.38, .56), 'bed3': (.42, .60), 'bed2': (.46, .64), 'line': (.52, .68), 'cloth1': (.66, .78), 'cloth2': (.72, .84), 'cloth3': (.78, .90), 'moon': (.62, .80), 'sleeper': (.86, .97)}
def build(t): return merge(between(t, P, F, W), {'upper': move(0, 0, .10 * bump(t, .32, .42, .52)), 'moon': ry(200 * (1 - ramp(t, .70, .92)))})
AX = R.q @ Vector((1, 0, 0))
def flap(a, b=0): return Pose(Quaternion(AX, math.radians(a))) * rz(b)
def wash(t, a): return {'cloth1': flap(a * wave(t), a * .3 * wave(t, 0, 2)), 'cloth2': flap(a * 1.2 * wave(t), a * .8 * wave(t, 0, 2)), 'cloth3': flap(a * wave(t, 0, 2))}
def snore(t, n, a): return size(1, 1, 1 + a * (1 - cos(2 * pi * n * t)) / 2)
def zzz(t, n):
    u = (t * n) % 1; return move(.10 * sin(2 * pi * u), -.2 * u, .55 * u) * size(max(.001, 1.2 * min(1, 5 * u, 4 * (1 - u)))) * rx(38) * rz(-14)
def puff(t, n):
    u = (t * n) % 1; return move(.25 * u, .1 * u, .75 * u) * size(max(.001, 1.2 * sin(pi * u)))
def idle(t): return {**wash(t, 11), 'sleeper': snore(t, 1, .30), 'moon': ry(8 * wave(t)), 'puff': puff(t, 1), 'zzz': zzz(t, 1)}
def work(t): return {**wash(t, 18), 'sleeper': snore(t, 2, .5), 'moon': ry(16 * wave(t)), 'puff': puff(t, 2), 'zzz': zzz(t, 2), 'roof': size(1 + .03 * (1 - cos(4 * pi * t)) / 2, 1, 1 + .14 * (1 - cos(4 * pi * t)) / 2), 'upper': size(1, 1, 1 + .02 * (1 - cos(4 * pi * t)) / 2)}
def walk(t): return merge(P, {'axle_f': rx(-360 * t), 'axle_r': rx(-360 * t), 'hull': move(0, 0, .02 * wave(t, 0, 4)) * rx(1.0 * wave(t, 0, 2)) * ry(1.4 * wave(t, 0, 1)), 'upper': ry(.8 * wave(t, 0, 2))})
def drop(p, bone, mid, target, rot, k, arc=.5):
    """A part breaks off: at k = 1 its rest point `mid` lies at `target` (model space) and it is turned by `rot`."""
    h, _, par = m.bones[bone]; h = Vector(h); a = p.get(bone, Pose()); d = m.deltas(p, par)[par]; q = d.to_quaternion().inverted() @ rot.q
    to = d.inverted() @ Vector(target) - h - q @ Vector([x * s for x, s in zip(Vector(mid) - h, a.s)])
    p[bone] = Pose(a.q.slerp(q, k), a.loc.lerp(to, k) + Vector((0, 0, arc * 4 * k * (1 - k))), a.s)
    return p
def death(t):
    s = track(t, (0, 0), (.12, 1), (.25, -1), (.36, 0)); k = ramp(t, .22, .60); e = ramp(t, .45, .82)
    p = {'hull': ry(3 * s) * ry(9 * k) * move(0, 0, -.36 * k), 'upper': ry(5 * s) * ry(-16 * k) * rx(5 * k) * move(-.12 * k, 0, -.95 * k), 'bed1': ry(34 * k), 'bed3': ry(-14 * k), 'bed2': ry(48 * k), 'sleeper': size(1 - ramp(t, .1, .3)),
            'line': ry(-24 * e) * rx(24 * e) * size(1, 1, 1 - .3 * e), 'cloth1': flap(24 * s + 30 * e), 'cloth2': flap(30 * s + 34 * e), 'cloth3': flap(20 * s + 26 * e), 'steps': rx(-8 * k), 'moon': ry(-150 * e) * move(-.3 * e, 0, -.25 * e), 'axle_f': move(.12 * e, -.10 * e, 0) * ry(16 * e), 'puff': size(1.5 * bump(t, .4, .6, .95)) * move(0, 0, .5 * t)}
    return drop(p, 'roof', (0, 0, 2.86), (-2.0, -.25, .62), rz(24) * ry(-56) * rx(6), ramp(t, .3, .78) ** 2, .5)
m.clip('idle', 4.0, idle); m.clip('work', 3.0, work); m.clip('walk', 1.8, walk, speed=2 * pi * .42 / 1.8); m.clip('build', 3.0, build); m.clip('death', 1.5, death)
m.done()
