"""Crew Hall: a painted wagon with a giant work boot on its roof. A striped canteen awning folds out on its left, the boot room
slides out like a drawer on its right."""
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

m = Lean('crewhall', 'Crew Hall', height=4.9, side='rig', about='Canteen, boot room and roll call: trains Rivets, Torchers, Lookouts and Bosuns.')
m.bone('root', (0, 0, 0), (0, 0, .2)); m.bone('exit', (0, -2.9, 0), (0, -2.9, .2), 'root')
m.bone('axle_f', (0, -1.55, .46), (0, -1.55, .66), 'root'); m.bone('axle_b', (0, 1.6, .46), (0, 1.6, .66), 'root')
m.bone('body', (0, 0, .8), (0, 0, 1.2), 'root')
m.bone('awn', (.98, 0, 2.62), (.98, 0, 2.82), 'body'); m.bone('poles', (2.55, 0, 2.02), (2.55, 0, 2.22), 'awn')
m.bone('table', (.9, 0, .5), (.9, 0, .7), 'body')
m.bone('drawer', (-.9, 0, .9), (-.9, 0, 1.2), 'body'); m.bone('rack', (-2.2, 0, 1.0), (-2.2, 0, 1.2), 'drawer')
BY = -.62; m.bone('boot', (0, BY + .42, 3.06), (0, BY + .42, 3.4), 'body')
m.bone('pipe', (-.45, 1.85, 2.7), (-.45, 1.85, 3.0), 'body'); m.bone('puff1', (-.45, 1.85, 4.15), (-.45, 1.85, 4.3), 'body', hidden=True)
m.bone('puff2', (-.45, 1.85, 4.15), (-.45, 1.85, 4.3), 'body', hidden=True)
m.bone('pot', (-1.75, -1.95, 0), (-1.75, -1.95, .3), 'root'); m.bone('steps', (0, -2.12, .92), (0, -2.12, 1.1), 'body'); m.bone('bell', (1.3, -2.32, 2.5), (1.3, -2.32, 2.7), 'body')
m.bone('lamp', (-.72, -2.3, 2.25), (-.72, -2.3, 2.4), 'body')

# wheels and frame
for b, y in (('axle_f', -1.55), ('axle_b', 1.6)):
    for x in (-.8, .8): m.tyre(b, (x, y, .46), .46, .3, rot=ry(90))
m.span('root', (-.55, -2.1, .42), (.55, 2.2, .74), DARK, metal=True)
# wagon: orange box, cream belt, barrel roof with hoops
m.span('body', (-.95, -2.1, .74), (.95, 2.2, 1.55), ORANGE); m.span('body', (-.93, -2.08, 1.55), (.93, 2.18, 2.62), CREAM)
m.prism('lamp', arch(1.08, .5, 2.6, 6), -2.3, 2.4, CREAM)        # the roof rides on `lamp`, so that it can come off
m.prism('lamp', arch(1.12, .54, 2.6, 6), .5, 1.75, TEAM)
m.span('body', (-.88, -2.0, 2.6), (.88, 2.1, 2.64), BLACK)      # what one sees when the roof is gone
for y, a in ((-1.2, 25), (.2, -18), (1.3, 32)): m.box('body', (0, y, 2.68), (1.7, .22, .12), WOOD, rot=rz(a))
for y in (-2.36, 2.3): m.prism('lamp', arch(1.14, .56, 2.56, 6), y, y + .16, ORANGE)
# face of the wagon: door with a cloth, headlamps, bumper
m.span('body', (-.42, -2.16, .9), (.42, -2.08, 2.45), DARK); m.span('body', (-.34, -2.2, 1.55), (.34, -2.14, 2.4), WARM, glow=2)
m.span('body', (-.36, -2.23, .92), (.36, -2.15, 1.6), TEAM)
for x in (-.68, .68): m.box('body', (x, -2.13, 1.15), (.36, .1, .36), BRASS, metal=True)
for x in (-.68, .68): m.ball('body', (x, -2.2, 1.15), (.14, .1, .14), WARM, seg=6, rings=4, glow=3)
m.span('body', (-.98, -2.28, .7), (.98, -2.1, .86), STEEL, metal=True)
m.slab('steps', [(-.42, -2.66), (.42, -2.66), (.42, -2.5), (-.42, -2.5)], 0, .24, WOOD); m.slab('steps', [(-.42, -2.5), (.42, -2.5), (.42, -2.32), (-.42, -2.32)], 0, .5, WOOD)
m.slab('steps', [(-.42, -2.32), (.42, -2.32), (.42, -2.14), (-.42, -2.14)], 0, .76, WOOD)
# back wall: window, spare wheel, ladder
m.span('body', (-.62, 2.16, 1.7), (.1, 2.23, 2.3), WARM, glow=2); m.tyre('body', (.52, 2.32, 1.3), .4, .24, rot=rx(90), seg=9)
# canteen: striped awning, hatch, long table
SL, L = 21, 1.72; c, s = cos(math.radians(SL)), sin(math.radians(SL))
for i in range(8):
    y = -2.1 + .6 * i; col = TEAM if i % 2 == 0 else CREAM
    m.box('awn', (.98 + c * L / 2, y + .05, 2.62 - s * L / 2), (L, .6, .08), col, rot=ry(SL)); m.box('awn', (.98 + c * L, y + .05, 2.62 - s * L - .1), (.07, .56, .26), col, taper=1)
for i in range(5): m.ball('awn', (2.64, -1.8 + .92 * i, 1.72), .1, WARM, seg=5, rings=3, glow=3)
for y in (-2.15, 2.2): m.tube([(2.55, y, 2.02), (2.55, y, 0)], .06, WOOD, 'poles', seg=5)
m.span('body', (.94, -1.35, 1.5), (1.0, 1.35, 2.35), WARM, glow=2); m.span('table', (.93, -1.45, 1.36), (1.24, 1.45, 1.48), WOOD)
m.span('table', (1.45, -1.75, .7), (2.15, 1.75, .82), WOOD)
for x in (1.2, 2.4): m.span('table', (x - .12, -1.7, .36), (x + .12, 1.7, .46), LEATHER)
for y in (-1.3, 1.3): m.span('table', (1.2, y - .07, 0), (2.4, y + .07, .7), DARK, taper=.8)
m.lathe('table', (1.8, -.95, .82), [(.24, 0), (.36, .14), (.34, .42), (.38, .46)], DARK, seg=8, metal=True); m.lathe('table', (1.8, -.95, 1.24), [(.3, 0), (.29, .06)], ORANGE, seg=8, glow=2)
for y in (-.2, .5, 1.2):
    for x in (1.62, 1.98): m.lathe('table', (x, y + x * .1, .82), [(.09, 0), (.13, .05)], CREAM, seg=6)
# the big stew over its fire, in front of the boot room
PX, PY = -1.75, -1.95; m.lathe('pot', (PX, PY, .42), [(.26, 0), (.46, .2), (.44, .48), (.52, .56), (.44, .58)], DARK, seg=10, metal=True); m.lathe('pot', (PX, PY, .96), [(.42, 0), (.38, .08)], '#ff8a2a', seg=9, glow=2)
for a in (.52, 2.62, 4.71): m.tube([(PX + cos(a) * .62, PY + sin(a) * .62, 0), (PX + cos(a) * .4, PY + sin(a) * .4, .72)], .05, STEEL, 'pot', seg=4)
for a in range(3): m.spike('pot', (PX + cos(a * 2.1) * .13, PY + sin(a * 2.1) * .13, 0), (PX + cos(a * 2.1) * .2, PY + sin(a * 2.1) * .2, .42), .15, '#ff9a3a', seg=4, glow=3)
m.tube([(PX + .1, PY + .1, .9), (PX + .42, PY + .3, 1.5)], .05, WOOD, 'pot', seg=4)
# boot room: a drawer that slides out of the wall
m.span('drawer', (-2.3, -1.15, .95), (-.9, 1.15, 2.05), DARK); m.prism('drawer', [(-2.42, 1.95), (-.9, 2.28), (-.9, 2.5), (-2.42, 2.12)], -1.28, 1.28, ORANGE)
for y in (-.55, .55): m.span('drawer', (-2.36, y - .32, 1.35), (-2.28, y + .32, 1.85), WARM, glow=2)
m.span('drawer', (-1.9, -1.2, 1.3), (-1.3, -1.12, 1.85), WARM, glow=2)
for y in (-1.0, 1.0): m.tube([(-2.15, y, 1.0), (-2.15, y, 0)], .07, STEEL, 'rack', seg=5)
m.span('rack', (-2.68, -1.15, .42), (-2.2, 1.15, .5), WOOD)
for i in range(5):
    y = -.88 + .44 * i; col = (LEATHER, BRASS, LEATHER, DARK, LEATHER)[i]
    m.span('rack', (-2.68, y - .13, .5), (-2.26, y + .13, .68), col); m.span('rack', (-2.46, y - .13, .68), (-2.22, y + .13, 1.0), col)
# THE boot, trade sign on the roof; toe to the front left
turn = rz(-24); at = Vector((-.25, BY, 3.08)); P = lambda x, y, z: at + turn.q @ Vector((x, y, z))
m.slab('boot', [(-.62, -.3), (-.2, -.36), (.45, -.42), (.95, -.36), (1.2, 0), (.95, .36), (.45, .42), (-.2, .36), (-.62, .3), (-.72, 0)], 0, .2, BLACK, at=at, rot=turn)
m.tube([P(-.62, 0, .48), P(-.2, 0, .52), P(.4, 0, .46), P(.85, 0, .38)], [(.34, .32), (.37, .38), (.39, .34), (.34, .25)], LEATHER, 'boot', seg=8)
m.ball('boot', P(.78, 0, .36), (.44, .4, .32), BRASS, seg=8, rings=5, rot=turn, metal=True)
m.tube([P(-.28, 0, .4), P(-.26, 0, 1.0), P(-.34, 0, 1.75)], [.4, .38, .47], LEATHER, 'boot', seg=9)
m.lathe('boot', P(-.35, 0, 1.68), [(.5, 0), (.55, .1), (.52, .26), (.4, .26), (.38, .1)], CREAM, seg=9, rot=turn)
for x, z in ((.16, 1.36), (.18, 1.08), (.3, .82)): m.box('boot', P(x - .02, 0, z), (.12, .5, .09), CREAM, rot=turn)
# stove pipe, steam, bell, lamp
m.tube([(-.45, 1.85, 2.7), (-.45, 1.85, 3.95)], .15, DARK, 'pipe', seg=7, metal=True); m.lathe('pipe', (-.45, 1.85, 3.98), [(.3, 0), (.06, .2)], BRASS, seg=7, metal=True)
for b in ('puff1', 'puff2'): m.ball(b, (-.45, 1.85, 4.15), .36, '#fbf4e4', seg=7, rings=5)
m.tube([(.95, -2.2, 2.5), (1.3, -2.32, 2.56)], .05, DARK, 'body', seg=4)
m.lathe('bell', (1.3, -2.32, 2.1), [(.24, 0), (.16, .12), (.12, .32), (.03, .4)], BRASS, seg=8, metal=True)
m.tube([(-.72, -2.1, 2.45), (-.72, -2.3, 2.45)], .04, DARK, 'body', seg=4); m.ball('lamp', (-.72, -2.3, 2.25), (.13, .13, .17), WARM, seg=6, rings=4, glow=4)
m.dust()

def fold(o):             # o(part): 0 packed .. 1 open
    a = 1 - o('awn'); d = 1 - o('drawer'); b = 1 - o('boot'); k = o('table')
    return {'awn': ry((90 - SL) * a), 'poles': ry(-(90 - SL) * a) * size(1, 1, o('poles')), 'table': size(max(k, .03), 1, max(k, .03)) * move(-.5 * (1 - k)),
            'drawer': move(1.32 * d), 'rack': size(o('rack'), 1, o('rack')), 'boot': rx(86 * b) * move(0, 0, .34 * b * 0), 'pipe': move(0, 0, -.95 * (1 - o('pipe'))),
            'pot': size(max(.02, o('pot'))) * move(1.45 * (1 - o('pot')), .5 * (1 - o('pot')), .55 * (1 - o('pot'))), 'steps': rx(152 * (1 - o('steps'))), 'bell': size(max(o('pipe'), .02)), 'body': move(0, 0, .06 * (1 - o('steps')))}
OPEN = lambda p: 1.0
def idle(t):
    return merge(fold(OPEN), {'awn': ry(1.6 * wave(t)), 'poles': ry(-1.6 * wave(t)), 'boot': rz(3 * wave(t)), 'bell': rx(5 * wave(t)), 'puff1': puff(t, 1.0, .8)})
def work(t):
    tap = max(0, wave(t, 0, 2)); j = abs(wave(t, 0, 2))
    return merge(fold(OPEN), {'boot': ry(-24 * tap) * move(-.04 * tap, 0, .1 * tap), 'body': move(0, 0, .05 * j) , 'awn': ry(-3 * j), 'poles': ry(3 * j), 'bell': rx(38 * wave(t, 0, 2)), 'puff1': puff(t, 1.3, 1.1),
                              'puff2': puff((t + .5) % 1, 1.3, 1.1) if t not in (0.0, 1.0) else puff(.5, 1.3, 1.1), 'pipe': size(1 + .06 * j, 1 + .06 * j, 1 - .05 * j), 'pot': rx(4 * wave(t, 0, 4)) * ry(5 * wave(t, 0, 2)) * size(1, 1, 1 + .05 * j)})
KEY = {'steps': (.02, .22), 'drawer': (.12, .42), 'rack': (.4, .58), 'awn': (.25, .62), 'poles': (.5, .72), 'table': (.58, .82), 'pot': (.48, .68), 'boot': (.62, .9), 'pipe': (.75, .95)}
def build(t): return merge(fold(lambda p: ramp(t, *KEY[p])), {'boot': rx(-7 * bump(t, .84, .91, 1.0))})
def walk(t):
    p = fold(lambda p: 0.0); w = {'axle_f': rx(-360 * t), 'axle_b': rx(-360 * t), 'body': move(0, 0, .025 * wave(t, 0, 2)) * ry(1.3 * wave(t)) * rx(.6 * wave(t, 0, 2)), 'bell': rx(9 * wave(t))}
    return merge(p, w)
def drop(p, bone, mid, target, rot, k, arc=.5):
    """A part breaks off: at k = 1 its rest point `mid` lies at `target` (model space) and it is turned by `rot`."""
    h, _, par = m.bones[bone]; h = Vector(h); a = p.get(bone, Pose()); d = m.deltas(p, par)[par]; q = d.to_quaternion().inverted() @ rot.q
    to = d.inverted() @ Vector(target) - h - q @ Vector([x * s for x, s in zip(Vector(mid) - h, a.s)])
    p[bone] = Pose(a.q.slerp(q, k), a.loc.lerp(to, k) + Vector((0, 0, arc * 4 * k * (1 - k))), a.s)
    return p
def death(t):
    f = bounce(t, .05, .4); g = ramp(t, .1, .55); b = bounce(t, .12, .62)
    p = merge(fold(OPEN), {'body': move(0, 0, -.42 * f) * ry(9 * f) * rx(7 * f) * size(1, 1, 1 - .30 * f), 'awn': ry(36 * bounce(t, .05, .5)) , 'poles': ry(-70 * g), 'table': size(1, 1, 1 - .5 * g) * ry(9 * g),
        'drawer': ry(-14 * g) * move(-.1 * g, 0, -.2 * g) * size(1, 1, 1 - .5 * g), 'rack': size(1, 1, 1 - .6 * g) * ry(14 * g), 'boot': move(1.55 * g, -1.0 * g, -2.35 * b + .5 * bump(t, .1, .3, .6)) * ry(82 * b) * rz(-30 * g),
        'pipe': rx(48 * f) * ry(-20 * f), 'pot': move(-.1 * g, -.15 * g, .3 * bump(t, .2, .35, .5)) * ry(-80 * g) * move(0, 0, .28 * g), 'steps': rx(-20 * g), 'bell': move(.2 * g, -.1 * g, -1.7 * bounce(t, .1, .5)) * ry(80 * g), 'axle_f': rz(24 * f) * ry(-12 * f) * move(-.2 * f, -.3 * f), 'axle_b': rz(-16 * f),
        'dust': size(.3 + 1.0 * ramp(t, .25, .8)) * size(1, 1, max(.001, 1.2 * bump(t, .25, .45, .95))) if .25 < t < .95 else size(0)})
    return drop(p, 'lamp', (0, .05, 2.6), (-1.95, .25, 1.0), rz(17) * ry(-40), bounce(t, .15, .62), .7)
m.clip('idle', 3.2, idle); m.clip('work', 1.8, work); m.clip('build', 3.0, build); m.clip('death', 1.5, death); m.clip('walk', 1.5, walk, speed=2 * pi * .46 / 1.5)
m.done()
