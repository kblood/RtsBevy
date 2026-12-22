"""Rivet: foot soldier. A small woman under a large helmet with a lamp, behind a rivet gun as long as she is tall."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from forge import *

ORANGE, CREAM, DARK, STEEL, BRASS, YELLOW, BLACK, LAMP = '#f07a2a', '#f3e3c0', '#3f4756', '#9aa7b5', '#d9a441', '#ffc72e', '#23262e', '#ffd27a'
SMOKE = '#8d8a90'

class Lean(Model):       # thrifty shapes: small things get few sides, spikes are plain cones, small boxes have sharp edges
    def raw(self, verts, faces, weights, color, **kw):       # flat ends of tubes and lathes: one polygon and no middle point
        n = getattr(self, 'ends', 0); self.ends = 0
        if n:
            b = len(verts) - 1 - n; faces = [list(range(n, 0, -1))] + faces[n:-n] + [list(range(b, b + n))]
            faces = [[i - 1 for i in f] for f in faces]; verts = verts[1:-1]; weights = weights if isinstance(weights, str) else weights[1:-1]
        super().raw(verts, faces, weights, color, **kw)
    def lathe(self, bone, at, profile, color, seg=12, **kw):
        self.ends = seg; super().lathe(bone, at, profile, color, seg=seg, **kw)
    def ball(self, bone, at, r, color, seg=10, rings=7, **kw):
        x = max(r) if isinstance(r, tuple) else r; s, g = (5, 3) if x < .036 else (6, 4) if x < .062 else (7, 5) if x < .125 else (9, 6) if x < .2 else (12, 8)
        super().ball(bone, at, r, color, seg=min(seg, s), rings=min(rings, g), **kw)
    def tube(self, path, radii, color, bones, seg=8, **kw):
        x = max(max(r) if isinstance(r, (tuple, list)) else r for r in (radii if isinstance(radii, (tuple, list)) else [radii]))
        n = min(seg, 4 if x < .036 else 5 if x < .05 else 6 if x < .085 else 8 if x < .16 else 14); self.ends = n if kw.get('cap', True) else 0
        super().tube(path, radii, color, bones, seg=n, **kw)
    def spike(self, bone, base, tip, r, color, seg=6, flat=1.0, **kw):
        a, b = Vector(base), Vector(tip); d = (b - a).normalized(); s = (Vector((1, 0, 0)) if abs(d.x) < .9 else Vector((0, 1, 0))); s = (s - d * s.dot(d)).normalized(); u = d.cross(s); n = min(seg, 4 if r < .025 else 5)
        self.raw([a + s * r * cos(2 * pi * i / n) + u * r * flat * sin(2 * pi * i / n) for i in range(n)] + [b], [[i, (i + 1) % n, n] for i in range(n)] + [list(range(n))[::-1]], bone, color, **kw)
    def box(self, bone, at, size3, color, rot=None, bevel=0, taper=1.0, no='', **kw):     # no: faces nobody sees: b t f l k r (bottom top front left back right)
        q = rot.q if rot else Quaternion(); x, y, z = (s / 2 for s in size3); k = taper
        self.raw([Vector(at) + q @ Vector(p) for p in ((-x, -y, -z), (x, -y, -z), (x, y, -z), (-x, y, -z), (-x * k, -y * k, z), (x * k, -y * k, z), (x * k, y * k, z), (-x * k, y * k, z))],
                 [f for f, c in zip([[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], 'btflkr') if c not in no], bone, color, **kw)
    def turn(self, bone, at, profile, colors, seg=8, rot=None, squash=1.0, low=None, top=None, glow=0, metal=False):
        """Like lathe, but every step of the profile has its own colour (None: left out), and ends only where low or top give one."""
        q = rot.q if rot else Quaternion(); at = Vector(at)
        ring = lambda r, h: [at + q @ Vector((r * cos(2 * pi * (j + .5) / seg), r * sin(2 * pi * (j + .5) / seg) * squash, h)) for j in range(seg)]
        for a, b, c in zip(profile, profile[1:], colors):
            if c: self.raw(ring(*a) + ring(*b), [[j, (j + 1) % seg, seg + (j + 1) % seg, seg + j] for j in range(seg)], bone, c, glow=glow, metal=metal and c != TEAM, shade=.05)
        if low: self.raw(ring(*profile[0]), [list(range(seg))[::-1]], bone, low, glow=glow, metal=metal and low != TEAM)
        if top: self.raw(ring(*profile[-1]), [list(range(seg))], bone, top, glow=glow, metal=metal and top != TEAM)
    def cone(self, bone, base, tip, r, color, seg=5, **kw):     # a spike without its bottom
        a, b = Vector(base), Vector(tip); d = (b - a).normalized(); s = (Vector((1, 0, 0)) if abs(d.x) < .9 else Vector((0, 1, 0))); s = (s - d * s.dot(d)).normalized(); u = d.cross(s)
        self.raw([a + s * r * cos(2 * pi * i / seg) + u * r * sin(2 * pi * i / seg) for i in range(seg)] + [b], [[i, (i + 1) % seg, seg] for i in range(seg)], bone, color, **kw)


SKIN, HAIR, LEATHER = '#b9764a', '#a8321f', '#7a4a2a'
m = Lean('rivet', 'Rivet', height=1.7, side='rig', about='Nails things down. The gun is heavier than she is.')
GX, GZ = -.35, .72
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('hips', (0, .03, .54), (0, .03, .70), 'root')
m.bone('chest', (0, .03, .72), (0, .03, 1.02), 'hips')
m.bone('head', (0, .02, 1.06), (0, .02, 1.30), 'chest')
m.bone('helm', (0, .02, 1.34), (0, .02, 1.60), 'head')
m.bone('braid', (0, .24, 1.22), (0, .40, .98), 'head'); m.bone('braid2', (0, .40, .98), (0, .44, .74), 'braid')
m.bone('scarf', (.10, .22, 1.04), (.18, .52, .92), 'chest')
m.bones_lr('arm', (.25, .03, .98), (.40, .12, .74), 'chest')
m.bones_lr('fore', (.40, .12, .74), (.33, -.20, .72), 'arm')
m.bones_lr('thigh', (.13, .03, .54), (.17, -.05, .32), 'hips')
m.bones_lr('shank', (.17, -.05, .32), (.17, .05, .10), 'thigh')
m.bones_lr('foot', (.17, .05, .10), (.17, -.16, .04), 'shank')
m.bone('gun', (GX, .10, GZ), (GX, -.3, GZ), 'root')
m.bone('slide', (GX, -.62, GZ), (GX, -.9, GZ), 'gun'); m.bone('drum', (GX - .13, -.06, GZ), (GX - .3, -.06, GZ), 'gun')
m.bone('flash', (GX, -1.02, GZ), (GX, -1.3, GZ), 'gun', hidden=True)

# ---- body: orange overalls, cream sleeves, belt with tools
m.tube([(0, .03, .46), (0, .03, .64), (0, .03, .84), (0, .03, 1.04)], [(.17, .14), (.235, .18), (.24, .18), (.17, .13)], ORANGE, ['hips', 'chest'], seg=7, cap=False)
m.turn('hips', (0, .03, 0), [(.255, .575), (.255, .665)], [LEATHER], seg=7, squash=.82)
m.box('hips', (.25, -.02, .54), (.13, .17, .19), LEATHER, no='r'); m.box('hips', (0, -.18, .62), (.13, .05, .11), BRASS, no='k', metal=True)
m.box('hips', (.10, .23, .54), (.18, .10, .17), YELLOW, no='f')
# scarf in the player's colour, with a long flying end
m.turn('chest', (0, .02, 0), [(.275, .91), (.315, 1.01), (.17, 1.13)], [TEAM, TEAM], seg=8, squash=.88)
m.tube([(.08, .22, 1.04), (.17, .42, 1.0), (.24, .68, .90)], [(.10, .04), (.13, .04), (.17, .03)], TEAM, 'scarf', seg=4, up=(1, 0, 0))
# head: face, braid
m.ball('head', (0, .0, 1.24), (.215, .20, .185), SKIN, seg=7, rings=5)
for s in (1, -1): m.box('head', (s * .09, -.195, 1.265), (.07, .04, .095), BLACK, no='kt')
m.box('head', (.02, -.19, 1.15), (.13, .03, .04), '#ffffff', no='kb'); m.spike('head', (0, -.185, 1.23), (0, -.27, 1.195), .045, '#d98f60', seg=4)
m.ball('head', (0, .12, 1.23), (.225, .14, .18), HAIR, seg=7, rings=4)
m.tube([(0, .22, 1.22), (0, .37, 1.12), (0, .45, .94), (0, .47, .78)], [.085, .105, .10, .075], HAIR, ['braid', 'braid2'], seg=5); m.cone('braid2', (0, .465, .82), (0, .50, .60), .105, TEAM)
# helmet: a large yellow miner's helmet with the lamp of a locomotive
m.turn('helm', (0, .02, 0), [(.30, 1.32), (.395, 1.33), (.385, 1.385), (.295, 1.40), (.295, 1.47), (.245, 1.60), (.13, 1.68)], [BLACK, YELLOW, YELLOW, TEAM, YELLOW, YELLOW], seg=9, top=YELLOW)
m.box('helm', (0, .06, 1.675), (.11, .46, .11), CREAM, taper=.75, no='b')
m.turn('helm', (0, -.22, 1.52), [(.10, -.06), (.15, .13)], [BRASS], seg=8, rot=rx(-72), metal=True); m.cone('helm', (0, -.335, 1.557), (0, -.40, 1.58), .14, '#ffe08a', seg=8, glow=3)
# ---- arms and legs
m.tube([(.24, .03, .99), (.33, .08, .86), (.40, .12, .74)], [.10, .10, .085], CREAM, 'arm_l', seg=6, cap=False, mirror=True)
m.tube([(.40, .12, .74), (.345, -.13, .72)], [.085, .075], CREAM, 'fore_l', seg=5, cap=False, mirror=True); m.ball('fore_l', (.33, -.19, .72), (.11, .115, .105), LEATHER, seg=5, rings=3, mirror=True)
m.tube([(.13, .03, .57), (.17, -.05, .31)], [.13, .115], ORANGE, 'thigh_l', seg=5, cap=False, mirror=True); m.box('thigh_l', (.172, -.14, .34), (.16, .07, .16), STEEL, no='k', mirror=True)
m.tube([(.17, -.05, .34), (.17, .05, .12)], [.10, .11], DARK, 'shank_l', seg=6, cap=False, mirror=True)
m.box('foot_l', (.17, -.04, .07), (.21, .37, .14), LEATHER, taper=.82, mirror=True)
# ---- the gun
g = lambda y, x=0, z=0: (GX + x, y, GZ + z)
F = rx(-90)       # a turned shape that points forward
m.box('gun', g(.05), (.25, .52, .29), ORANGE, taper=.86, no='b'); m.box('gun', g(.05, 0, .16), (.10, .46, .05), CREAM, no='b')
m.turn('gun', g(.70), [(.07, 0), (.155, .10), (.155, .30), (.09, .40)], [BRASS, STEEL, BRASS], seg=7, rot=F, low=BRASS, metal=True)
m.turn('gun', g(-.18), [(.105, 0), (.105, .56)], [DARK], seg=6, rot=F, metal=True)
m.turn('slide', g(-.60), [(.10, 0), (.175, .04), (.175, .17), (.205, .18), (.205, .30), (.175, .31), (.175, .42)], [STEEL, STEEL, None, YELLOW, YELLOW, STEEL], seg=8, rot=F, top=BLACK, metal=True)
m.turn('drum', g(-.06, -.10, .02), [(.24, 0), (.24, .20), (.12, .24)], [STEEL, YELLOW], seg=8, rot=ry(-90), top=BRASS, low=DARK, metal=True)
m.box('gun', g(-.44, .12, .10), (.24, .09, .09), LEATHER, no='l'); m.box('gun', g(.22, 0, .20), (.08, .08, .14), LEATHER, no='b')
m.cone('flash', g(-.98), g(-1.42), .19, '#ffd66a', seg=5, glow=4)
for x, z in ((.26, .12), (-.26, .12), (0, -.28)): m.cone('flash', g(-1.0), g(-1.22, x, z), .09, '#ff9a3a', seg=4, glow=3)
# ---- moving
def world(p, bone, at, turn, k):       # a bone set in model space (blended in with k), whatever its parent does
    d = m.deltas(p, m.bones[bone][2])[m.bones[bone][2]]; q = d.to_quaternion().inverted() @ turn.q
    return Pose(Quaternion().slerp(q, k), (d.inverted() @ Vector(at) - m.bones[bone][0]) * smooth(min(k * 4, 1)))
LEGS = [dict(u='thigh_l', l='shank_l', f='foot_l', phase=0), dict(u='thigh_r', l='shank_r', f='foot_r', phase=.5)]
HL, HR = Vector((GX + .19, -.46, GZ + .12)), Vector((GX + .02, .22, GZ + .22))
def hold(p, l=True, r=True):
    if l: m.reach(p, 'arm_l', 'fore_l', m.point(p, 'gun', HL), bend=(.8, .2, -.7))
    if r: m.reach(p, 'arm_r', 'fore_r', m.point(p, 'gun', HR), bend=(-.9, .7, -.2))
    return p
def pose(h=(0, 0, 0), hips=(0, 0, 0), chest=(0, 0, 0), head=(0, 0, 0), gun=(0, 0, 0), g=(0, 0, 0), scarf=(0, 0), braid=(0, 0)):
    """All turns are (rx, ry, rz) in degrees; gun moves with the hips' shift."""
    r = lambda a: rz(a[2]) * ry(a[1]) * rx(a[0])
    return {'hips': move(*h) * r(hips), 'chest': r((chest[0], chest[1], chest[2] - 16)), 'head': r((head[0], head[1], head[2] + 16)), 'gun': move(h[0] + g[0], h[1] + g[1], h[2] + g[2]) * r(gun),
            'scarf': rx(scarf[0]) * rz(scarf[1]), 'braid': rx(braid[0]) * rz(braid[1]), 'braid2': rx(braid[0] * .7) * rz(braid[1])}

def idle(t):
    b = wave(t); l = track(t, (0, 0), (.30, 0), (.42, 26), (.58, 26), (.70, -18), (.84, -18), (1, 0))
    p = pose((.012 * wave(t, .1), 0, -.012 + .012 * b), chest=(2 * b, 0, 0), head=(-2 * b, 0, l), gun=(2 * b, 0, 1.5 * wave(t, .2)), g=(0, 0, .008 * b), scarf=(8 * wave(t, .3), 8 * wave(t, .1)), braid=(4 * wave(t, .2), 8 * wave(t, .4)))
    return hold(m.plant(p, LEGS))
m.clip('idle', 2.6, idle)

STRIDE, DUTY, WT = .62, .52, .48
def walk(t):
    up = abs(sin(2 * pi * (t + .02))); s = wave(t, .02)
    p = pose((.02 * s, 0, -.075 + .065 * up), hips=(-7, 3 * s, 7 * s), chest=(-5, -3 * s, -9 * s), head=(8, 0, 2 * s), gun=(-3 + 6 * wave(t, .1, 2), 0, 3 * s), g=(0, 0, .015 * wave(t, .4, 2)),
             scarf=(26 + 12 * wave(t, .1, 2), 10 * s), braid=(34 + 14 * wave(t, .3, 2), -12 * s))
    p['helm'] = rx(3 * wave(t, .45, 2)) * move(0, 0, .012 * wave(t, .5, 2))
    m.step(p, t, LEGS, STRIDE, .15, DUTY); return hold(p)
m.clip('walk', WT, walk, speed=STRIDE / (DUTY * WT))

def attack(t):        # braces, then one bang that shoves her back
    wind, k = bump(t, 0, .20, .30), track(t, (0, 0), (.24, 0), (.32, 1), (.50, .55), (1, 0)); sh = math.exp(-9 * max(0, t - .27)) * sin(60 * (t - .27)) if t > .27 else 0
    p = pose((0, -.05 * wind + .17 * k, -.05 * wind - .07 * k), hips=(-5 * wind + 10 * k, 0, 0), chest=(-5 * wind + 19 * k, 0, 8 * k), head=(-4 * wind - 20 * k + 5 * sh, 0, 0), gun=(-3 * wind + 21 * k + 3 * sh, 0, 0), g=(0, .10 * k - .03 * wind, .03 * k),
             scarf=(-24 * k, 0), braid=(-26 * k, 6 * sh))
    p['helm'] = rx(-16 * bump(t, .28, .42, .8)) * move(0, 0, .03 * bump(t, .28, .38, .55)); p['slide'] = move(0, track(t, (0, 0), (.16, .0), (.24, -.05), (.30, .20), (.6, .16), (.8, 0), (1, 0)), 0)
    p['drum'] = rx(-90 * ramp(t, .5, .85)); p['flash'] = size(1.25 * bump(t, .23, .28, .42) + .001)
    return hold(m.plant(p, LEGS))
m.clip('attack_a', .7, attack)
m.attack('attack_a', 'Rivet', 'projectile', .19, 5.0, BRASS, bone='slide', at=g(-1.0))

def death(t):         # thrown back, legs up, helmet rolls off, the gun drops
    f, b = ramp(t, .04, .42), bump(t, .42, .54, .68); k = 1 - f
    p = {'hips': move(0, .42 * ramp(t, 0, .45), .20 * sin(pi * clamp(t / .42)) - .37 * f + .05 * b) * rx(84 * f), 'chest': rx(10 * f + 8 * b) * rz(-16 * k), 'head': rx(-8 * f - 14 * b) * rz(16 * k + 30 * ramp(t, .6, .9)),
         'scarf': rx(-60 * f) * rz(40 * f), 'braid': rx(-60 * f) * rz(50 * f)}
    p['gun'] = move(-.12 * f, -.10 * f, .10 * sin(pi * f) - .49 * f + .06 * b) * rz(-22 * f) * ry(14 * f) * rx(4 * f)
    h = ramp(t, .26, .80)       # the helmet flies off, lands beside her and rocks
    if h: p['helm'] = world(p, 'helm', Vector((.66 * h, .10 + 1.02 * h, lerp(1.0, .06, h * h) + .5 * sin(pi * h))), rz(-60 * h) * rx(-360 * h) * ry(14 * sin(26 * t) * (1 - ramp(t, .8, 1)) * ramp(t, .74, .82)), h)
    if t < .06: hold(p)
    q = {'arm_l': ry(-46) * rx(20), 'fore_l': rx(-34) * rz(20), 'arm_r': ry(52) * rx(44 - 58 * ramp(t, .55, .72)), 'fore_r': rx(-20 + 14 * ramp(t, .55, .72))}
    e = hold(pose()); c = ramp(t, .03, .25)
    for n in q: p[n] = blend({n: e[n]}, {n: q[n]}, c)[n]
    e = m.plant(pose(), LEGS); kick = bump(t, .1, .36, .75)
    for n, v in (('thigh_l', rx(14 + 48 * kick)), ('shank_l', rx(-30 - 30 * kick)), ('foot_l', rx(-10)), ('thigh_r', rx(0 + 66 * kick) * ry(-10)), ('shank_r', rx(-4 - 40 * kick)), ('foot_r', rx(-10))): p[n] = blend({n: e[n]}, {n: v}, c)[n]
    return p
m.clip('death', 1.3, death)

def spawn(t):         # jumps in, lands deep, helmet slides over her eyes and is pushed up again
    a = clamp(t / .42); z = .9 * (1 - a * a); sq = bump(t, .38, .50, .74)
    p = pose((0, 0, -.17 * sq), hips=(-12 * sq, 0, 0), chest=(-10 * sq, 0, 0), head=(-8 * sq, 0, 0), gun=(-10 * sq + 10 * (1 - a), 0, 0), g=(0, 0, -.08 * sq), scarf=(-50 * (1 - a) + 20 * sq, 0), braid=(-70 * (1 - a) + 20 * sq, 0))
    p['root'] = move(0, .3 * (1 - a), 0) * size(.4 + .6 * ramp(t, 0, .22)); hold(m.plant(p, LEGS)); p['root'].loc.z = z
    p['helm'] = rx(-20 * bump(t, .42, .56, .86)) * move(0, -.03 * bump(t, .42, .56, .86), -.05 * bump(t, .42, .56, .86) + .12 * bump(t, .2, .4, .46)); return p
m.clip('spawn', .9, spawn)
m.done()
