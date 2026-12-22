"""Torcher: the welder. A barrel of a man with a huge moustache under a welding mask, two gas tanks taller than his head and a long
torch. Short cone of fire; the same torch mends machines."""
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


SKIN, HAIR, APRON, GLOVE = '#d59a6c', '#fff2d6', '#8a5430', '#f3e3c0'
m = Lean('torcher', 'Torcher', height=1.8, side='rig', about='Burns what is near, welds what is broken.')
GX, GZ = -.30, .74
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('hips', (0, .02, .48), (0, .02, .66), 'root')
m.bone('chest', (0, .03, .70), (0, .03, 1.10), 'hips')
m.bone('head', (0, -.06, 1.12), (0, -.06, 1.40), 'chest')
m.bone('mask', (0, -.05, 1.38), (0, -.30, 1.38), 'head')
m.bones_lr('tache', (.05, -.27, 1.13), (.30, -.24, 1.10), 'head')
m.bones_lr('tank', (.19, .34, .80), (.19, .34, 1.60), 'chest')
m.bones_lr('arm', (.35, .02, 1.06), (.52, .06, .84), 'chest')
m.bones_lr('fore', (.52, .06, .84), (.40, -.20, .74), 'arm')
m.bones_lr('thigh', (.17, .02, .48), (.21, -.05, .29), 'hips')
m.bones_lr('shank', (.21, -.05, .29), (.21, .04, .10), 'thigh')
m.bones_lr('foot', (.21, .04, .10), (.21, -.2, .04), 'shank')
m.bone('gun', (GX, .10, GZ), (GX, -.3, GZ), 'root')
N = Vector((GX, -1.02, GZ))
m.bone('pilot', N, N + Vector((0, -.2, 0)), 'gun')
m.bone('fire', N, N + Vector((0, -1, 0)), 'gun', hidden=True); m.bone('fire2', N, N + Vector((0, -1, 0)), 'gun', hidden=True)
m.bone('spark', N + Vector((0, -.12, 0)), N + Vector((0, -.12, .2)), 'gun', hidden=True)

# ---- body: a barrel in an apron
m.tube([(0, .02, .40), (0, .02, .62), (0, .02, .90), (0, .04, 1.14)], [(.26, .20), (.36, .28), (.39, .29), (.27, .19)], ORANGE, ['hips', 'chest'], seg=8, cap=False)
m.tube([(0, -.225, 1.04), (0, -.31, .84), (0, -.32, .62), (0, -.27, .28)], [(.17, .03), (.27, .04), (.29, .04), (.28, .03)], APRON, ['chest', 'hips'], seg=4, up=(1, 0, 0), cap=False)
m.box('hips', (0, .02, .60), (.75, .59, .09), DARK, no='bt'); m.box('hips', (0, -.345, .60), (.17, .06, .14), BRASS, no='k', metal=True)
# ---- head: hood, moustache, mask with a glowing slit
m.ball('head', (0, -.02, 1.30), (.265, .255, .265), ORANGE, seg=6, rings=5); m.ball('head', (0, -.12, 1.25), (.19, .17, .17), SKIN, seg=6, rings=4)
m.spike('head', (0, -.27, 1.22), (0, -.37, 1.185), .06, '#e07f55', seg=5)
for s in (1, -1): m.box('head', (s * .085, -.262, 1.31), (.07, .05, .09), BLACK, no='kbt')
m.tube([(.0, -.29, 1.16), (.16, -.33, 1.11), (.33, -.28, 1.10), (.45, -.22, 1.24)], [(.05, .05), (.095, .07), (.07, .055), (.012, .012)], HAIR, 'tache_l', seg=4, cap=False, mirror=True)
m.raw([(-.23, -.20, 1.54), (.23, -.20, 1.54), (.28, -.24, 1.34), (.17, -.36, 1.19), (-.17, -.36, 1.19), (-.28, -.24, 1.34), (-.13, -.36, 1.50), (.13, -.36, 1.50), (.15, -.40, 1.34), (-.15, -.40, 1.34),
       (.27, -.02, 1.48), (-.27, -.02, 1.48), (.27, -.04, 1.32), (-.27, -.04, 1.32)],
      [[6, 9, 8, 7], [9, 4, 3, 8], [0, 5, 9, 6], [5, 4, 9], [1, 7, 8, 2], [2, 8, 3], [0, 6, 7, 1], [1, 2, 12, 10], [5, 0, 11, 13], [0, 1, 10, 11], [10, 12, 13, 11], [12, 2, 3, 4, 5, 13]], 'mask', STEEL, metal=True)
m.box('mask', (0, -.395, 1.43), (.34, .07, .135), BLACK, no='k'); m.box('mask', (0, -.425, 1.43), (.27, .04, .07), '#ffc23e', glow=2, no='kbtlr')
for s in (1, -1): m.turn('mask', (s * .245, -.05, 1.40), [(.08, 0), (.08, .07)], [BRASS], seg=5, rot=ry(s * 90), top=BRASS, metal=True)
# ---- the tanks: taller than he is
m.box('chest', (0, .27, 1.02), (.58, .12, .42), DARK, no='f')
for s, b in ((1, 'tank_l'), (-1, 'tank_r')):
    x = s * .20
    m.turn(b, (x, .43, 0), [(.12, .64), (.19, .72), (.19, 1.04), (.19, 1.18), (.19, 1.46), (.08, 1.60), (.08, 1.68)], [TEAM, TEAM, YELLOW, TEAM, TEAM, BRASS], seg=6, low=DARK)
    m.box(b, (x, .43, 1.71), (.24, .09, .08), CREAM, no='b')
m.tube([(-.20, .42, 1.62), (-.54, .34, 1.24), (-.54, .34, .80), (GX, .20, GZ)], .045, BLACK, ['chest', 'chest', 'chest', 'gun'], seg=3, blendness=1.0, cap=False)
# ---- arms and legs
m.tube([(.33, .02, 1.07), (.44, .04, .96), (.52, .06, .84)], [.14, .135, .11], ORANGE, 'arm_l', seg=6, cap=False, mirror=True)
m.tube([(.52, .06, .86), (.42, -.15, .76)], [.11, .135], GLOVE, 'fore_l', seg=6, cap=False, mirror=True); m.ball('fore_l', (.395, -.21, .74), (.135, .14, .125), GLOVE, seg=5, rings=3, mirror=True)
m.tube([(.17, .02, .50), (.21, -.05, .28)], [.155, .145], DARK, 'thigh_l', seg=5, cap=False, mirror=True); m.tube([(.21, -.05, .31), (.21, .04, .12)], [.135, .145], DARK, 'shank_l', seg=5, cap=False, mirror=True)
m.box('foot_l', (.21, -.06, .075), (.26, .42, .15), BLACK, taper=.82, no='b', mirror=True); m.box('foot_l', (.21, -.23, .10), (.24, .12, .13), YELLOW, taper=.8, no='bk', mirror=True)
# ---- the torch
g = lambda y, x=0, z=0: (GX + x, y, GZ + z)
F = rx(-90)       # a turned shape that points forward
m.turn('gun', g(.26), [(.065, 0), (.065, .84)], [BRASS], seg=5, rot=F, low=BRASS, metal=True); m.box('gun', g(.02), (.16, .30, .18), DARK); m.box('gun', g(-.02, 0, .125), (.07, .15, .10), YELLOW, no='b')
m.turn('gun', g(-.50), [(.075, 0), (.13, .20), (.10, .25), (.17, .44), (.21, .45), (.21, .53), (.14, .54)], [STEEL, STEEL, STEEL, None, ORANGE, ORANGE], seg=7, rot=F, top=BLACK, metal=True)
m.cone('pilot', g(-1.0), g(-1.27), .10, '#7fd4ff', seg=5, glow=3)
m.turn('fire', g(-1.0), [(.09, 0), (.24, .62), (.42, 1.45), (.12, 1.95)], ['#fff3b8', '#ffc23e', '#f2521a'], seg=6, rot=F, top='#f2521a', glow=2)
for (x, z, y, r), c in zip(((.36, .20, -2.2, .20), (-.34, .30, -2.05, .20), (.05, .46, -1.95, .18)), ('#ffc23e', '#f2521a', '#ffc23e')): m.cone('fire2', g(y + .75, x * .45, z * .45), g(y - .15, x * 1.25, z * 1.25), r, c, seg=4, glow=2)
for i in range(6):
    a = 2 * pi * i / 6; m.cone('spark', g(-1.14), g(-1.14 + .02 * (i % 2), .36 * cos(a), .36 * sin(a)), .06, '#fff3b8', seg=3, glow=2)
m.ball('spark', g(-1.14), .11, '#7fd4ff', seg=5, rings=3, glow=3)
# ---- moving
LEGS = [dict(u='thigh_l', l='shank_l', f='foot_l', phase=0), dict(u='thigh_r', l='shank_r', f='foot_r', phase=.5)]
HL, HR = Vector((GX + .10, -.44, GZ + .06)), Vector((GX - .02, .10, GZ + .10))
def hold(p, l=True, r=True):
    if l: m.reach(p, 'arm_l', 'fore_l', m.point(p, 'gun', HL), bend=(.8, .1, -.7))
    if r: m.reach(p, 'arm_r', 'fore_r', m.point(p, 'gun', HR), bend=(-.9, .6, -.1))
    return p
def pose(h=(0, 0, 0), hips=(0, 0, 0), chest=(0, 0, 0), head=(0, 0, 0), gun=(0, 0, 0), g=(0, 0, 0), tanks=0, tache=0, mask=0):
    r = lambda a: rz(a[2]) * ry(a[1]) * rx(a[0])
    return {'hips': move(*h) * r(hips), 'chest': r((chest[0], chest[1], chest[2] - 14)), 'head': r((head[0], head[1], head[2] + 14)), 'gun': move(h[0] + g[0], h[1] + g[1], h[2] + g[2]) * r(gun),
            'tank_l': rx(tanks) * ry(tanks * .4), 'tank_r': rx(-tanks) * ry(tanks * .4), 'tache_l': ry(-tache), 'tache_r': ry(tache), 'mask': rx(mask)}
def flick(p, t, k=1.0): p['pilot'] = size(1, 1 + .22 * k * wave(t, 0, 7) + .15 * k * wave(t, .3, 4), 1); return p

def idle(t):          # breathes with the belly, twitches the moustache
    b = wave(t); tw = bump(t, .58, .63, .68) + bump(t, .70, .75, .80)
    p = pose((.02 * wave(t, .1), 0, -.012 + .012 * b), hips=(0, 1.5 * wave(t, .1), 0), chest=(2.5 * b, 0, 0), head=(-2 * b, 5 * bump(t, .5, .65, .9), 12 * wave(t, .05)), gun=(3 * b, 0, 3 * wave(t, .2)), g=(0, 0, .01 * b), tache=22 * tw + 3 * b)
    return flick(hold(m.plant(p, LEGS)), t)
m.clip('idle', 2.8, idle)

STRIDE, DUTY, WT = .54, .56, .60
def walk(t):          # a heavy waddle: weight goes from foot to foot, tanks clank
    up = abs(sin(2 * pi * (t + .02))); s, c = wave(t, .02), wave(t, .27)
    p = pose((.05 * s, 0, -.065 + .065 * up), hips=(-6, 6 * s, 8 * c), chest=(-6, -4 * s, -8 * c), head=(9, -3 * s, 0), gun=(-4 + 5 * wave(t, .1, 2), 0, 4 * s), g=(0, 0, .02 * wave(t, .4, 2)), tanks=4 * wave(t, .1), tache=12 * wave(t, .45, 2))
    m.step(p, t, LEGS, STRIDE, .13, DUTY); return flick(hold(p), t)
m.clip('walk', WT, walk, speed=STRIDE / (DUTY * WT))

def burn(p, t, k, sway=0):
    j = .10 * wave(t, 0, 9); p['fire'] = size((.55 + .45 * k + j) * k, k * (1 + j), (.55 + .45 * k - j) * k) * rx(7 * wave(t, 0, 6)); p['fire2'] = size(k * (.9 - j), k * (.92 - 1.4 * j), k * (.9 + j)) * rx(-6 * wave(t, .2, 7)); return p
def attack(t):        # leans in, a short roaring cone from side to side
    w, k = bump(t, 0, .14, .26), ramp(t, .18, .32) * (1 - ramp(t, .70, .86)); sh = .012 * wave(t, 0, 11) * k; sw = track(t, (0, 0), (.2, 14), (.75, -14), (1, 0))
    p = pose((sh, .05 * w - .08 * k, -.03 * w - .07 * k), hips=(3 * w - 9 * k, 0, sw * .3), chest=(8 * w - 9 * k, 0, sw * .5), head=(-3 * w + 15 * k, 0, 0), gun=(9 * w - 2 * k, 0, sw), g=(sh, .07 * w - .10 * k + .03 * k * wave(t, 0, 8), .04 * w), tanks=3 * k * wave(t, 0, 7), tache=26 * k + 8 * k * wave(t, 0, 9))
    hold(m.plant(p, LEGS)); return flick(burn(p, t, k) if k > .01 else p, t, 1 + k)
m.clip('attack_a', .9, attack)
m.attack('attack_a', 'Torch', 'cone', [.30, .45, .60], 2.0, '#ff8a2a', damage='fire', radius=1.0, effect='burn', bone='pilot', at=tuple(N))

def special(t):       # mends: goes down on one knee, torch to the work, sparks
    d = ramp(t, 0, .18) * (1 - ramp(t, .84, 1)); k = ramp(t, .18, .26) * (1 - ramp(t, .76, .84)); j = wave(t, 0, 3)
    p = pose((0, -.02 * d, -.20 * d), hips=(-10 * d, 0, 0), chest=(-14 * d, 0, 0), head=(-2 * d + 3 * j * k, 0, 10 * d), gun=(-14 * d + 4 * j * k, 0, -10 * d + 9 * k * wave(t, 0, 2)), g=(.05 * d, -.02 * d, -.04 * d), tache=10 * j * k, tanks=2 * j * k, mask=track(t, (0, 0), (.06, 34), (.14, 34), (.20, -5), (.24, 0), (.80, 0), (.87, 40), (.95, 40), (1, 0)))
    m.plant(p, LEGS); hold(p); r = clamp(t * 9 % 1); p['spark'] = size(k * (.7 + .8 * r) + .001) * ry(140 * (int(t * 9) % 5)); p['spark'].loc = Vector((0, 0, 0))
    return flick(p, t, 1 + 2 * k)
m.clip('special', 2.0, special)
m.attack('special', 'Mend', 'self', .5, 1.6, '#9fe0ff', effect='heal', bone='pilot', at=tuple(N), about='Welds a machine or a building.')

def death(t):         # a tank bursts a valve and spins him, he sits down and falls on his face
    s, f = ramp(t, 0, .42), ramp(t, .40, .66); b = bump(t, .66, .74, .86)
    p = pose(); e = hold(m.plant(pose(), LEGS)); wob = sin(pi * s)
    p['root'] = rz(200 * smooth(clamp(t / .5)))
    p['hips'] = move(0, -.10 * f, -.05 * wob - .19 * f + .05 * b) * rx(12 * wob - 88 * f + 3 * b); p['chest'] = rx(-6 * f) * rz(-14 * (1 - f)); p['head'] = rx(-10 * wob + 40 * f) * rz(14 * (1 - f) + 30 * f)
    p['gun'] = move(-.30 * f, -.05 * f, .10 * wob - .64 * f) * rz(50 * f); p['pilot'] = size(1 - ramp(t, .5, .7))
    p['tank_l'] = rx(5 * wob) * ry(24 * f); p['tank_r'] = ry(-15 * f); p['tache_l'] = ry(-50 * wob + 20 * f); p['tache_r'] = ry(50 * wob - 20 * f); p['mask'] = rx(70 * wob + 50 * f)
    c = ramp(t, .02, .2)
    q = {'arm_l': ry(-60 * wob) * rx(125 * f + 20 * wob), 'fore_l': ry(-30), 'arm_r': ry(70 * wob) * rx(120 * f + 20 * wob), 'fore_r': ry(30), 'thigh_l': rx(-4 * f + 16 * wob) * ry(-12 * f), 'shank_l': rx(-22 * wob), 'foot_l': rx(-78 * f), 'thigh_r': rx(-4 * f - 14 * wob) * ry(12 * f), 'shank_r': rx(-30 * wob - 40 * b), 'foot_r': rx(-78 * f)}
    for n in q: p[n] = blend({n: e[n]}, {n: q[n]}, c)[n]
    return p
m.clip('death', 1.5, death)

def spawn(t):         # stomps down, claps his mask shut, lights the torch
    a = clamp(t / .36); z = .7 * (1 - a * a); sq = bump(t, .32, .44, .66)
    p = pose((0, 0, -.15 * sq), hips=(-9 * sq, 0, 0), chest=(-8 * sq, 0, 0), head=(-10 * sq + 8 * bump(t, .62, .74, .9), 0, 0), gun=(14 * (1 - a) - 14 * sq + 16 * bump(t, .62, .8, 1), 0, 0), g=(0, 0, -.05 * sq), tanks=8 * sq, tache=40 * (1 - a) - 26 * sq, mask=track(t, (0, 75), (.5, 80), (.64, -6), (.72, 0), (1, 0)))
    p['root'] = move(0, .2 * (1 - a), 0) * size(.4 + .6 * ramp(t, 0, .2)); hold(m.plant(p, LEGS)); p['root'].loc.z = z
    p['pilot'] = size(ramp(t, .70, .76)) * size(1 + 1.6 * bump(t, .7, .78, .95)); return p
m.clip('spawn', 1.0, spawn)
m.done()
