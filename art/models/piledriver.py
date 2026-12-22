"""Piledriver: a siege truck like a narwhal, with one giant iron nail as its horn. It squats down on four grasshopper legs, raises the driving
tower, and a hammer as big as a wardrobe knocks the nail across the map. The gunner in ear muffs has seen it before and still ducks."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

ORANGE, CREAM, DARK, STEEL, BRASS, YEL, BLACK, LAMP = '#f07a2a', '#f3e3c0', '#3f4756', '#9aa7b5', '#d9a441', '#ffc42e', '#262a33', '#ffd27a'
RUBBER, SMOKE, SOOT, RUST = '#2f3440', '#d8d4cc', '#5b5860', '#b9541f'

class Lean(Model):       # thrifty shapes: flat ends without a middle point, plain boxes, and profiles pulled along X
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
    def spike(self, bone, base, tip, r, color, seg=5, **kw):
        a, b = Vector(base), Vector(tip); d = (b - a).normalized(); s = Vector((1, 0, 0)) if abs(d.x) < .9 else Vector((0, 1, 0)); s = (s - d * s.dot(d)).normalized(); u = d.cross(s); n = seg
        self.raw([a + s * r * cos(2 * pi * i / n) + u * r * sin(2 * pi * i / n) for i in range(n)] + [b], [[i, (i + 1) % n, n] for i in range(n)] + [list(range(n))[::-1]], bone, color, **kw)
    def box(self, bone, at, size3, color, rot=None, taper=1.0, **kw):
        q = rot.q if rot else Quaternion(); x, y, z = (s / 2 for s in size3); k = taper
        self.raw([Vector(at) + q @ Vector(p) for p in ((-x, -y, -z), (x, -y, -z), (x, y, -z), (-x, y, -z), (-x * k, -y * k, z), (x * k, -y * k, z), (x * k, y * k, z), (-x * k, y * k, z))],
                 [[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], bone, color, **kw)
    def prism(self, bone, outline, x0, x1, color, **kw):
        """Side view (y, z[, inset]) pulled from x0 to x1; inset draws that point in from both sides."""
        o = [(*p, 0)[:3] for p in outline]; n = len(o)
        if sum(o[i][0] * o[(i + 1) % n][1] - o[(i + 1) % n][0] * o[i][1] for i in range(n)) < 0: o.reverse()
        v = [(x0 + i, y, z) for y, z, i in o] + [(x1 - i, y, z) for y, z, i in o]
        self.raw(v, [list(range(n))[::-1], list(range(n, 2 * n))] + [[i, (i + 1) % n, n + (i + 1) % n, n + i] for i in range(n)], bone, color, **kw)
    def wheel(self, bone, x, y, z, r, w, hub=CREAM, seg=10):
        self.lathe(bone, (x, y, z), [(r * .86, -w / 2), (r, -w * .28), (r, w * .28), (r * .86, w / 2)], RUBBER, seg=seg, rot=ry(90), mirror=True, shade=0)
        self.lathe(bone, (x + w / 2, y, z), [(r * .56, -.02), (r * .46, .05)], hub, seg=6, rot=ry(90), mirror=True, shade=0)
        self.box(bone, (x + w / 2 + .06, y, z), (.05, r * .22, r * .9), DARK, mirror=True, shade=0)
    def puffs(self, parent, spots, r, color):
        for i, p in enumerate(spots):
            self.bone(f'puff{i}', p, (p[0], p[1], p[2] + .1), parent, hidden=True); self.ball(f'puff{i}', p, r, color, seg=6, rings=4, shade=.25)

m = Lean('piledriver', 'Piledriver', height=3.0, side='rig', about='Siege truck. On its four legs it raises the tower and drives iron piles very far.')
AX = (-1.30, .38, 1.22); R = .47; PIV = Vector((0, .72, 1.45)); ZR = 1.78        # axles, tower hinge, height of the rail
FEET = {'fl': (1, -.46), 'fr': (-1, -.46), 'bl': (1, 1.98), 'br': (-1, 1.98)}
IRON = '#b4c0cd'

m.bone('root', (0, 0, 0), (0, 0, .3))
m.bone('hull', (0, .2, .55), (0, .2, 1.0), 'root')
m.bone('cab', (0, -.9, .8), (0, -.9, 1.3), 'hull')
m.bone('lids', (0, -1.78, 1.16), (0, -2.0, 1.16), 'cab')
for i, y in enumerate(AX): m.bone(f'ax{i}', (0, y, R), (0, y, R + .2), 'hull')
m.bone('turret', (0, .72, 1.0), (0, .72, 1.4), 'hull')
m.bone('tower', PIV, PIV + Vector((0, -1, 0)), 'turret')
m.bone('ram', (0, 1.55, ZR), (0, 1.0, ZR), 'tower')
m.bone('pile', (0, .95, ZR), (0, -2.9, ZR), 'tower')
P0, P1 = Vector((0, .02, 1.12)), Vector((0, -.42, 1.60))
PL = (P1 - P0).length; m.bone('piston', P0, P0 + Vector((0, 0, PL)), 'turret')       # drawn upright, every pose turns it to the tower
m.bone('flash', (0, -1.75, ZR), (0, -2, ZR), 'tower', hidden=True)
m.bone('gunner', (.74, 1.12, 1.12), (.74, 1.12, 1.5), 'turret')
m.bone('ghead', (.74, 1.10, 1.62), (.74, 1.10, 1.9), 'gunner')
m.bone('garm_l', (.94, 1.10, 1.54), (1.0, .95, 1.3), 'gunner')
m.bone('garm_r', (.54, 1.10, 1.54), (.48, .95, 1.3), 'gunner')
LEGS = []
for n, (k, y) in FEET.items():
    h, kn, f = (.86 * k, y, 1.0), (1.02 * k, y, 2.02), (1.30 * k, y, .98)
    m.bone('u_' + n, h, kn, 'hull'); m.bone('l_' + n, kn, f, 'u_' + n); m.bone('f_' + n, f, (f[0], y, .8), 'l_' + n)
m.bone('dust', (0, .7, 0), (0, .7, .2), 'root', hidden=True)
m.puffs('hull', [(-.70, 1.6, 1.3), (-.70, 1.62, 1.3), (-.70, 1.58, 1.3)], .2, SMOKE)

# ---- truck
for i, y in enumerate(AX): m.wheel(f'ax{i}', .84, y, R, R, .40)
m.box('hull', (0, .35, .70), (1.30, 3.3, .32), DARK)
m.prism('hull', [(-.66, .82), (2.06, .82), (2.10, 1.04), (-.66, 1.04)], -.92, .92, ORANGE, shade=.2)
for i in range(5): m.box('hull', (-.74 + .37 * i, 2.11, .90), (.37, .06, .26), YEL if i % 2 == 0 else BLACK)
# ---- cab: a whale's head, cream chin, sleepy lamp eyes
m.prism('cab', [(-1.92, .44), (-.62, .44), (-.62, .84), (-2.10, .84)], -.88, .88, CREAM)
m.prism('cab', [(-2.10, .84), (-.62, .84), (-.62, 1.38, .10), (-1.30, 1.40, .10), (-1.95, 1.14, .06)], -.88, .88, ORANGE, shade=.18)
m.prism('cab', [(-1.36, 1.36), (-.60, 1.36), (-.62, 1.52, .12), (-1.26, 1.52, .12)], -.84, .84, TEAM)
m.box('cab', (0, -1.61, 1.29), (1.1, .50, .05), BLACK, rot=rx(-22))
m.box('cab', (.84, -1.02, 1.16), (.10, .46, .26), BLACK, mirror=True)
m.box('cab', (0, -2.05, .82), (1.50, .10, .07), BLACK, shade=0)                          # its mouth
for x in (.62,): m.lathe('cab', (x, -1.80, 1.06), [(.27, 0), (.27, .20), (.19, .29)], LAMP, seg=8, rot=rx(-74), glow=2.5, mirror=True)
m.prism('lids', [(-2.02, 1.34), (-1.94, 1.46), (-1.74, 1.44), (-1.66, 1.20), (-1.84, 1.24)], .32, .92, RUST, mirror=True, shade=.2)
# ---- turning cradle
m.lathe('hull', (0, .72, 1.03), [(.60, 0), (.60, .08)], BRASS, seg=10)
m.prism('turret', [(.20, 1.08), (1.30, 1.08), (.92, 1.56), (.56, 1.56)], .38, .54, DARK, mirror=True)
m.box('turret', (0, .74, 1.13), (1.05, 1.1, .10), DARK)
m.tube([P0, P0 + Vector((0, 0, PL))], .10, STEEL, 'piston', seg=6)
# ---- tower: two rails with hoops
for i in range(5): m.box('tower', (.36, -1.35 + .78 * i, ZR), (.15, .78, .24), CREAM if i % 2 else ORANGE, mirror=True, shade=.15)
for y in (-1.66, -.75): m.box('tower', (0, y, ZR - .20), (.94, .24, .20), DARK, shade=.18)
for x in (.42,): m.box('tower', (x, -1.68, ZR + .02), (.16, .26, .56), DARK, mirror=True)
m.box('tower', (0, -1.68, ZR + .32), (1.0, .26, .13), DARK)
m.box('tower', (0, 2.12, ZR), (.98, .20, .58), YEL)
m.box('tower', (0, .72, 1.52), (.72, .34, .22), RUST)
# ---- the nail
m.tube([(0, .88, ZR + .04), (0, -2.02, ZR + .04), (0, -2.12, ZR + .04), (0, -2.95, ZR + .04)], [.20, .20, .27, .012], IRON, 'pile', seg=6, metal=True, shade=.2)
m.lathe('pile', (0, .90, ZR + .02), [(.36, -.09), (.36, .09)], '#dfe6ee', seg=8, rot=rx(90), metal=True)
# ---- the hammer
m.prism('ram', [(1.18, ZR - .38), (1.92, ZR - .38), (1.92, ZR + .48, .10), (1.18, ZR + .48, .10)], -.56, .56, TEAM, shade=.2)
m.box('ram', (0, 1.13, ZR), (.60, .16, .52), STEEL)
m.box('ram', (0, 1.55, ZR + .05), (1.16, .20, .90), CREAM)
# ---- gunner
m.tube([(.74, 1.12, 1.08), (.74, 1.12, 1.36), (.74, 1.11, 1.62)], [.19, .21, .13], '#4d6f8f' if 0 else BRASS, 'gunner', seg=6)
m.ball('ghead', (.74, 1.10, 1.78), (.21, .21, .22), '#c98a5a', seg=7, rings=5)
m.lathe('ghead', (.74, 1.11, 1.82), [(.27, 0), (.23, .14), (.09, .25)], CREAM, seg=7)
m.box('ghead', (.97, 1.10, 1.78), (.14, .24, .26), YEL); m.box('ghead', (.51, 1.10, 1.78), (.14, .24, .26), YEL)
m.tube([(.92, 1.10, 1.54), (1.02, 1.0, 1.36), (.96, .82, 1.32)], .065, BRASS, 'garm_l', seg=4); m.tube([(.56, 1.10, 1.54), (.46, 1.0, 1.36), (.52, .82, 1.32)], .065, BRASS, 'garm_r', seg=4)
# ---- legs
for n, (k, y) in FEET.items():
    u, l, f = (m.bones[a + n][0] for a in ('u_', 'l_', 'f_'))
    m.box('hull', (.86 * k, y, 1.0), (.26, .40, .34), DARK)
    m.tube([u, l], [.15, .13], ORANGE, 'u_' + n, seg=4, up=(0, 1, 1))
    m.tube([l, f], [.13, .10], CREAM, 'l_' + n, seg=4, up=(0, 1, 1))
    m.box('u_' + n, l, (.30, .32, .30), RUST)
    m.lathe('f_' + n, (f[0], y, f[2] - .10), [(.36, -.06), (.34, .04), (.14, .12)], YEL, seg=8)
# ---- effects
for a in range(4): m.spike('flash', (0, -1.75, ZR), (.75 * cos(a * pi / 2 + .4), -2.2, ZR + .75 * sin(a * pi / 2 + .4)), .16, '#ffe9a0', seg=3, glow=4)
m.spike('flash', (0, -1.75, ZR), (0, -2.9, ZR), .22, '#ffe9a0', seg=4, glow=4)
for k, y in FEET.values(): m.ball('dust', (k * 1.5, .7 + (y - .7) * 1.0, .12), (.34, .34, .2), '#cbb79a', seg=6, rings=4)

# ---- clips
def above(p, *bones):
    """Lifts parts that would dip into the ground."""
    for b in bones:
        vs = [v for v, w in zip(m.v, m.w) if b in w]; par = m.bones[b][2]; D = m.deltas(p, b)[b]; lo = min((D @ v).z for v in vs)
        if lo < 0: u = m.deltas(p, par)[par].to_3x3().inverted() @ Vector((0, 0, -lo)); p[b] = p.get(b, Pose()) * move(*u)
    return p
def leg(p, n, at, up=1.0):
    k, y = FEET[n]; m.reach(p, 'u_' + n, 'l_' + n, at, bend=(.55 * k, 0, up), last='f_' + n); return p
def stance(p, k):
    """Legs from folded (0) over reaching out (.5) to standing on the ground (1); the feet stay put when the body moves."""
    if k <= 0: return p
    for n, (s, y) in FEET.items():
        home = m.point(p, 'hull', m.bones['f_' + n][0]); out = Vector((2.10 * s, .70 + (y - .70) * 1.22, .16))
        a, z = smooth(k / .55), smooth((k - .30) / .70)
        leg(p, n, (lerp(home.x, out.x, a), lerp(home.y, out.y, a), lerp(home.z + .35 * a, out.z, z)))
    return p
def raised(a, slide=0.0):
    """The tower at a degrees, pushed out along its own rail."""
    r = math.radians(a); return rx(a) * move(0, -cos(r) * slide, sin(r) * slide)
def finish(p):     # the piston follows the tower
    q = p.get('tower', Pose()); v = Matrix.Translation(PIV + q.loc) @ q.q.to_matrix().to_4x4() @ (P1 - PIV) - P0
    p['piston'] = Pose(Vector((0, 0, 1)).rotation_difference(v), s=(1, 1, v.length / PL)); return p
def smoke(t, n=1, big=1.0):
    p = {}
    for i in range(3):
        k = (t * n + i / 3) % 1; p[f'puff{i}'] = move(-.2 * k, .4 * k, .9 * k) * size(max(.001, big * 1.3 * sin(pi * k ** .7)))
    return p
def ears(k): return {'garm_l': rx(118 * k) * ry(-26 * k), 'garm_r': rx(118 * k) * ry(26 * k), 'gunner': rx(-16 * k) * move(0, 0, -.12 * k), 'ghead': rx(-14 * k)}
def roll(d): return {f'ax{i}': rx(-math.degrees(d / R)) for i in range(3)}
TILT = 15

def idle(t):
    look = 34 * (bump(t, .12, .24, .42) - bump(t, .50, .64, .82)); blink = bump(t, .44, .48, .52)
    return finish(merge(smoke(t, 2, .5), {'hull': move(0, 0, .010 * wave(t, 0, 8)), 'tower': raised(TILT + 1.2 * wave(t)), 'lids': rx(-18 * blink), 'ghead': rz(look), 'gunner': rz(look * .3), 'cab': rx(.8 * wave(t, .2))}))
m.clip('idle', 2.8, idle)
I0 = idle(0)

def walk(t):
    return finish(merge(roll(pi * R * t), smoke(t, 2), {'hull': rx(1.6 * wave(t)) * ry(1.6 * wave(t, .3)) * move(0, 0, .02 + .02 * wave(t, .1, 2)), 'cab': rx(1.6 * wave(t, .3)), 'tower': raised(TILT - 2 + 2.6 * wave(t, .2)),
                 'gunner': rx(5 * wave(t, .3)) * move(0, 0, .03 + .03 * wave(t, .4, 2)), 'ghead': rx(6 * wave(t, .5)), 'ram': move(0, .03 * wave(t, .3, 2), 0)}))
m.clip('walk', .9, walk, speed=pi * R / .9)

def jab(t):        # too close for the tower: pokes with its horn
    go = track(t, (0, 0), (.32, .34), (.50, -.55), (.66, -.45), (1, 0)); out = track(t, (0, 0), (.40, .10), (.50, -1.15), (.62, -1.0), (.9, 0), (1, 0))
    return finish(merge(blend(I0, {}, bump(t, 0, .15, 1)), roll(-go), ears(.6 * bump(t, .1, .4, .8)), {'root': move(0, go, 0), 'hull': rx(track(t, (0, 0), (.32, 4), (.52, -5), (.7, 2), (1, 0))),
                 'tower': rx(-track(t, (0, 0), (.32, 4), (.48, 14), (.66, 12), (1, 0))) * move(0, 0, 0), 'ram': move(0, track(t, (0, 0), (.36, .24), (.46, -.12), (.7, -.05), (1, 0)), 0),
                 'pile': move(0, out, 0), 'lids': rx(-16 * bump(t, .1, .4, .9))}))
m.clip('attack_a', 1.0, lambda t: I0 if t <= 0 or t >= 1 else jab(t))
m.attack('attack_a', 'Horn jab', 'melee', .50, 3.6, '#9aa7b5', effect='push', radius=.8, bone='pile', at=(0, -3.0, ZR), about='When somebody comes too close for the tower.')

UP, SLIDE, LIFT, GAP = 60, .92, .36, .62
def sett(t):       # calm on four legs, the gunner scans the horizon
    p = {'hull': move(0, 0, LIFT + .02 * wave(t)), 'tower': raised(UP + .8 * wave(t, .2), SLIDE), 'lids': rx(-9 - 14 * bump(t, .6, .66, .72)), 'ghead': rz(28 * wave(t)) * rx(6), 'cab': rx(-2), 'ram': move(0, .05 + .05 * wave(t, .1), 0), 'pile': move(0, -GAP, 0)}
    return finish(stance(merge(p, smoke(t, 2, .8), {f'ax{i}': move(0, 0, -.10) for i in range(3)}), 1))
m.clip('set_idle', 2.6, sett)
S0 = sett(0)

def deploy(t):     # legs swing out, stamp, heave the truck up; then the tower rises and clanks home
    k = ramp(t, .0, .42); h = track(t, (0, 0), (.36, -.05), (.60, LIFT + .07), (.68, LIFT - .02), (.76, LIFT), (1, LIFT)); u = track(t, (0, TILT), (.42, TILT - 3), (.84, UP + 5), (.92, UP - 2), (1, UP)); s = SLIDE * ramp(t, .5, .86)
    w = ramp(t, .4, .6)
    p = merge({'hull': move(0, 0, h) * rx(3 * bump(t, .36, .48, .62)), 'tower': raised(u, s), 'lids': rx(track(t, (0, 0), (.3, 12), (.7, 6), (1, -9))), 'ghead': rx(26 * bump(t, .5, .75, .95)), 'ram': move(0, .05 * w + .20 * bump(t, .80, .86, .95), 0), 'pile': move(0, -GAP * ramp(t, .78, .88), 0)},
              smoke(t, 3, 1.4 * bump(t, .3, .6, 1)), {f'ax{i}': move(0, 0, -.10 * w) for i in range(3)})
    d = clamp((t - .36) / .3); p['dust'] = size(.8 + .5 * d, .8 + .5 * d, max(.001, 1.6 * sin(pi * d))) if 0 < d < 1 else size(.001)
    return finish(stance(blend(p, S0, ramp(t, .93, 1)), k))
m.clip('special', 1.8, lambda t: I0 if t <= 0 else S0 if t >= 1 else deploy(t))

def fire(t):
    shot = ramp(t, .37, .41); rec = track(t, (0, 0), (.38, 0), (.44, 1), (.58, .55), (.80, 0), (1, 0)); back = track(t, (0, 0), (.30, 1), (.35, 1), (.385, -.55), (.5, -.35), (.78, 0), (1, 0))
    p = {'hull': move(0, 0, LIFT - .05 * ramp(t, .1, .3) * (1 - shot) - .24 * rec) * rx(6 * rec), 'tower': raised(UP + 4 * rec - 2 * bump(t, .1, .3, .38), SLIDE - .30 * rec), 'ram': move(0, .05 + .34 * back if back > 0 else .05 + 1.45 * back, 0),
         'lids': rx(-9 - 26 * bump(t, .2, .38, .7)), 'cab': rx(-2 - 5 * rec)}
    if t < .415: p['pile'] = move(0, -GAP - 3.4 * shot, 0)
    elif t < .56: p['pile'] = size(.001)
    else:
        k = ramp(t, .56, .86); p['pile'] = move(0, -GAP, 0) * size(1, lerp(.12, 1, k), 1)
    f = bump(t, .36, .41, .52); p['flash'] = size(max(.001, 1.5 * f)) * ry(120 * t)
    d = clamp((t - .39) / .36); p['dust'] = size(.8 + .6 * d, .8 + .6 * d, max(.001, 2.2 * sin(pi * d ** .7))) if 0 < d < 1 else size(.001)
    p = merge(p, ears(track(t, (0, 0), (.22, 1), (.52, 1), (.72, 0), (1, 0))), {f'ax{i}': move(0, 0, -.10 + .10 * rec) for i in range(3)})
    for i in range(3):
        k = clamp((t - .38 - .05 * i) / .45); p[f'puff{i}'] = move(-.5 * k, .5 * k, .8 * k) * size(max(.001, 2.4 * sin(pi * k ** .7)))
    return finish(stance(blend(S0, p, min(1, 12 * t, 12 * (1 - t))), 1))
m.clip('set_attack', 1.6, lambda t: S0 if t <= 0 or t >= 1 else fire(t))
m.attack('set_attack', 'Iron pile', 'projectile', .64, 14.0, '#ffd27a', damage='siege', radius=1.4, bone='flash', at=(0, -1.9, ZR), about='Drives an iron pile very far; only while standing on its legs.')

def death(t):      # wheels splay, the nail slides out and rings on the ground, the gunner sits down
    k = ramp(t, .18, .55); f = track(t, (0, 0), (.15, .2), (.5, 1), (.58, .86), (.68, 1), (1, 1))
    p = {'root': rx(track(t, (0, 0), (.13, 5), (.4, 0), (1, 0))), 'hull': move(0, 0, track(t, (0, 0), (.13, .14), (.48, -.26), (.56, -.19), (.64, -.26), (1, -.26))) * ry(9 * f) * rx(-3 * f), 'cab': move(-.10 * k, -.38 * k, .02 * k) * rz(-14 * k) * rx(-20 * f), 'lids': rx(-30 * ramp(t, .4, .75)),
         'tower': rz(74 * k) * rx(TILT - 34 * f), 'pile': move(0, -.95 * ramp(t, .35, .72), 0) * rx(-5 * f), 'ram': move(0, 1.0 * k, .10 * k) * rz(24 * k),
         'gunner': move(0, .5 * k, .9 * bump(t, .08, .24, .46)) * size(1 - ramp(t, .30, .42)), 'ghead': rx(track(t, (0, 0), (.5, 30), (.8, -20), (1, -24))), 'garm_l': rx(track(t, (0, 0), (.3, 150), (.7, 0), (1, -10))), 'garm_r': rx(track(t, (0, 0), (.3, 150), (.7, 0), (1, -10)))}
    for i, a in enumerate((11, -8, 10)): p[f'ax{i}'] = move((-.2, 0, .15)[i] * f, (-.15, 0, .25)[i] * f, .24 * f) * rz((-30, 5, 26)[i] * f) * ry(a * f)
    p = finish(p)
    for i, (n, (s, y)) in enumerate(FEET.items()):       # legs flop outwards
        h = m.point(p, 'hull', m.bones['f_' + n][0]); a = ramp(t, .2 + .05 * i, .62 + .04 * i); leg(p, n, (lerp(h.x, 1.92 * s, a), h.y + .15 * a * (1 if i > 1 else -1), lerp(h.z, .14, a * a)))
    return above(merge(p, smoke(t, 2, 2.0 * bump(t, .03, .4, .98))), 'ax0', 'ax1', 'ax2', 'pile')
m.clip('death', 1.6, lambda t: I0 if t <= 0 else death(t))

def spawn(t):
    s = track(t, (0, .25), (.35, 1), (1, 1)); q = bump(t, .32, .39, .55)
    p = {'root': size(s) * move(0, 0, track(t, (0, 1.2), (.34, 0), (.46, .12), (.56, 0), (1, 0))), 'hull': move(0, 0, -.10 * q) * rx(track(t, (0, 8), (.36, -5), (.55, 3), (.8, 0), (1, 0))),
         'tower': raised(track(t, (0, 0), (.40, -3), (.66, 24), (.82, 12), (1, TILT))), 'lids': rx(-26 * (1 - ramp(t, .5, .7))), 'gunner': move(0, 0, .30 * bump(t, .36, .48, .62)), 'ghead': rx(-20 * q)}
    return finish(blend(p, I0, ramp(t, .85, 1)))
m.clip('spawn', 1.2, lambda t: I0 if t >= 1 else spawn(t))
m.done()
