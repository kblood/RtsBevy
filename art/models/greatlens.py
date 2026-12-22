"""Great Lens: main building of the Vitrine. A lens floats between two porcelain horns and melts the pool below it."""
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


m = Glass('greatlens', 'Great Lens', height=7.6, side='vit', about='A lens that floats between two horns and melts sand and salt into glass.')
C, TILT = Vector((0, .5, 5.0)), rx(-34); AX = TILT.q @ Vector((0, 0, 1))
def L(x, y, z=0): return C + TILT.q @ Vector((x, y, z))        # a point in the frame of the lens

m.bone('root', (0, 0, 0), (0, 0, .3))
m.bone('base', (0, 0, 0), (0, 0, .4), 'root')
m.bone('floor_a', (0, 0, .4), (0, 0, .7), 'root')
m.bone('floor_b', (0, 0, .4), (0, 0, .7), 'root')
m.bone('pool', (0, 0, .5), (0, 0, .8), 'base')
m.bone('swirl', (0, 0, .56), (0, 0, .8), 'pool')
m.bone('gob', (0, -.95, .55), (0, -.95, 1.2), 'pool', hidden=True)
m.bone('gems', (0, 0, 1.4), (0, 0, 1.9), 'root')
m.bones_lr('horn', (2.95, .7, .4), (3.2, .6, 2.4), 'root')
m.bone('ring', C, C + AX * .6, 'root')
for i in range(4):
    a = pi / 4 + i * pi / 2; m.bone(f'lens{i}', L(cos(a), sin(a)), L(cos(a), sin(a), .5), 'ring')
m.bone('halo', C, C + AX * .5, 'ring')
m.bone('beam', (0, .28, 4.7), (0, 0, 3.7), 'root')
m.bone('orb', (0, 0, 1.0), (0, 0, 1.6), 'root')
m.bone('lamp', (0, 0, 1.6), (0, 0, 1.9), 'root')
m.bone('exit', (0, -4.3, 0), (0, -4.6, 0), 'root')

# ---- terrace: a rose window lying on the ground
m.band('base', (0, 0, 0), [(3.6, 0), (3.62, .22), (3.42, .36), (2.2, .37)], LEAD, seg=12, rot=rz(15))
m.ring('base', (0, 0, .36), 3.42, .10, GOLD, seg=12, rot=rz(15), metal=True)
def sector(bone, i, n, r0, r1, z, color, gap=.05, **kw):
    a, b = 2 * pi * (i - .5) / n, 2 * pi * (i + .5) / n; g0, g1 = gap / r0, gap / r1
    m.pane(bone, [(r1 * cos(a + g1), r1 * sin(a + g1), z), (r1 * cos(b - g1), r1 * sin(b - g1), z), (r0 * cos(b - g0), r0 * sin(b - g0), z), (r0 * cos(a + g0), r0 * sin(a + g0), z)], color, thick=.10, **kw)
for i in range(12):
    sector('floor_a' if i % 2 else 'floor_b', i, 12, 2.32, 3.32, .43, TEAM if i % 3 == 1 else '#dcd6d8' if i % 3 == 0 else '#6fb0d6', gap=.08)
m.band('base', (0, 0, .3), [(2.34, 0), (2.26, .34), (1.96, .36), (1.90, .1)], POR, seg=12, rot=rz(15))
m.ring('base', (0, 0, .68), 2.1, .11, GOLD, seg=12, rot=rz(15), deep=.06, metal=True)
m.lathe('pool', (0, 0, .4), [(1.95, 0), (1.95, .12)], '#f4540c', seg=12, rot=rz(15), glow=2)
for i in range(3):                                             # ripples in the melt
    for r, a, b, w in ((1.52, 0, 75, .11), (.98, 55, 145, .12)): m.ring('swirl', (0, 0, .54), r, w, '#ffc832', seg=5, deep=.04, a0=120 * i + a, a1=120 * i + b, glow=2)
m.lathe('swirl', (0, 0, .52), [(.42, 0), (.34, .06)], '#ffc832', seg=6, glow=2)
m.band('gob', (0, -.95, .5), [(.80, 0), (.42, .30), (.62, .75), (.74, 1.1), (.60, 1.5), (.24, 1.72), (.02, 1.78)], '#ff7a22', seg=8, color2='#f4fcff', shade=0)
for i in range(3): m.slab('base', (0, -3.42 - .1 * i, .28 - .1 * i), (1.7 + .2 * i, .34, .12), POR if i % 2 == 0 else GOLD)

# ---- horns
P = [(2.95, .7, .3), (3.35, .7, 1.5), (3.42, .65, 3.0), (3.2, .55, 4.6), (2.95, .3, 5.9), (2.55, .1, 7.0)]
m.tube(P, [(.36, .5), (.34, .46), (.30, .40), (.24, .32), (.16, .22), (.02, .03)], POR, 'horn_l', seg=6, mirror=True)
for z, i, r in ((.0, 1, .43), (.0, 3, .33)):
    m.tube([Vector(P[i]) + Vector((0, 0, -.1)), Vector(P[i]) + Vector((0, 0, .1))], [(r, r * 1.3)] * 2, GOLD, 'horn_l', seg=6, mirror=True, metal=True)
m.pane('horn_l', [(3.45, .15, 1.2), (3.55, .28, 2.9), (3.2, .22, 2.6), (3.05, .15, 1.2)], TEAM, thick=.06, mirror=True)
m.crystal('horn_l', (3.18, .2, 4.5), .16, .6, '#ffc832', glow=2, mirror=True)

# ---- the lens: ground rings of glass, both sides, in four quarters
N, R = 24, [0, .42, 1.05, 1.62, 2.12]; H = [.52, .48, .36, .22, .10]
LENS = [('#fff2c0', '#fff2c0'), ('#c4e6f6', '#a4d3ec'), ('#7fbfe2', '#5fa5d0'), ('#4a8fc4', '#3b79b0')]
for j in range(N):
    bone = f'lens{j * 4 // N}'; a, b = 2 * pi * j / N, 2 * pi * (j + 1) / N
    for i in range(4):
        for s in (1, -1):
            up = .07 if i % 2 else 0
            q = [L(R[i + 1] * cos(a), R[i + 1] * sin(a), s * H[i + 1]), L(R[i + 1] * cos(b), R[i + 1] * sin(b), s * H[i + 1])]
            q += [L(R[i] * cos(b), R[i] * sin(b), s * (H[i] + up)), L(R[i] * cos(a), R[i] * sin(a), s * (H[i] + up))] if i else [L(0, 0, s * H[0])]
            col = LENS[i][(j // 2 + i) % 2] if s > 0 else LENS[i][1]
            m.raw(q, [list(range(len(q)))[::s]], bone, col, shade=.04, **(dict(glow=2) if i == 0 else {}))
for i in range(4):
    a = i * pi / 2 + .03
    b = f'lens{i}'; m.tube([L(.45 * cos(a), .45 * sin(a), .54), L(1.2 * cos(a), 1.2 * sin(a), .44), L(2.1 * cos(a), 2.1 * sin(a), .16)], .055, LEAD, b, seg=4)
    m.tube([L(1.05 * cos(a + pi / 4), 1.05 * sin(a + pi / 4), .46), L(2.1 * cos(a + pi / 4), 2.1 * sin(a + pi / 4), .16)], .045, LEAD, b, seg=4)
    m.ring(b, L(0, 0, .52), .44, .06, GOLD, seg=6, rot=TILT, deep=.05, a0=90 * i, a1=90 * i + 90, metal=True); m.ring(b, L(0, 0, .43), 1.05, .05, LEAD, seg=6, rot=TILT, deep=.04, a0=90 * i, a1=90 * i + 90)
m.ring('ring', C, 2.28, .19, GOLD, seg=24, rot=TILT, deep=.26, metal=True)
m.ring('halo', C, 2.66, .10, TEAM, seg=24, rot=TILT, deep=.10)
for i in range(6):
    a = i * pi / 3; m.crystal('halo', L(2.66 * cos(a), 2.66 * sin(a)), .16, .5, GOLD, seg=4, rot=TILT, metal=True)
m.tube([(0, .28, 4.5), (0, -.1, 2.6), (0, -.6, .55)], [.30, .15, .06], '#fff2c0', 'beam', seg=6, glow=2)
for i in range(3):
    a = pi / 2 + i * 2 * pi / 3; m.crystal('orb', (2.75 * cos(a), 2.75 * sin(a), 1.6), .24, 1.0, '#8fd0f0')


# ---- four posts in the corners of the square: the three colours of the Vitrine, and white
for i, (x, y, c) in enumerate(((-1, -1, '#ff4438'), (1, -1, '#3f8cff'), (1, 1, '#ffc832'), (-1, 1, '#fff2c0'))):
    b = 'floor_a' if i % 2 else 'floor_b'; p = Vector((2.98 * x, 2.98 * y, 0))
    m.band(b, p, [(.62, 0), (.60, .2), (.30, .34), (.24, .95), (.40, 1.15)], POR, seg=6); m.ring(b, p + Vector((0, 0, 1.15)), .36, .11, GOLD, seg=6, deep=.08, metal=True)
    m.crystal('gems', p + Vector((0, 0, 1.78)), .30, 1.2, c, seg=5, waist=.42, glow=2)


def idle(t):
    return {'ring': rx(3 * wave(t)) * move(0, 0, .10 * wave(t, .25)), 'halo': about(AX, 60 * t), 'swirl': rz(120 * t), 'pool': size(1, 1, 1 + .1 * wave(t)),
            'beam': size(1 + .12 * wave(t, 0, 2), 1 + .12 * wave(t, 0, 2), 1), 'orb': rz(120 * t) * move(0, 0, .12 * wave(t))}
def work(t):
    g = bump(t, .1, .62, .92); w = 2.1 + .6 * wave(t, 0, 3)
    p = {'ring': rx(6 * wave(t)) * move(0, 0, .16 * wave(t, .25)), 'halo': about(AX, 120 * t), 'swirl': rz(240 * t), 'beam': size(w, w, 1),
         'orb': rz(240 * t) * move(0, 0, .5 * g + .1), 'gob': size(g * (1.05 + .1 * wave(t, 0, 3)), g * (1.05 + .1 * wave(t, 0, 3)), g * (1.15 - .15 * wave(t, 0, 3))), 'gems': size(1, 1, 1.15 + .25 * wave(t, 0, 3))}
    for i in range(4): p[f'lens{i}'] = Pose(loc=AX * (.05 + .05 * wave(t, i / 4, 2)))
    return p
def build(t):
    j = 1 - ramp(t, 0, .16)
    p = {'base': move(0, 0, -.45 * j) * size(1 - j), 'floor_a': fly(t, .08, .28, (0, 0, 1.6), (0, 0, 60)), 'floor_b': fly(t, .16, .36, (0, 0, 2.0), (0, 0, -60)),
         'pool': size(ramp(t, .28, .42)), 'horn_l': fly(t, .24, .50, (.2, -.6, 3), (0, 25, 60)), 'horn_r': fly(t, .30, .56, (-.2, -.6, 3), (0, -25, -60)),
         'ring': fly(t, .45, .68, (0, 0, 2.2), (0, 0, 180)), 'halo': fly(t, .80, .97, tuple(AX * 1.6)), 'beam': size(ramp(t, .93, 1), ramp(t, .93, 1), ramp(t, .88, .97)),
         'orb': fly(t, .74, 1, (0, 0, 2), (0, 0, 200))}
    p['gems'] = size(ramp(t, .84, .88), ramp(t, .84, .88), ramp(t, .84, .98))
    for i in range(4):
        a = pi / 4 + i * pi / 2; o = TILT.q @ Vector((cos(a) * 1.5, sin(a) * 1.5, 2.0)); p[f'lens{i}'] = fly(t, .55 + .07 * i, .73 + .07 * i, tuple(o), (120, 90 - 60 * i, 0))
    return merge(idle(0), p)
def death(t):
    p = {'ring': fall(t, .22, .80, (0, -.9, -4.05), (26, 5, 0)), 'halo': fall(t, .10, .6, (.2, -.3, .1), (0, 9, 30)), 'beam': size(1 - ramp(t, 0, .15)),
         'horn_l': fall(t, .32, .92, (-.1, .1, -.15), (-14, -88, 0)), 'horn_r': fall(t, .40, 1, (.1, -.4, -.12), (12, 86, 0)),
         'pool': size(1 - .45 * ramp(t, .3, 1), 1 - .45 * ramp(t, .3, 1), .5), 'orb': fall(t, .1, .55, (0, 0, -1.0), (0, 0, 70)), 'gems': size(1 - ramp(t, .25, .3), 1 - ramp(t, .25, .3), 1 - ramp(t, .05, .3)),
         'floor_a': fall(t, .5, .8, (0, .1, .03), (2, 0, 4)), 'floor_b': fall(t, .5, .85, (.1, 0, -.02), (-1, 1, -5))}
    for i, (x, y, r) in enumerate(((1.0, .9, 25), (-1.0, 1.1, -30), (-1.1, -.9, 20), (.9, -1.0, -28))): p[f'lens{i}'] = fall(t, .06 + .05 * i, .72 + .05 * i, (x * .8, y * .6, -.15), (r, -r, r * 2))
    return merge(idle(0), p)
m.clip('idle', 4.0, idle)
m.clip('work', 3.0, work)
m.clip('build', 3.0, build)
m.clip('death', 1.5, death)
m.done()
