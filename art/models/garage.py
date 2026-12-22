"""Garage: a lorry whose two sides pull out like a concertina into bays with roller doors and ramps. A great tyre with a
spanner through it stands on the cab."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

ORANGE, CREAM, DARK, STEEL, BRASS, YELLOW, BLACK, WARM, RUBBER, LEATHER, WOOD = \
    '#f07a2a', '#f3e3c0', '#3f4756', '#9aa7b5', '#d9a441', '#ffc52e', '#262a33', '#ffd27a', '#343842', '#a4562a', '#b98450'

class Lean(Model):       # thrifty shapes, and a few that wagons need
    def raw(self, verts, faces, weights, color, **kw):       # flat ends of tubes and lathes: one polygon and no middle point
        n = getattr(self, 'ends', 0); self.ends = 0
        if n:
            b = len(verts) - 1 - n; faces = [list(range(n, 0, -1))] + faces[n:-n] + [list(range(b, b + n))]
            faces = [[i - 1 for i in f] for f in faces]; verts = verts[1:-1]; weights = weights if isinstance(weights, str) else weights[1:-1]
        super().raw(verts, faces, weights, color, **kw)
    def lathe(self, bone, at, profile, color, seg=12, **kw):
        self.ends = seg; super().lathe(bone, at, profile, color, seg=seg, **kw)
    def tube(self, path, radii, color, bones, seg=6, **kw):
        self.ends = seg if kw.get('cap', True) else 0; super().tube(path, radii, color, bones, seg=seg, **kw)
    def box(self, bone, at, size3, color, rot=None, bevel=0, taper=1.0, **kw):
        if bevel: return super().box(bone, at, size3, color, rot=rot, bevel=bevel, taper=taper, **kw)
        q = rot.q if rot else Quaternion(); x, y, z = (s / 2 for s in size3); k = taper
        self.raw([Vector(at) + q @ Vector(p) for p in ((-x, -y, -z), (x, -y, -z), (x, y, -z), (-x, y, -z), (-x * k, -y * k, z), (x * k, -y * k, z), (x * k, y * k, z), (-x * k, y * k, z))],
                 [[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], bone, color, **kw)
    def span(self, bone, lo, hi, color, **kw):               # box from corner to corner
        self.box(bone, [(a + b) / 2 for a, b in zip(lo, hi)], [b - a for a, b in zip(lo, hi)], color, **kw)
    def prism(self, bone, outline, y0, y1, color, at=(0, 0, 0), rot=None, **kw):     # (x, z) outline, counter-clockwise from the front
        q = rot.q if rot else Quaternion(); n = len(outline); at = Vector(at)
        self.raw([at + q @ Vector((x, y, z)) for y in (y0, y1) for x, z in outline],
                 [list(range(n)), list(range(2 * n - 1, n - 1, -1))] + [[i, i + n, (i + 1) % n + n, (i + 1) % n] for i in range(n)], bone, color, **kw)
    def slab(self, bone, outline, z0, z1, color, at=(0, 0, 0), rot=None, **kw):      # (x, y) outline, counter-clockwise from above
        q = rot.q if rot else Quaternion(); n = len(outline); at = Vector(at)
        self.raw([at + q @ Vector((x, y, z)) for z in (z0, z1) for x, y in outline],
                 [list(range(n - 1, -1, -1)), list(range(n, 2 * n))] + [[i, (i + 1) % n, (i + 1) % n + n, i + n] for i in range(n)], bone, color, **kw)
    def tyre(self, bone, at, r, w, rot=None, hub=STEEL, seg=10, bar=ORANGE):         # lies flat; rot=ry(90) stands on an axle along X
        rot = rot or rz(0); at = Vector(at)
        self.lathe(bone, at, [(r * .74, -w / 2), (r, -w * .28), (r, w * .28), (r * .74, w / 2)], RUBBER, seg=seg, rot=rot)
        if hub: self.lathe(bone, at, [(r * .56, -w * .56), (r * .5, w * .6)], hub, seg=8, rot=rot, metal=True)
        if bar: self.box(bone, at, (r * .9, r * .24, w * 1.4), bar, rot=rot)
    def ring(self, bone, at, profile, color, seg=12, rot=None, **kw):                # closed profile (radius, height), a hole in the middle
        q = rot.q if rot else Quaternion(); at = Vector(at); n = len(profile)
        self.raw([at + q @ Vector((r * cos(2 * pi * j / seg), r * sin(2 * pi * j / seg), h)) for r, h in profile for j in range(seg)],
                 [[i * seg + j, i * seg + (j + 1) % seg, (i + 1) % n * seg + (j + 1) % seg, (i + 1) % n * seg + j] for i in range(n) for j in range(seg)], bone, color, **kw)
    def dust(self, at=(0, 0, 0), r=1.0):
        self.bone('dust', at, (at[0], at[1], at[2] + .2), 'root', hidden=True)
        for i in range(6):
            a = i * 1.047 + .3; self.ball('dust', (at[0] + cos(a) * 1.9 * r, at[1] + sin(a) * 1.9 * r, .3 * r), (.55 * r, .55 * r, .42 * r), '#cbb79a', seg=6, rings=4)

def arch(w, h, z, n=8, x=0): return [(x + w * cos(pi * i / n), z + h * sin(pi * i / n)) for i in range(n + 1)]
def bounce(t, a, b): return ramp(t, a, b) ** 2 - .10 * bump(t, b, b + .08, b + .16)                          # falls, hits, springs back once
def puff(t, rise, big, side=.25): return move(side * t, side * .6 * t, rise * t) * size(big * sin(pi * clamp(t)) ** .7 if 0 < t < 1 else 0)

m = Lean('garage', 'Garage', height=4.7, side='rig', about='Two bays behind roller doors: makes Skipjacks, Dozers, Hoists and Boxcars.')
m.bone('root', (0, 0, 0), (0, 0, .2)); m.bone('exit', (1.45, -2.9, 0), (1.45, -2.9, .2), 'root')
m.bone('axle_f', (0, -2.0, .44), (0, -2.0, .64), 'root'); m.bone('axle_b', (0, 1.5, .44), (0, 1.5, .64), 'root')
m.bone('body', (0, 0, .7), (0, 0, 1.0), 'root')
m.bones_lr('bay', (.6, 0, .3), (.6, 0, .6), 'body')
m.bones_lr('door', (1.45, -1.32, 2.0), (1.45, -1.32, 2.2), 'bay'); m.bones_lr('ramp', (1.45, -1.42, .32), (1.45, -1.42, .52), 'bay')
m.bones_lr('stack', (2.36, -1.82, 0), (2.36, -1.82, .2), 'root')
m.bone('sign', (0, -1.15, 2.5), (0, -1.15, 2.8), 'body'); m.bone('tyre', (0, -1.15, 3.75), (0, -1.15, 3.95), 'sign')
m.bone('crane', (0, 1.7, 2.2), (0, 1.7, 2.5), 'body'); m.bone('hook', (1.5, 1.7, 3.55), (1.5, 1.7, 3.75), 'crane')
m.bone('spark', (-1.45, -1.0, .8), (-1.45, -1.0, 1.0), 'body', hidden=True); m.bone('lamp', (0, -2.62, 1.05), (0, -2.62, 1.2), 'body')

# the lorry in the middle: nose, cab, spine
for x in (-.5, .5): m.tyre('axle_f', (x, -2.0, .44), .44, .3, rot=ry(90))
for x in (-.62, .62): m.tyre('axle_b', (x, 1.5, .44), .44, .36, rot=ry(90))
m.span('body', (-.42, -2.45, .4), (.42, 2.3, .75), DARK, metal=True)
m.prism('body', [(-.6, .72), (.6, .72), (.6, 2.3), (.48, 2.5), (-.48, 2.5), (-.6, 2.3)], -2.0, -1.0, ORANGE)
m.span('body', (-.46, -1.96, 2.48), (.46, -1.04, 2.55), TEAM); m.box('body', (0, -2.25, 1.08), (1.1, .66, .72), ORANGE, taper=.92); m.span('body', (-.3, -2.5, 1.42), (.3, -2.0, 1.48), TEAM); m.span('body', (-.34, -2.63, .82), (.34, -2.55, 1.28), STEEL, metal=True)
m.span('body', (-.62, -2.68, .5), (.62, -2.5, .7), YELLOW); m.span('body', (-.5, -2.04, 1.6), (.5, -1.98, 2.25), WARM, glow=2)
for x in (-.45, .45): m.ball('body', (x, -2.6, 1.0), (.14, .1, .14), WARM, seg=6, rings=4, glow=3)
m.ball('lamp', (0, -2.62, 1.05), (.1, .06, .1), WARM, seg=6, rings=4, glow=3)
m.span('body', (-.6, -1.0, .75), (.6, 2.3, 2.15), DARK)
m.span('body', (-.42, -.6, 2.15), (.42, .5, 2.24), CREAM); m.box('body', (0, .95, 2.32), (.8, .5, .36), BRASS, taper=.8, metal=True)         # walk, tool chest
for x in (-.5, .5): m.tube([(x, -.86, 2.0), (x, -.86, 2.95)], .09, BRASS, 'body', seg=6, metal=True)
# the two bays (written for the left, mirrored)
X0, X1, Y0, Y1 = .6, 2.62, -1.4, 2.35
kw = dict(mirror=True)
m.span('bay_l', (X0, Y0, .2), (X1, Y1, .34), DARK, **kw); m.span('bay_l', (X1 - .14, Y0, .34), (X1, Y1, 2.05), ORANGE, **kw); m.span('bay_l', (X0, Y1 - .12, .34), (X1, Y1, 2.05), ORANGE, **kw)
m.span('bay_l', (X0, Y0, .34), (.78, Y0 + .2, 2.05), YELLOW, **kw); m.span('bay_l', (2.1, Y0, .34), (X1, Y0 + .2, 2.05), YELLOW, **kw)
for z in (.6, 1.2, 1.8): m.span('bay_l', (2.08, Y0 - .02, z - .13), (X1 + .02, Y0 + .1, z + .13), BLACK, **kw); m.span('bay_l', (X0, Y0 - .02, z - .13), (.8, Y0 + .1, z + .13), BLACK, **kw)
XM, W = (X0 + X1) / 2, (X1 - X0) / 2
m.prism('bay_l', arch(W + .04, .82, 2.0, 7, XM), Y0 - .1, -.45, STEEL, **kw); m.prism('bay_l', arch(W + .04, .82, 2.0, 7, XM), .75, Y1 + .04, STEEL, **kw)
m.prism('bay_l', arch(W + .08, .87, 2.0, 7, XM), -.45, .75, TEAM, **kw)
m.prism('bay_l', arch(W + .1, .9, 1.97, 7, XM), Y0 - .22, Y0 - .06, ORANGE, **kw)
m.span('bay_l', (.9, Y1 - .16, .7), (2.3, Y1 - .1, 1.8), WARM, glow=2, **kw)
for i in range(4): m.span('door_l', (.78, -1.33 + .02 * (i % 2), .36 + .41 * i), (2.1, -1.26 + .02 * (i % 2), .77 + .41 * i), STEEL if i % 2 else CREAM, metal=True, **kw)
ang = math.degrees(math.atan2(.3, 1.2)); 
m.prism('ramp_l', [(.8, -.04), (2.08, -.04), (2.08, .04), (.8, .04)], -1.24, 0, DARK, at=(0, -1.4, .3), rot=rx(-ang), **kw)
for x in (.86, 2.02): m.box('ramp_l', (x, -2.0, .17), (.14, 1.24, .12), YELLOW, rot=rx(-ang), **kw)
for y in (-.55, .95): m.span('bay_l', (X1 - .02, y - .42, 1.05), (X1 + .05, y + .42, 1.6), WARM, glow=2, **kw)
m.span('bay_l', (X1 - .02, Y0 + .02, .2), (X1 + .06, Y1, .62), DARK, **kw); m.span('bay_l', (.95, Y1 - .02, .34), (2.3, Y1 + .05, 1.7), STEEL, metal=True, **kw); m.span('bay_l', (.95, Y1, .95), (2.3, Y1 + .07, 1.1), DARK, **kw)
# a buggy waiting in the left bay
m.span('bay_l', (1.1, -.7, .6), (1.8, .8, .95), ORANGE); m.span('bay_l', (1.2, -.2, .95), (1.7, .5, 1.3), CREAM)
for x in (1.05, 1.85): m.tyre('bay_l', (x, -.5, .6), .26, .2, rot=ry(90), hub=None, bar=None, seg=7); m.ball('bay_l', (1.45 + (x - 1.45) * .55, -.74, .82), .09, WARM, seg=5, rings=4, glow=3)
# tyres in stacks
for i in range(3): m.tyre('stack_l', (2.36 + .03 * (i % 2), -1.82, .14 + .27 * i), .34, .27, hub=None, bar=None, seg=9)
for i in range(2): m.tyre('stack_r', (-2.36 + .03 * i, -1.82, .14 + .27 * i), .34, .27, hub=None, bar=None, seg=9)
for x, z in ((2.36, .815), (-2.33, .545)): m.lathe('stack_l' if x > 0 else 'stack_r', (x, -1.82, z), [(.17, -.02), (.17, .01)], BRASS if x > 0 else STEEL, seg=6)
# the sign: a great tyre with a spanner through it
m.tube([(0, -1.15, 2.4), (0, -1.15, 3.2)], .14, DARK, 'sign', seg=6, metal=True)
m.ring('tyre', (0, -1.15, 3.75), [(.58, -.2), (.88, -.16), (.94, 0), (.88, .16), (.58, .2)], RUBBER, seg=14, rot=rx(90))
m.lathe('tyre', (0, -1.15, 3.75), [(.62, -.1), (.62, .1)], YELLOW, seg=10, rot=rx(90))
for a in range(4): m.box('tyre', Vector((0, -1.15, 3.75)) + Vector((cos(a * pi / 2) * .4, 0, sin(a * pi / 2) * .4)), (.16, .26, .16), BLACK)
tilt = ry(45)
for y in (-1.47,):
    q = lambda x, z: Vector((0, y, 3.75)) + tilt.q @ Vector((x, 0, z))
    m.box('sign', q(0, 0), (.24, .12, 1.9), '#dbe3ec', rot=tilt, metal=True)
    for k in (1, -1):
        m.box('sign', q(0, k * 1.0), (.54, .16, .26), '#dbe3ec', rot=tilt, metal=True)
        for x in (-.2, .2): m.box('sign', q(x, k * 1.24), (.16, .16, .3), '#dbe3ec', rot=tilt, metal=True)
m.dust(r=1.05)
# crane at the back with an engine on the hook
m.tube([(0, 1.7, 2.1), (0, 1.7, 3.75)], .13, ORANGE, 'crane', seg=6); m.box('crane', (.62, 1.7, 3.7), (1.95, .18, .2), ORANGE); m.box('crane', (-.45, 1.7, 3.62), (.36, .4, .42), DARK)
m.tube([(1.5, 1.7, 3.6), (1.5, 1.7, 3.3)], .045, BLACK, 'hook', seg=4); m.box('hook', (1.5, 1.7, 3.12), (.42, .56, .36), STEEL, metal=True); m.box('hook', (1.5, 1.7, 3.34), (.2, .4, .12), BRASS, metal=True)
for k in range(5): m.spike('spark', (-1.45, -1.0, .8), (-1.45 + .55 * cos(k * 1.3), -1.25 - .2 * (k % 2), .8 + .55 * sin(k * 1.3 + .3)), .08, '#fff1a8', seg=3, glow=4)

def fold(o):
    p = {}; b = o('bay'); r = o('ramp'); s = 1 - o('sign'); c = 1 - o('crane'); k = o('stack')
    for e, sg in (('_l', 1), ('_r', -1)):
        p['bay' + e] = size(lerp(.36, 1, b), 1, lerp(.93, 1, b)) * move(-.12 * sg * (1 - b)); p['ramp' + e] = rx(104 * (1 - r))
        up = sin(pi * k) * .9
    p['stack_l'] = move(-2.36 * (1 - k), lerp(3.75, 0, k), lerp(2.2, 0, k) + up); p['stack_r'] = move(2.36 * (1 - k), lerp(-.02, 0, k), lerp(2.52, 0, k) + up)
    p['door_l'] = size(1, 1, lerp(1, .22, o('door'))); p['door_r'] = size(1, 1, 1)
    p['sign'] = rx(88 * s); p['crane'] = merge({'x': move(0, 0, -1.2 * c)}, {'x': rz(90 * c)})['x']; p['hook'] = size(max(1 - c, .02))
    return p
OPEN = lambda p: 1.0
def idle(t): return merge(fold(OPEN), {'sign': rz(6 * wave(t)), 'hook': rx(5 * wave(t)), 'crane': rz(4 * wave(t)), 'door_l': size(1, 1, 1 + .1 * wave(t) ** 2)})
def work(t):
    p = fold(OPEN); up = bump(t, .05, .3, .95); p['door_l'] = size(1, 1, .22 + .5 * bump(t, .3, .6, 1)); p['door_r'] = size(1, 1, 1 - .75 * up)
    fl = [0, 1, .4, 1.2, .5, 1, 0][min(6, int(t * 14) % 7)] * (1 if .15 < t < .85 else 0)
    return merge(p, {'tyre': ry(360 * t), 'crane': rz(-34 * bump(t, 0, .5, 1)), 'hook': rx(12 * wave(t, 0, 2)) * move(0, 0, -.25 * bump(t, .1, .5, .9)), 'spark': size(fl) * ry(97 * int(t * 14)),
                     'body': move(0, 0, .025 * abs(wave(t, 0, 3)))})
KEY = {'bay': (.05, .42), 'ramp': (.38, .62), 'stack': (.5, .76), 'sign': (.6, .88), 'crane': (.62, .92), 'door': (.8, 1.0)}
def build(t): return merge(fold(lambda p: ramp(t, *KEY[p])), {'sign': rx(-8 * bump(t, .82, .9, 1.0))})
def walk(t): return merge(fold(lambda p: 0.0), {'axle_f': rx(-360 * t), 'axle_b': rx(-360 * t), 'body': move(0, 0, .03 * wave(t, 0, 2)) * ry(1.2 * wave(t))})
def death(t):
    f = bounce(t, .06, .4); g = ramp(t, .1, .6); h = bounce(t, .15, .65); r = bounce(t, .15, .5)
    return merge(fold(OPEN), {'body': move(0, 0, -.2 * f) * rx(12 * f) * ry(3 * f), 'bay_l': move(.30 * f, -.1 * f, .55 * f) * rz(-15 * f) * ry(44 * f) * size(1, 1, 1 - .30 * f), 'bay_r': move(-.15 * r, .1 * r, .10 * r) * rz(13 * r) * ry(-24 * r) * size(1, 1, 1 - .55 * r), 'door_l': rx(-60 * g) * move(0, -.3 * g, -.3 * g), 'door_r': rx(50 * g) * rz(20 * g),
        'ramp_l': ry(8 * g), 'sign': rx(-15 * h) * ry(-62 * h), 'tyre': ry(-120 * g) * move(-.4 * g, -1.3 * g, .1 * g), 'crane': rx(20 * h) * ry(50 * h), 'hook': size(1),
        'stack_l': move(.12 * g, -.3 * g, .3 * bump(t, .2, .4, .6)) * rx(-10 * g), 'stack_r': rz(40 * g) * move(-.1 * g, -.4 * g), 'axle_f': rz(8 * f),
        'dust': size(.3 + 1.0 * ramp(t, .25, .8)) * size(1, 1, max(.001, 1.2 * bump(t, .25, .45, .95))) if .25 < t < .95 else size(0)})
m.clip('idle', 3.2, idle); m.clip('work', 2.0, work); m.clip('build', 3.0, build); m.clip('death', 1.5, death); m.clip('walk', 1.5, walk, speed=2 * pi * .44 / 1.5)
m.done()
