"""Glow Pump: a nodding pump over a vent, with a glass tank that fills with Glow."""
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

m = Lean('gluepump', 'Glow Pump', height=4.6, side='rig', about='Nodding pump that sits down over a vent and draws the Glow into a glass tank.')
GAS = '#7dffb4'; PIV = Vector((0, .35, 3.15)); HX, CX = -1.55, 1.30; CR = Vector((0, 1.30, 1.45)); RC = .34; AR = CX - .35     # pivot, crank centre, crank arm, beam arm
m.bone('root', (0, 0, 0), (0, 0, .3)); m.bone('hull', (0, 0, .5), (0, 0, .9), 'root')
m.bone('axle_f', (0, -1.05, .36), (.4, -1.05, .36), 'root'); m.bone('axle_r', (0, 1.10, .36), (.4, 1.10, .36), 'root')
m.bone('legs', (0, 0, .55), (0, 0, .2), 'hull')
m.bone('frame', (0, .35, .75), (0, .35, 1.8), 'hull'); m.bone('beam', PIV, PIV + Vector((0, 0, .4)), 'frame')
m.bone('crank', CR, CR + Vector((0, 0, .4)), 'hull'); m.bone('rod', CR + Vector((0, 0, RC)), CR + Vector((0, 0, RC + .5)), 'crank')
m.bone('string', (0, -1.30, 2.9), (0, -1.30, 2.4), 'hull'); m.bone('cap', (0, -1.05, .30), (0, -1.05, .8), 'hull')
m.bone('gas', (1.08, .45, .95), (1.08, .45, 1.7), 'hull'); m.bone('tank', (1.08, .45, .8), (1.08, .45, 1.5), 'hull')
m.bone('puff1', (0, -1.05, .8), (0, -1.05, 1.1), 'root', hidden=True); m.bone('puff2', (0, -1.05, .8), (0, -1.05, 1.1), 'root', hidden=True)
m.bone('exit', (0, -2.1, 0), (0, -2.1, .3), 'root'); m.bone('lamp', (0, -1.05, 1.0), (0, -1.05, 1.3), 'root')
WY = -1.30
# ---- skid on wheels
for b, y in (('axle_f', -1.05), ('axle_r', 1.10)):
    for s in (1, -1): m.wheel(b, s * .80, y, .36, .36, .20, teeth=8)
for s in (1, -1): m.slab('hull', cut(-1.62, .46, 1.65, .74, .06), s * .42, s * .66, ORANGE)
m.box('hull', (0, 1.02, .62), (1.0, 1.2, .24), DARK); m.box('hull', (0, -.35, .62), (.9, .22, .22), DARK)
hazard(m, 'hull', (-.66, 1.66, .60), (.66, 1.66, .60), 4, (0, .12, .28))
for x in (-1, 1):
    for y in (-.15, .15): pass
    m.tube([(x * .60, -.10, .62), (x * 1.42, -.10, .50), (x * 1.50, -.10, .05)], [.10, .11, .08], DARK, 'legs', seg=5); m.box('legs', (x * 1.48, -.10, .06), (.40, .46, .12), YEL)
# ---- vent collar
m.lathe('cap', (0, WY + .22, 0), [(.62, .0), (.62, .16), (.42, .42), (.30, .46)], STEEL, seg=10, metal=True); m.lathe('cap', (0, WY + .22, 0), [(.33, .44), (.27, .56)], GAS, seg=8, glow=3)
m.lathe('cap', (0, WY, 0), [(.15, .40), (.15, 1.0), (.22, 1.02), (.22, 1.14)], BRASS, seg=7, metal=True)
m.tube([(0, WY, .25), (0, WY, 2.95)], .055, STEEL, 'string', seg=5, metal=True); m.box('string', (0, WY, 1.85), (.26, .20, .14), YEL)
m.tube([(.12, WY, .85), (.66, WY + .1, .85), (1.08, -.55, .85), (1.08, .05, 1.0)], .10, BRASS, 'cap', seg=6, metal=True)
# ---- A-frame and beam
for x in (.16, -.16):
    for y in (-.45, 1.10): m.tube([(x * 3.2, y, .72), (x * 1.2, PIV.y, PIV.z)], [.11, .09], CREAM, 'frame', seg=4)
m.box('frame', (0, .33, 1.75), (.72, .92, .12), DARK); m.box('frame', (0, PIV.y, PIV.z), (.62, .30, .30), DARK)
m.slab('beam', [(-1.35, 3.20), (1.42, 3.22), (1.42, 3.46), (.35, 3.62), (-1.35, 3.50)], -.22, .22, ORANGE)
for y in (-.75, -.2): m.box('beam', (0, y, 3.37), (.47, .24, .44), CREAM)
m.slab('beam', [(HX + .28, 2.62), (HX + .02, 2.72), (HX - .08, 3.10), (HX + .0, 3.55), (HX + .24, 3.90), (HX + .62, 3.86), (HX + .62, 3.10)], -.34, .34, 'TEAM')       # the horse head
for s in (1, -1): m.box('beam', (s * .35, HX + .30, 3.46), (.08, .26, .26), '#ffffff'); m.box('beam', (s * .39, HX + .26, 3.44), (.06, .14, .15), BLACK); m.spike('beam', (s * .22, HX + .52, 3.80), (s * .44, HX + .80, 4.28), .21, CREAM, seg=4)
m.box('beam', (0, 1.40, 3.30), (.50, .34, .34), DARK)
# ---- engine, crank with weights, connecting rod
m.box('hull', (0, 1.22, 1.02), (.56, .66, .66), YEL, taper=.85); m.tube([(-.60, CR.y, CR.z), (.60, CR.y, CR.z)], .10, STEEL, 'hull', seg=6)
for s in (1, -1):
    m.slab('crank', [(CR.y - .11, CR.z + RC + .1), (CR.y + .11, CR.z + RC + .1), (CR.y + .16, CR.z), (CR.y + .38, CR.z - .28), (CR.y + .26, CR.z - .52), (CR.y - .26, CR.z - .52), (CR.y - .38, CR.z - .28), (CR.y - .16, CR.z)], s * .36, s * .52, BRASS)
RT = (0, CX, 3.24); m.tube([(0, CR.y, CR.z + RC), RT], .075, STEEL, 'rod', seg=5); m.tube([(-.50, CR.y, CR.z + RC), (.50, CR.y, CR.z + RC)], .07, DARK, 'rod', seg=5)
# ---- glass tank with the Glow in it
m.lathe('tank', (1.08, .45, 0), [(.46, .62), (.60, .70), (.60, .92)], DARK, seg=10)
m.lathe('gas', (1.08, .45, 0), [(.50, .92), (.56, 1.1), (.56, 1.95), (.38, 2.22)], GAS, seg=10, glow=2.2)
for a in range(0, 360, 90): x, y = .57 * cos(math.radians(a + 45)), .57 * sin(math.radians(a + 45)); m.box('tank', (1.08 + x, .45 + y, 1.52), (.12, .12, 1.3), CREAM)
m.lathe('tank', (1.08, .45, 0), [(.38, 2.18), (.38, 2.32), (.24, 2.48), (.14, 2.50)], 'TEAM', seg=10); m.lathe('tank', (1.08, .45, 0), [(.12, 2.46), (.12, 2.62)], BRASS, seg=6, metal=True)
m.box('hull', (.85, .45, .64), (.7, .7, .14), DARK)
# tool box and spare barrel on the other side
m.tube([(-1.02, .10, .92), (-1.02, 1.05, .92)], .34, CREAM, 'hull', seg=9); m.tube([(-1.02, .32, .92), (-1.02, .48, .92)], .37, ORANGE, 'hull', seg=9); m.tube([(-1.02, .68, .92), (-1.02, .84, .92)], .37, ORANGE, 'hull', seg=9); m.box('hull', (-.86, .57, .62), (.6, .8, .12), DARK)
for i in (1, 2): m.ball(f'puff{i}', (0, WY + .22, .8), .24, GAS, seg=6, rings=4, glow=2.5)

ROD = (Vector(RT) - (CR + Vector((0, 0, RC)))).length
def pump(a):
    """The four-bar linkage: crank angle a (degrees) -> beam, rod and string. Zero is the rest pose."""
    c = CR + Vector((0, sin(math.radians(a)) * RC, cos(math.radians(a)) * RC)); arm = Vector(RT) - PIV; b = 0.0
    for _ in range(12):       # turn the beam until the rod has its length
        f = lambda b: (PIV + rx(b).q @ arm - c).length - ROD
        b -= f(b) / (f(b + .5) - f(b - .5)) if abs(f(b)) > 1e-5 else 0
    e = PIV + rx(b).q @ arm; d = e - c; tilt = math.degrees(math.atan2(d.y, d.z)); y0 = WY - PIV.y
    return {'crank': rx(a), 'rod': rx(tilt - a), 'beam': rx(b), 'string': move(0, 0, -math.radians(b) * y0)}
A0 = 90; START = pump(A0)
def puffs(t, n, r=1.0):
    out = {}
    for i in (1, 2): u = (t * n + i * .5) % 1; out[f'puff{i}'] = move(.18 * sin(6 * u + i), -.05, 1.7 * u) * size(max(.001, r * sin(pi * u) ** .7 if 0 < u < 1 else .001))
    return out
F = {**START}
P = {'hull': move(0, 0, .14), 'legs': size(.45, .8, .8) * move(0, 0, .16), 'frame': size(1, 1, .5), 'beam': size(1, 1, 2), 'crank': rx(90), 'rod': size(.001), 'string': size(1, 1, .02) * move(0, 0, -1.3), 'cap': size(.8) * move(0, 0, .28), 'gas': size(1, 1, .02), 'tank': move(0, 0, 0)}
W = {'legs': (.05, .25), 'hull': (.16, .32), 'cap': (.24, .38), 'frame': (.34, .60), 'beam': (.60, .76), 'rod': (.62, .76), 'string': (.60, .76), 'gas': (.74, .97)}
def build(t):
    p = between(t, P, F, W); k = p['frame'].s.z; p['beam'].s = Vector((1, 1, 1 / k)); return p
def pose0(t, n): return pump(A0 + 360 * n * t)
def idle(t): return {**pose0(t, 1), **puffs(t, 1, .55), 'gas': size(1, 1, 1 - .05 * (1 - cos(2 * pi * t)) / 2)}
def work(t): return {**pose0(t, 1), **puffs(t, 1, 1.1), 'gas': size(1, 1, 1 - .22 * (1 - cos(2 * pi * t)) / 2), 'tank': size(1 + .025 * wave(t, 0, 2)), 'hull': rx(.9 * wave(t)), 'cap': size(1 + .05 * (1 - cos(4 * pi * t)) / 2)}
def walk(t): return merge(P, {'axle_f': rx(-360 * t), 'axle_r': rx(-360 * t), 'hull': move(0, 0, .02 * wave(t, 0, 4)) * rx(1.1 * wave(t, 0, 2)) * ry(1.2 * wave(t, 0, 1))})
def death(t):
    s = track(t, (0, 0), (.12, 1), (.25, -1), (.36, 0)); k = ramp(t, .22, .62); e = ramp(t, .45, .82); st = START
    return merge(F, {'hull': ry(2.5 * s) * ry(-5 * k) * move(0, 0, -.16 * k), 'frame': rx(3 * s) * ry(-34 * e) * rx(-8 * k) * move(0, 0, -.5 * e), 'beam': rx(-26 * k) * rz(10 * e), 'rod': rx(100 * e), 'string': rx(12 * k) * ry(-28 * e) * move(0, 0, -.5 * e), 'crank': rx(60 * e),
            'tank': ry(30 * e) * move(.12 * e, 0, -.12 * e), 'gas': size(1 + .5 * bump(t, .3, .45, .7), 1 + .5 * bump(t, .3, .45, .7), 1 - .97 * ramp(t, .4, .7)) * ry(24 * e), 'cap': ry(8 * k), 'axle_f': move(.10 * e, -.06 * e, 0) * ry(18 * e), 'puff1': size(2.6 * bump(t, .3, .5, .95)) * move(.9, 1.3, .6 + t), 'puff2': size(1.8 * bump(t, .4, .6, .98)) * move(0, .2, t)})
m.clip('idle', 4.0, idle); m.clip('work', 1.6, work); m.clip('walk', 1.6, walk, speed=2 * pi * .36 / 1.6); m.clip('build', 3.0, build); m.clip('death', 1.5, death)
m.done()
