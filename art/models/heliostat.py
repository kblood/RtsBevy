"""Heliostat: a flower of mirrors that follows the sun with a burning core."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

POR, SHADE, GOLD, LEAD = '#f4f1ea', '#cfcad2', '#e8b64a', '#2b2e3c'
ICE = ['#f2fbff', '#cfe6f3', '#a6cbe2', '#7ea9ca']           # clear glass, lightest first


class Glass(Model):       # thrifty shapes for glass and porcelain: flat panes, rings, crystals, flat ends without a middle point
    def raw(self, verts, faces, weights, color, **kw):
        n = getattr(self, 'ends', 0); self.ends = 0
        if n:
            b = len(verts) - 1 - n; faces = [list(range(n, 0, -1))] + faces[n:-n] + [list(range(b, b + n))]
            faces = [[i - 1 for i in f] for f in faces]; verts = verts[1:-1]; weights = weights if isinstance(weights, str) else weights[1:-1]
        super().raw(verts, faces, weights, color, **kw)
    def lathe(self, bone, at, profile, color, seg=12, **kw):
        self.ends = seg; super().lathe(bone, at, profile, color, seg=seg, **kw)
    def tube(self, path, radii, color, bones, seg=6, **kw):
        self.ends = seg if kw.get('cap', True) else 0; super().tube(path, radii, color, bones, seg=seg, **kw)
    def band(self, bone, at, profile, color, seg=12, rot=None, **kw):
        """Lathe without its flat ends, for what is covered below and above."""
        q = rot.q if rot else Quaternion(); v = [Vector(at) + q @ Vector((r * cos(2 * pi * j / seg), r * sin(2 * pi * j / seg), h)) for r, h in profile for j in range(seg)]
        self.raw(v, [[i * seg + j, i * seg + (j + 1) % seg, (i + 1) * seg + (j + 1) % seg, (i + 1) * seg + j] for i in range(len(profile) - 1) for j in range(seg)], bone, color, **kw)
    def slab(self, bone, at, size3, color, rot=None, taper=1.0, **kw):
        q = rot.q if rot else Quaternion(); x, y, z = (s / 2 for s in size3); k = taper
        self.raw([Vector(at) + q @ Vector(p) for p in ((-x, -y, -z), (x, -y, -z), (x, y, -z), (-x, y, -z), (-x * k, -y * k, z), (x * k, -y * k, z), (x * k, y * k, z), (-x * k, y * k, z))],
                 [[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], bone, color, **kw)
    def pane(self, bone, pts, color, thick=.06, at=(0, 0, 0), rot=None, back=None, **kw):
        """A flat piece of glass from 3D points, counter-clockwise seen from its front."""
        q = rot.q if rot else Quaternion(); p = [Vector(at) + q @ Vector(a) for a in pts]; k = len(p)
        n = (p[1] - p[0]).cross(p[2] - p[0]).normalized() * thick / 2
        v = [a + n for a in p] + [a - n for a in p]; rear = [list(range(2 * k - 1, k - 1, -1))]; f = [list(range(k))] + [[i, k + i, k + (i + 1) % k, (i + 1) % k] for i in range(k)]
        self.raw(v, f if back else f + rear, bone, color, **kw)
        if back: self.raw([a - n for a in p][::-1], [list(range(k))], bone, back)
    def ring(self, bone, at, R, r, color, seg=20, rot=None, deep=None, a0=0, a1=360, **kw):
        """Ring lying flat around the local up axis, cut like a diamond: r is half its width, deep half its height."""
        q = rot.q if rot else Quaternion(); d = deep or r; full = a1 - a0 >= 360; n = seg if full else seg + 1; v = []
        for i in range(n):
            a = math.radians(a0 + (a1 - a0) * i / seg)
            v += [Vector(at) + q @ Vector((x * cos(a), x * sin(a), h)) for x, h in ((R - r, 0), (R, -d), (R + r, 0), (R, d))]
        f = [[4 * i + j, 4 * i + (j + 1) % 4, 4 * ((i + 1) % n) + (j + 1) % 4, 4 * ((i + 1) % n) + j] for i in range(seg) for j in range(4)]
        f = [x[::-1] for x in f]
        if not full: f += [[0, 1, 2, 3], [4 * seg + 3, 4 * seg + 2, 4 * seg + 1, 4 * seg]]
        self.raw(v, f, bone, color, **kw)
    def crystal(self, bone, at, r, h, color, seg=5, waist=.6, rot=None, **kw):
        """Double point; waist: where it is thickest, from below."""
        q = rot.q if rot else Quaternion(); z = h * (waist - .5)
        v = [Vector((0, 0, -h / 2))] + [Vector((r * cos(2 * pi * j / seg), r * sin(2 * pi * j / seg), z)) for j in range(seg)] + [Vector((0, 0, h / 2))]
        self.raw([Vector(at) + q @ p for p in v], [[0, 1 + (j + 1) % seg, 1 + j] for j in range(seg)] + [[1 + j, 1 + (j + 1) % seg, seg + 1] for j in range(seg)], bone, color, **kw)


def about(axis, a): return Pose(Quaternion(Vector(axis).normalized(), math.radians(a)))
def fly(t, a, b, off, spin=(0, 0, 0), s0=.4):
    """A piece that appears in the air and joins between times a and b."""
    k = ramp(t, a, b); j = 1 - k; s = ramp(t, a, a + (b - a) * s0)
    return rx(spin[0] * j) * ry(spin[1] * j) * rz(spin[2] * j) * move(off[0] * j, off[1] * j, off[2] * j) * size(s)
def fall(t, a, b, to, turn=(0, 0, 0), s=1.0):
    """A piece that breaks off at a and lies at b; it falls faster and faster."""
    k = clamp((t - a) / (b - a)); e = k * (2 - k)
    return rx(turn[0] * k) * ry(turn[1] * k) * rz(turn[2] * k) * move(to[0] * e, to[1] * e, to[2] * k * k) * size(lerp(1, s, k))


m = Glass('heliostat', 'Heliostat', height=4.2, side='vit', about='A flower of mirrors that turns with the sun and gathers its light.')
C, TILT = Vector((0, .1, 2.5)), rx(-36); AX = TILT.q @ Vector((0, 0, 1))
def L(x, y, z=0): return C + TILT.q @ Vector((x, y, z))

m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('base', (0, 0, 0), (0, 0, .3), 'root')
m.bone('stem', (0, 0, .3), (0, .2, 1.6), 'root')
m.bone('head', C, C + AX * .4, 'root')
for i in range(8):
    a = i * pi / 4; m.bone(f'petal{i}', L(.32 * cos(a), .32 * sin(a), .02), L(1.2 * cos(a), 1.2 * sin(a), .3), 'head')
m.bone('core', L(0, 0, .85), L(0, 0, 1.2), 'head')
for i in range(3):
    a = math.radians(90 + 120 * i); m.bone(f'leaf{i}', (.45 * cos(a), .45 * sin(a), .3), (1.2 * cos(a), 1.2 * sin(a), .9), 'base')
m.bone('lamp', (0, -.6, 2.9), (0, -.6, 3.2), 'head')
m.bone('exit', (0, -2.3, 0), (0, -2.6, 0), 'root')

m.band('base', (0, 0, 0), [(1.45, 0), (1.45, .16), (1.25, .26), (1.1, .26)], LEAD, seg=8, rot=rz(22.5))
m.ring('base', (0, 0, .24), 1.26, .09, GOLD, seg=8, rot=rz(22.5), metal=True)
m.band('base', (0, 0, .24), [(1.2, 0), (.42, .06)], LEAD, seg=8, rot=rz(22.5)); m.band('base', (0, 0, .2), [(.62, .06), (.52, .24), (.30, .5)], POR, seg=8, rot=rz(22.5))
for i in range(8):
    a, b = math.radians(45 * i - 19.5), math.radians(45 * i + 19.5)
    m.pane('base', [(1.16 * cos(a), 1.16 * sin(a), .29), (1.16 * cos(b), 1.16 * sin(b), .29), (.58 * cos(b), .58 * sin(b), .34), (.58 * cos(a), .58 * sin(a), .34)], '#dc9c30' if i % 2 else '#e4dfe0', thick=.06)
m.tube([(0, 0, .3), (0, .22, 1.0), (0, .30, 1.7), C - AX * .1], [.24, .17, .15, .22], POR, 'stem', seg=6)
m.tube([(0, .27, 1.3), (0, .28, 1.5)], .25, GOLD, 'stem', seg=6, metal=True)
for i in range(3):
    q = rz(90 + 120 * i)
    for s in (1, -1):
        pts = [(.35, 0, .32), (1.0, 0, .62), (1.5, 0, 1.15), (1.05, .42 * s, .85), (.6, .30 * s, .42)][::s]
        m.pane(f'leaf{i}', pts, '#8cc4e2' if s > 0 else '#6aabd2', thick=.07, rot=q, back='#4a86ad')
m.lathe('head', C, [(.18, -.16), (.42, -.04), (.46, .08), (.30, .14)], GOLD, seg=8, rot=TILT, metal=True)
for i in range(8):
    q = Pose(TILT.q @ rz(45 * i).q); b = f'petal{i}'; k = i % 2; o = 0 if k else .03
    r0, r1, r2, r3 = .36, .95, 1.36 + .06 * k, 1.68; w1, w2 = .33, .40
    z0, z1, z2, z3 = .04 + o, .14 + o, .32 + o, .56 + o
    for s in (1, -1):
        m.pane(b, [(r0, 0, z0), (r0, -.12, z0 + .02), (r1, -w1, z1 + .10), (r1, 0, z1)][::1] if s > 0 else [(r0, 0, z0), (r1, 0, z1), (r1, w1, z1 + .10), (r0, .12, z0 + .02)], '#e2f3fb' if s > 0 else '#b4d8ec', thick=.06, at=C, rot=q, metal=True)
        m.pane(b, [(r1, 0, z1), (r1, -w1, z1 + .10), (r2, -w2, z2 + .10), (r2, 0, z2)] if s > 0 else [(r1, 0, z1), (r2, 0, z2), (r2, w2, z2 + .10), (r1, w1, z1 + .10)], '#a9d2ea' if s > 0 else '#74aed4', thick=.06, at=C, rot=q, metal=True)
        m.pane(b, [(r2, 0, z2), (r2, -w2, z2 + .10), (r3, 0, z3)] if s > 0 else [(r2, 0, z2), (r3, 0, z3), (r2, w2, z2 + .10)], TEAM if k else GOLD, thick=.08, at=C, rot=q, metal=not k)
m.ball('core', L(0, 0, .85), .27, '#ffd23e', seg=8, rings=6, glow=4)
m.ring('core', L(0, 0, .85), .43, .06, GOLD, seg=12, rot=TILT, metal=True)
for i in range(3):
    a = i * 2 * pi / 3; m.tube([L(.3 * cos(a), .3 * sin(a), .08), L(.42 * cos(a), .42 * sin(a), .84)], .045, GOLD, 'core', seg=4, metal=True)




def petals(f): return {f'petal{i}': about(TILT.q @ Vector((-sin(i * pi / 4), cos(i * pi / 4), 0)), f(i)) for i in range(8)}     # + folds down, - folds up
def idle(t): return merge({'head': rz(16 * wave(t)) * rx(4 * wave(t, .25)), 'core': size(1 + .05 * wave(t, 0, 2))}, petals(lambda i: 3 * wave(t, i / 8)))
def work(t):
    s = 1 + .22 * (.5 + .5 * wave(t, .75, 3))
    return merge({'head': rz(30 * wave(t)) * rx(8 * wave(t, .25)), 'core': size(s) * about(AX, 120 * t)}, petals(lambda i: -14 - 16 * wave(t, .75 - .02 * (i % 2), 1)))
def build(t):
    j = 1 - ramp(t, 0, .18)
    p = {'base': move(0, 0, -.4 * j) * size(1 - j), 'stem': fly(t, .22, .42, (0, 0, 1.6), (0, 0, 180)), 'head': size(ramp(t, .36, .46)), 'core': fly(t, .84, 1, tuple(AX * 1.0), (0, 0, 120))}
    for i in range(3): a = math.radians(90 + 120 * i); p[f'leaf{i}'] = fly(t, .10 + .05 * i, .30 + .05 * i, (.3 * cos(a), .3 * sin(a), 1.4), (60, 0, 120))
    for i in range(8):
        a = i * pi / 4; o = TILT.q @ Vector((cos(a) * .7, sin(a) * .7, 1.5)); s = .42 + .045 * i
        p[f'petal{i}'] = fly(t, s, s + .20, tuple(o), (90, 60, 90))
    return merge(idle(0), p)
def death(t):
    p = {'stem': fall(t, .28, .9, (0, .15, 0), (74, 24, 0)), 'head': fall(t, .15, .72, (.1, -.15, -2.0), (37, 6, 35)), 'core': fall(t, .1, .7, (0, -.1, -.1), (30, 0, 0), .5)}
    for i in range(8):
        a = i * pi / 4; o = TILT.q @ Vector((cos(a) * .35, sin(a) * .35, .1)); k = ramp(t, .3, .85); p[f'petal{i}'] = fall(t, .1 + .03 * ((i * 3) % 8), .8 + .02 * i, tuple(o), (0, 0, 14 * (i % 3) - 12)) * about(TILT.q @ Vector((-sin(a), cos(a), 0)), (12 + 4 * (i % 3)) * k)
    for i in range(3): p[f'leaf{i}'] = fall(t, .45, .9, (0, 0, -.1), (0, 0, 25 - 20 * i), .9)
    return merge(idle(0), p)
m.clip('idle', 5.0, idle)
m.clip('work', 3.0, work)
m.clip('build', 3.0, build)
m.clip('death', 1.5, death)
m.done()
