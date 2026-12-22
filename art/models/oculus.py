"""Oculus: a tower of the Vitrine. A red glass eye with a lid, floating over a column."""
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


m = Glass('oculus', 'Oculus', height=3.7, side='vit', about='A glass eye on a column. What it looks at for long begins to burn.')
E, IRIS, BIG = Vector((0, 0, 2.62)), '#ff2a1c', 1.36
LOOK = rx(-62)                                                # the eye looks forward and up, so that the player sees it from above: rx(-90) would be level
def F(x, y, z=0): return E + LOOK.q @ Vector((x, y, z)) * BIG        # z is the way it looks

m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('base', (0, 0, 0), (0, 0, .2), 'root')
m.bone('col', (0, 0, .3), (0, 0, 1.5), 'root')
m.bone('cap', (0, 0, 1.5), (0, 0, 1.7), 'col')
m.bone('turret', (0, 0, 1.75), (0, 0, 2.1), 'root')
m.bone('eye', E, F(0, 0, .5), 'turret')
m.bone('iris', F(0, 0, .42), F(0, 0, .7), 'eye')
m.bone('lid_u', E, E + Vector((0, 0, .5)), 'eye')
m.bone('lid_d', E, E + Vector((0, 0, -.5)), 'eye')
m.bone('ring', E, F(0, 0, .4), 'turret')
m.bone('flash', F(0, 0, .6), F(0, 0, 1.0), 'eye', hidden=True)
m.bone('sh', (0, 0, 1.0), (0, 0, 1.4), 'root')
m.bone('lamp', F(0, 0, .8), F(0, 0, 1.1), 'eye')

m.band('base', (0, 0, 0), [(.70, 0), (.70, .14), (.58, .24), (.50, .24)], LEAD, seg=8, rot=rz(22.5))
m.ring('base', (0, 0, .22), .59, .06, GOLD, seg=8, rot=rz(22.5), metal=True)
m.band('base', (0, 0, .2), [(.54, 0), (.40, .16), (.28, .22)], POR, seg=8, rot=rz(22.5))
m.lathe('col', (0, 0, .35), [(.26, 0), (.19, .35), (.18, .8), (.24, 1.15)], '#a81f1c', seg=8, color2='#ff6a4a')
for z in (.42, 1.42): m.ring('col', (0, 0, z), .25, .06, GOLD, seg=8, metal=True)
m.ring('col', (0, 0, .95), .20, .07, GOLD, seg=8, metal=True)
m.lathe('cap', (0, 0, 1.45), [(.22, 0), (.42, .16), (.44, .24), (.30, .28)], GOLD, seg=8, metal=True)
m.ball('eye', E, .52 * BIG, ICE[1], seg=12, rings=8, metal=True, color2=ICE[0])
def shell(bone, a0, a1, r, color, seg=12, bands=3):
    """Part of a hollow ball turned around the sideways axis: a0..a1 degrees from forward over the top."""
    v, f = [], []; r *= BIG
    for i in range(bands + 1):
        a = math.radians(lerp(a0, a1, i / bands))
        for j in range(seg + 1):
            b = lerp(-1.45, 1.45, j / seg); v.append(E + Vector((r * sin(b), -r * cos(b) * cos(a), r * cos(b) * sin(a))))
    w = seg + 1
    for i in range(bands):
        for j in range(seg): f.append([i * w + j, i * w + j + 1, (i + 1) * w + j + 1, (i + 1) * w + j])
    m.raw(v, f if a1 > a0 else [x[::-1] for x in f], bone, color)
shell('lid_u', 68, 196, .56, TEAM, seg=8, bands=4)
for a in (-38, 0, 38):                                         # lashes: they show from above which way it looks
    d = Vector((sin(math.radians(a)) * .85, -cos(math.radians(a)) * .42, .85)).normalized() * BIG; m.tube([E + d * .54, E + d * .72 + Vector((0, -.05, .02)), E + d * .88 + Vector((0, -.16, .08))], [.12, .10, .01], GOLD, 'lid_u', seg=4, metal=True)
shell('lid_d', -12, -164, .56, POR, seg=8, bands=4)
m.lathe('iris', F(0, 0, .40), [(.48, 0), (.45, .13), (.27, .20)], IRIS, seg=10, rot=LOOK, glow=2)
m.lathe('iris', F(0, 0, .54), [(.20, 0), (.14, .07)], '#ffd9a0', seg=8, rot=LOOK, glow=3)
m.ring('iris', F(0, 0, .42), .51, .09, POR, seg=10, rot=LOOK)
m.ring('ring', E, .72 * BIG, .09, GOLD, seg=16, rot=LOOK, metal=True)
for i in range(2):
    a = i * pi; m.crystal('ring', F(.72 * cos(a), .72 * sin(a)), .17, .64, IRIS, seg=4, rot=LOOK, glow=2)
m.crystal('flash', F(0, 0, .85), .46, .95, '#ffb09a', seg=6, waist=.25, rot=LOOK, glow=4)
for i in range(3):
    a = pi / 2 + i * 2 * pi / 3; m.crystal('sh', (.52 * cos(a), .52 * sin(a), .95), .10, .5, '#8fd0f0', seg=4)

AXF = LOOK.q @ Vector((0, 0, 1))
def lids(k): return {'lid_u': rx(-46 * k), 'lid_d': rx(26 * k)}          # k = 1: shut
def idle(t):
    return merge(lids(bump(t, .60, .65, .72)), {'eye': move(0, 0, .04 * wave(t)), 'ring': about(AXF, 180 * t) * move(0, 0, .04 * wave(t)), 'sh': rz(120 * t) * move(0, 0, .05 * wave(t, .3)), 'iris': size(1 + .03 * wave(t, 0, 2))})
def work(t): return merge(lids(.12 + .12 * wave(t)), {'eye': rz(16 * wave(t)) * move(0, 0, .05 * wave(t, 0, 2)), 'ring': about(AXF, 360 * t), 'sh': rz(240 * t), 'iris': size(1.05 + .08 * wave(t, 0, 3))})
def attack(t):
    c, f = bump(t, 0, .30, .42), bump(t, .33, .42, .85); r = bump(t, .34, .42, .9)
    return merge(lids(.45 * c - .25 * f), {'eye': move(0, .16 * r, .02 * r) * rx(6 * r), 'iris': size(1 - .35 * c + .35 * f), 'ring': about(AXF, 180 * smooth(t)) * Pose(loc=AXF * (.34 * c - .15 * r)) * size(1 - .22 * c + .1 * f),
                                           'flash': size(max(.001, 1.1 * f)), 'sh': rz(120 * smooth(t))})
def build(t):
    j = 1 - ramp(t, 0, .2)
    p = {'base': move(0, 0, -.3 * j) * size(1 - j), 'col': fly(t, .14, .38, (.3, -.2, 1.4), (50, 30, 120)), 'cap': fly(t, .32, .50, (-.2, 0, 1.2), (0, 40, 180)), 'turret': size(ramp(t, .44, .50)), 'eye': fly(t, .46, .68, (0, 0, 1.0), (0, 0, 180)),
         'iris': size(ramp(t, .62, .76)), 'ring': fly(t, .70, .90, (0, 0, .7), (0, 0, 180)), 'sh': fly(t, .62, .85, (0, 0, .8), (0, 0, 120))}
    return merge(idle(0), lids(1 - ramp(t, .85, .97)), p)
def death(t):
    p = {'turret': fall(t, .18, .75, (.20, -.42, -1.30), (-20, 12, 30)), 'eye': fall(t, .2, .8, (0, 0, -.45), (-24, 30, 0)), 'iris': size(1 - .55 * ramp(t, 0, .4)), 'ring': fall(t, .1, .7, (-.1, .1, -.62), (62, 0, 0)),
         'col': fall(t, .3, .88, (0, -.25, -.05), (78, -20, 0)), 'cap': fall(t, .2, .8, (.05, .1, .05), (0, 30, 0)), 'sh': fall(t, .05, .6, (0, 0, -.72), (0, 0, 60))}
    return merge(idle(0), lids(.6 * ramp(t, .2, .8)), p)
m.clip('idle', 4.0, idle)
m.clip('work', 3.0, work)
m.clip('attack_a', 1.0, attack)
m.attack('attack_a', 'Burning look', 'beam', hit_at=.42, reach=9.0, color=IRIS, damage='fire', bone='eye', at=tuple(F(0, 0, .62)), about='A red beam that is hotter the longer it holds.')
m.clip('build', 3.0, build)
m.clip('death', 1.5, death)
m.done()
