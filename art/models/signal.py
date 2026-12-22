"""Signal Wagon: a small radio wagon under a great dish; behind it a telescope mast with lamp and strings of signal flags."""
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

m = Lean('signal', 'Signal Wagon', height=5.3, side='rig', about='Dish, flags and lamps: shows hidden things and lets the Bosun come.')
m.bone('root', (0, 0, 0), (0, 0, .2)); m.bone('exit', (0, -1.9, 0), (0, -1.9, .2), 'root')
m.bone('axle_f', (0, -.85, .36), (0, -.85, .56), 'root'); m.bone('axle_b', (0, .95, .36), (0, .95, .56), 'root')
m.bone('body', (0, 0, .6), (0, 0, .9), 'root'); m.bones_lr('leg', (.6, .9, .7), (.6, .9, .9), 'body')
m.bone('turn', (0, -.35, 1.85), (0, -.35, 2.05), 'body'); m.bone('dish', (0, -.35, 2.95), (0, -.35, 3.15), 'turn')
m.bone('mast1', (0, 1.25, 1.7), (0, 1.25, 1.9), 'body'); m.bone('mast2', (0, 1.25, 2.8), (0, 1.25, 3.0), 'mast1'); m.bone('mast3', (0, 1.25, 3.9), (0, 1.25, 4.1), 'mast2')
m.bones_lr('flags', (.05, 1.25, 4.75), (.05, 1.25, 4.95), 'mast3')
m.bone('lamp', (0, 1.25, 5.05), (0, 1.25, 5.25), 'mast3'); m.bone('search', (-.6, -1.08, 1.82), (-.6, -1.08, 2.0), 'body'); m.bone('horn', (.72, -.95, 1.45), (.72, -.95, 1.65), 'body')
AX = Vector((0, -cos(math.radians(38)), sin(math.radians(38)))); D = Vector((0, -.35, 2.95))
m.bone('wave1', D, D + Vector((0, 0, .2)), 'dish', hidden=True); m.bone('wave2', D, D + Vector((0, 0, .2)), 'dish', hidden=True)

for b, y in (('axle_f', -.85), ('axle_b', .95)):
    for x in (-.66, .66): m.tyre(b, (x, y, .36), .36, .26, rot=ry(90), seg=9)
m.span('body', (-.45, -1.35, .36), (.45, 1.45, .7), DARK, metal=True)
m.span('body', (-.78, -1.3, .74), (.78, 1.45, 1.25), ORANGE); m.span('body', (-.76, -1.28, 1.25), (.76, 1.43, 1.66), CREAM); m.span('body', (-.86, -1.42, 1.66), (.86, 1.55, 1.77), ORANGE); m.span('body', (-.76, -1.3, 1.77), (.76, 1.44, 1.84), CREAM); m.span('body', (.28, .35, 1.84), (.7, .85, 1.88), ORANGE)
m.span('body', (-.6, -1.34, 1.22), (.6, -1.26, 1.58), WARM, glow=2)
for x in (-.74, .74): m.box('body', (x, .35, 1.42), (.1, .9, .3), WARM, glow=2)
for x in (-.52, .52): m.ball('body', (x, -1.36, .98), (.13, .09, .13), WARM, seg=6, rings=4, glow=3)
m.span('body', (-.8, -1.48, .5), (.8, -1.34, .68), STEEL, metal=True)
# legs that fold out
m.tube([(.6, .9, .7), (1.45, 1.35, .55), (1.5, 1.38, .1)], .08, STEEL, 'leg_l', seg=5, mirror=True, metal=True); m.lathe('leg_l', (1.5, 1.38, 0), [(.2, 0), (.14, .1)], YELLOW, seg=6, mirror=True)
# dish on a turning head
m.lathe('turn', (0, -.35, 1.8), [(.42, 0), (.4, .16), (.2, .24)], DARK, seg=8, metal=True); m.tube([(0, -.35, 2.0), (0, -.35, 2.95)], .15, STEEL, 'turn', seg=6, metal=True)
m.box('turn', (0, -.35, 2.85), (.5, .3, .3), BRASS, metal=True)
face = rx(-52)
C = D + AX * .05; R = 1.3
m.lathe('dish', C, [(.2, 0), (.7, .1), (1.1, .34), (1.0, .3), (.3, .06)], ORANGE, seg=14, rot=face)
m.ring('dish', C, [(1.06, .3), (R, .48), (R, .6), (1.0, .4)], TEAM, seg=14, rot=face); m.lathe('dish', C, [(.7, .1), (1.14, .52), (.62, .22), (.2, .15)], CREAM, seg=14, rot=face)
f = lambda x, y, z: C + face.q @ Vector((x, y, z))
for a in (.5, 2.6, 4.7): m.tube([f(cos(a) * .95, sin(a) * .95, .34), f(0, 0, 1.0)], .045, DARK, 'dish', seg=4)
m.ball('dish', f(0, 0, 1.02), .2, '#ff9a3a', seg=7, rings=5, glow=4)
for b in ('wave1', 'wave2'): m.ring(b, f(0, 0, 1.1), [(.92, 0), (1.0, 0), (1.0, .08), (.92, .08)], WARM, seg=14, rot=face, glow=3)
# mast in three pieces
m.tube([(0, 1.25, 1.6), (0, 1.25, 2.85)], .15, DARK, 'mast1', seg=6, metal=True); m.tube([(0, 1.25, 2.75), (0, 1.25, 3.95)], .115, ORANGE, 'mast2', seg=6); m.tube([(0, 1.25, 3.85), (0, 1.25, 4.9)], .08, CREAM, 'mast3', seg=5)
m.ball('lamp', (0, 1.25, 5.05), .19, '#ff9a3a', seg=7, rings=5, glow=4); m.lathe('lamp', (0, 1.25, 5.2), [(.24, 0), (.05, .16)], DARK, seg=7)
top, foot = Vector((.05, 1.25, 4.75)), Vector((1.5, 1.38, .15)); m.tube([top, foot], .035, DARK, 'flags_l', seg=3, mirror=True)
cols = ((YELLOW, TEAM, CREAM, ORANGE), (ORANGE, CREAM, TEAM, YELLOW))
for k, side in ((1, 'flags_l'), (-1, 'flags_r')):
    for i in range(4):
        p = top.lerp(foot, .06 + .19 * i); q = top.lerp(foot, .06 + .19 * i + .16); w = .62
        o = [(p.x, p.z), (q.x, q.z), (q.x + w, q.z + .08), (p.x + w, p.z + .02)]
        o = [(x * k, z) for x, z in (o if k > 0 else o[::-1])]; m.prism(side, o, (p.y + q.y) / 2 - .035, (p.y + q.y) / 2 + .035, cols[k < 0][i])
# searchlight on the roof
SQ = rz(-14) * face; SP = Vector((-.6, -1.02, 2.02))
m.box('search', (-.6, -1.08, 1.92), (.13, .13, .24), DARK); m.lathe('search', SP, [(.12, 0), (.24, .07), (.27, .3)], ORANGE, seg=8, rot=SQ); m.lathe('search', SP + SQ.q @ Vector((0, 0, .29)), [(.23, 0), (.17, .05)], WARM, seg=8, rot=SQ, glow=4)
# brass horn
m.lathe('horn', (.72, -.95, 1.45), [(.07, 0), (.1, .3), (.2, .55), (.38, .7), (.3, .66), (.06, .4)], BRASS, seg=8, rot=rz(35) * face, metal=True)
m.dust(r=.7)

def fold(o):
    d = 1 - o('dish'); a, b, c = (1 - o(x) for x in ('m1', 'm2', 'm3')); k = o('leg'); g = o('flags')
    return {'dish': rx(52 * d), 'turn': move(0, 0, -.9 * d), 'mast1': move(0, 0, -1.1 * a), 'mast2': move(0, 0, -1.08 * b), 'mast3': move(0, 0, -.9 * c), 'leg_l': size(max(k, .05)), 'leg_r': size(max(k, .05)),
            'flags_l': size(g), 'flags_r': size(g), 'horn': size(max(.05, o('horn'))), 'search': size(max(.05, o('horn'))), 'body': move(0, 0, .05 * (1 - k))}
OPEN = lambda p: 1.0
def idle(t): return merge(fold(OPEN), {'turn': rz(32 * wave(t)), 'search': rz(-24 * wave(t)), 'dish': rx(4 * wave(t, 0, 2)), 'flags_l': rx(5 * wave(t, 0, 2)) * rz(-7 * wave(t, 0, 2)), 'flags_r': rx(5 * wave(t, 0, 2)) * rz(8 * wave(t, 0, 2)), 'lamp': size(1 + .12 * wave(t, 0, 2))})
def ring(t): return move(*(AX * 1.3 * t)) * size(.35 + .8 * t if 0 < t < .96 else 0)
def work(t):
    return merge(fold(OPEN), {'turn': rz(360 * t), 'search': rz(38 * wave(t, 0, 2)), 'dish': rx(6 * wave(t, 0, 2)), 'wave1': ring((t * 2) % 1), 'wave2': ring((t * 2 + .5) % 1), 'flags_l': rx(9 * wave(t, 0, 2)) * rz(-10 * wave(t, 0, 2)), 'flags_r': rx(9 * wave(t, 0, 2)) * rz(10 * wave(t, 0, 2)),
        'lamp': size(1 + .45 * max(0, wave(t, 0, 4))), 'horn': size(1 + .12 * max(0, wave(t, 0, 4))), 'body': move(0, 0, .015 * abs(wave(t, 0, 4)))})
KEY = {'leg': (.03, .22), 'm1': (.15, .4), 'dish': (.3, .62), 'm2': (.35, .6), 'm3': (.55, .78), 'flags': (.76, .98), 'horn': (.6, .75)}
def build(t): return merge(fold(lambda p: ramp(t, *KEY[p])), {'turn': rz(-40 * bump(t, .5, .7, .95))})
def walk(t): return merge(fold(lambda p: 0.0), {'axle_f': rx(-360 * t), 'axle_b': rx(-360 * t), 'body': move(0, 0, .025 * wave(t, 0, 2)) * ry(1.6 * wave(t))})
def death(t):
    f = bounce(t, .06, .4); g = ramp(t, .1, .6); h = bounce(t, .12, .66)
    return merge(fold(OPEN), {'body': move(0, 0, -.2 * f) * ry(10 * f) * rx(-4 * f), 'turn': rx(-20 * h) * ry(24 * h), 'dish': move(.25 * h, -.55 * h, -.95 * h) * rx(-30 * h) * rz(20 * h), 'mast1': ry(-38 * h), 'mast2': ry(-62 * h), 'mast3': ry(-40 * h) * rx(8 * h),
        'flags_l': ry(60 * h) * size(1 - .35 * h), 'flags_r': size(1 - .4 * h) * ry(20 * h), 'horn': move(.2 * g, -.2 * g, -1.0 * h) * ry(60 * g), 'axle_f': rz(12 * f), 'axle_b': rz(-8 * f), 'leg_l': ry(12 * g),
        'dust': size(.3 + 1.0 * ramp(t, .25, .8)) * size(1, 1, max(.001, 1.2 * bump(t, .25, .45, .95))) if .25 < t < .95 else size(0)})
m.clip('idle', 4.0, idle); m.clip('work', 2.4, work); m.clip('build', 3.0, build); m.clip('death', 1.5, death); m.clip('walk', 1.2, walk, speed=2 * pi * .36 / 1.2)
m.done()
