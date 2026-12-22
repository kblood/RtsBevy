"""Mirror: a church window of silver glass that floats between two horns."""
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


m = Glass('mirror', 'Mirror', height=2.9, side='vit', about='Salt light goes home through it, and the Vitrine step from mirror to mirror.')
C, TILT = Vector((0, .05, 1.62)), rx(20)
def L(x, z, y=0): return C + TILT.q @ Vector((x, y, z))        # x and z in the pane, y behind it

m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('base', (0, 0, 0), (0, 0, .2), 'root')
m.bones_lr('horn', (.45, .05, .25), (.6, .1, .9), 'root')
m.bone('frame', C, L(0, .5), 'root')
m.bone('low', L(0, -.55), L(0, -.2), 'frame')
m.bone('mid', L(0, .05), L(0, .4), 'frame')
m.bone('top', L(0, .6), L(0, .9), 'frame')
m.bone('gleam', L(0, 0, -.1), L(0, .4, -.1), 'frame')
m.bone('ripple', L(0, 0, -.12), L(0, .3, -.12), 'frame', hidden=True)
m.bone('crown', L(0, 1.32), L(0, 1.6), 'frame')
m.bones_lr('ribbon', L(.5, .55), L(.62, -.2), 'frame')
m.bone('lamp', L(0, 0, -.4), L(0, .2, -.4), 'root')
m.bone('exit', (0, -1.2, 0), (0, -1.5, 0), 'root')

m.band('base', (0, 0, 0), [(.70, 0), (.70, .12), (.60, .20), (.54, .20)], LEAD, seg=8, rot=rz(22.5))
m.band('base', (0, 0, .18), [(.56, 0), (.50, .09), (.36, .11)], TEAM, seg=8, rot=rz(22.5)); m.lathe('base', (0, 0, .27), [(.37, 0), (.30, .10), (.1, .13)], POR, seg=8, rot=rz(22.5))
m.ring('base', (0, 0, .19), .60, .06, GOLD, seg=8, rot=rz(22.5), metal=True)
m.tube([(.42, .05, .18), (.62, .08, .6), (.64, .16, 1.1), (.55, .22, 1.55)], [(.13, .16), (.12, .15), (.09, .11), .015], POR, 'horn_l', seg=5, mirror=True)
for a, b in ((-.72, 1.0),): m.tube([L(0, a, .06), L(0, b, .06)], .05, GOLD, 'mid', seg=4, metal=True)
m.pane('mid', [L(-.27, .1, .06), L(0, .55, .06), L(.27, .1, .06), L(0, -.35, .06)], TEAM, thick=.08)
# frame: a pointed church window
O = [(-.30, -1.05), (.30, -1.05), (.52, -.80), (.54, .30), (.40, .80), (0, 1.25), (-.40, .80), (-.54, .30), (-.52, -.80)]
for i in range(9):
    (x0, z0), (x1, z1) = O[i], O[(i + 1) % 9]
    m.tube([L(x0, z0), L(x1, z1)], .11, GOLD, 'frame', seg=4, metal=True)
rows = [('low', [(-.28, -1.0), (.28, -1.0), (.47, -.78), (.49, -.35), (-.49, -.60), (-.47, -.78)]), ('mid', [(-.49, -.60), (.49, -.35), (.50, .28), (.46, .45), (-.50, .20)]),
        ('top', [(-.50, .20), (.46, .45), (.37, .77), (0, 1.17), (-.37, .77), (-.50, .28)])]
for (b, pts), col, c2 in zip(rows, ('#3f86c6', '#86c4ea', '#cdeafa'), ('#6fb2e2', '#bfe4f8', '#ffffff')): m.pane(b, [L(x, z, -.02) for x, z in pts], col, thick=.08, color2=c2, back='#7f98b8')
for a, b, n in (((-.50, -.60), (.50, -.35), 'low'), ((-.52, .20), (.48, .45), 'mid')): m.tube([L(*a, -.06), L(*b, -.06)], .045, LEAD, n, seg=4)
for x, w in ((-.10, .10), (.13, .045)): m.pane('gleam', [L(x - w - .19, -.62, -.10), L(x + w - .19, -.62, -.10), L(x + w + .19, .62, -.10), L(x - w + .19, .62, -.10)], '#e6f6ff', thick=.03, glow=2)
m.ring('ripple', L(0, 0, -.12), .42, .07, '#d8f0ff', seg=10, rot=rx(110), deep=.03, glow=3)
m.crystal('crown', L(0, 1.42), .13, .5, '#3f8cff', glow=3)
for s in (0,):
    m.pane('ribbon_l', [L(.50, .55, -.06), L(.66, .50, -.04), L(.68, -.25, -.04), L(.60, -.45, -.04), L(.52, -.25, -.06)][::-1], TEAM, thick=.05, mirror=True)


def idle(t):
    return {'frame': rx(3 * wave(t)) * move(0, 0, .05 * wave(t, .25)), 'gleam': move(.16 * wave(t)) * size(1, 1, .9 + .1 * wave(t, .25)), 'crown': about(TILT.q @ Vector((0, 0, 1)), 72 * t) * move(0, 0, .03 * wave(t, 0, 2)),
            'ribbon_l': rx(5 * wave(t, .1)), 'ribbon_r': rx(5 * wave(t, .35))}
def work(t):
    r = (2 * t) % 1; q = smooth(r / .8) * (1 - ramp(r, .9, 1))          # a hoop of light opens from the middle and jumps out
    return {'frame': rx(5 * wave(t)) * move(0, 0, .08 + .05 * wave(t, .25)), 'gleam': size(1 - .99 * bump(t, 0, .5, 1) ** .25), 'crown': about(TILT.q @ Vector((0, 0, 1)), 144 * t) * move(0, 0, .1) * size(1.25 + .25 * wave(t, 0, 2)),
            'ripple': size(1.02 * q, 1, 1.75 * q), 'ribbon_l': rx(12 * wave(t, .1, 2)), 'ribbon_r': rx(12 * wave(t, .35, 2))}
def build(t):
    j = 1 - ramp(t, 0, .2)
    p = {'base': move(0, 0, -.3 * j) * size(1 - j), 'horn_l': fly(t, .12, .36, (.1, 0, 1.2), (0, 40, 90)), 'horn_r': fly(t, .18, .42, (-.1, 0, 1.2), (0, -40, -90)), 'frame': fly(t, .32, .56, (0, 0, 1.0), (0, 0, 180)),
         'low': fly(t, .48, .66, (.5, -.6, .7), (90, 0, 90)), 'mid': fly(t, .58, .76, (-.5, -.6, .8), (90, 0, -90)), 'top': fly(t, .68, .86, (.4, -.6, .8), (90, 60, 0)),
         'crown': fly(t, .80, .96, (0, 0, .8)), 'gleam': size(ramp(t, .88, 1)), 'ribbon_l': size(1, 1, ramp(t, .75, .95)), 'ribbon_r': size(1, 1, ramp(t, .78, .98))}
    if t < .75: p['ribbon_l'] = p['ribbon_r'] = size(.001)
    return merge(idle(0), p)
def death(t):
    p = {'frame': fall(t, .25, .82, (0, .12, -1.28), (66, 8, 10)), 'low': fall(t, .05, .6, (.1, -.35, .1), (30, 10, 20)), 'mid': fall(t, .10, .7, (-.12, -.3, .05), (-16, 12, -30)), 'top': fall(t, .15, .8, (.2, -.2, -.1), (10, -14, 40)),
         'gleam': size(1 - ramp(t, 0, .15)), 'crown': fall(t, .05, .6, (.1, .1, -.1), (0, 70, 0), .6), 'horn_l': fall(t, .3, .9, (0, -.12, .02), (-22, -70, 0)), 'horn_r': fall(t, .35, .95, (0, -.2, .1), (-38, 66, 0))}
    return merge(idle(0), p)
m.clip('idle', 4.0, idle)
m.clip('work', 2.0, work)
m.clip('build', 3.0, build)
m.clip('death', 1.5, death)
m.done()
