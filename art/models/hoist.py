"""Hoist: a crane truck that thinks it is a heron. A long boom with a lamp-eyed pulley head stares down at an enormous hook that dangles before
the cab; behind, a cartoon shop weight with a ring keeps it from falling on its nose."""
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

m = Lean('hoist', 'Hoist', height=3.2, side='rig', about='Crane truck. Throws its hook and drags one enemy near; tows wrecks home and mends.')
AX = (-1.25, .62, 1.42); R = .43
PIV = Vector((0, .62, 1.42)); TIP = Vector((0, -2.22, 2.92)); HK = Vector((0, -2.34, 1.96))     # boom foot, cable's upper end, hook's eye

m.bone('root', (0, 0, 0), (0, 0, .3))
m.bone('hull', (0, .2, .55), (0, .2, 1.0), 'root')
m.bone('cab', (0, -1.0, .75), (0, -1.0, 1.4), 'hull')
for i, y in enumerate(AX): m.bone(f'ax{i}', (0, y, R), (0, y, R + .2), 'root')
m.bone('turret', (0, .62, 1.0), (0, .62, 1.4), 'hull')
m.bone('weight', (0, 1.30, 1.62), (0, 1.8, 1.62), 'turret')
m.bone('drum', (0, .98, 1.78), (.2, .98, 1.78), 'turret')
m.bone('boom', PIV, TIP, 'turret')
m.bone('head', (0, -2.07, 2.86), (0, -2.5, 2.9), 'boom')
m.bone('lids', (0, -2.04, 3.06), (0, -2.4, 3.0), 'head')
m.bone('cable', TIP, HK, 'boom')
m.bone('hook', HK, HK - Vector((0, 0, .8)), 'boom')
m.bone('spark', (0, -2.35, .66), (0, -2.35, .9), 'hook', hidden=True)
m.puffs('hull', [(-.62, -.62, 1.98), (-.62, -.60, 1.98), (-.62, -.64, 1.98)], .17, SMOKE)

# ---- truck
for i, y in enumerate(AX): m.wheel(f'ax{i}', .82, y, R, R, .40)
m.box('hull', (0, .30, .66), (1.30, 3.1, .34), DARK)
m.prism('hull', [(-.62, .74), (1.92, .74), (1.98, .98), (-.62, .98)], -1.02, 1.02, ORANGE, shade=.2)
for y in (.62, 1.42): m.prism('hull', [(y - .50, .78), (y + .50, .78), (y + .34, 1.06), (y - .34, 1.06)], .62, 1.08, RUST, mirror=True)      # mudguards
for i in range(5): m.box('hull', (-.8 + .4 * i, 1.99, .84), (.4, .06, .24), YEL if i % 2 == 0 else BLACK)
# ---- cab: broad snout, cream face, bumper grin
m.prism('cab', [(-1.86, .52), (-.66, .52), (-.66, 1.78, .10), (-1.42, 1.78, .10), (-1.66, 1.18), (-1.90, 1.08)], -.86, .86, CREAM, shade=.14)
m.prism('cab', [(-1.44, 1.76), (-.60, 1.76), (-.62, 1.92, .10), (-1.36, 1.92, .10)], -.82, .82, TEAM)
m.box('cab', (0, -1.55, 1.48), (1.26, .06, .40), BLACK, rot=rx(-23) * rz(0))
m.box('cab', (.82, -1.06, 1.44), (.09, .50, .36), BLACK, rot=ry(-5), mirror=True)
m.box('cab', (.86, -1.02, .98), (.06, .44, .34), ORANGE, rot=rx(8), mirror=True)       # patched door
m.box('cab', (0, -1.96, .52), (1.90, .22, .26), DARK)
for x in (.15, .45): m.box('cab', (x, -2.06, .53), (.20, .08, .15), CREAM, mirror=True, shade=0)          # teeth
m.lathe('cab', (.60, -1.88, .88), [(.18, 0), (.13, .06)], LAMP, seg=6, rot=rx(-90) * rz(0), glow=2.5, mirror=True)
m.tube([(-.62, -.62, 1.0), (-.62, -.62, 1.98)], [.09, .11], DARK, 'hull', seg=6)
# ---- turning house and shop weight
m.lathe('hull', (0, .62, .98), [(.62, 0), (.62, .10)], BRASS, seg=10)
m.prism('turret', [(.12, 1.06), (1.36, 1.06), (1.36, 1.72, .06), (.94, 1.86, .10), (.40, 1.50, .06)], -.56, .56, ORANGE, shade=.2)
m.box('turret', (.40, .50, 1.62), (.16, .50, .50), DARK, mirror=True)
m.lathe('drum', (0, .98, 1.92), [(.24, -.30), (.24, .30)], STEEL, seg=8, rot=ry(90))
m.box('drum', (0, .98, 1.92), (.40, .10, .56), BRASS)
m.raw([Vector((x * a, 1.44 + (y + 1) * b / 2 + (.34 - b / 2), z)) for z, a, b in ((1.12, .72, .68), (1.36, .74, .72), (1.98, .44, .44)) for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))],
      [[3, 2, 1, 0], [8, 9, 10, 11]] + [[r * 4 + i, r * 4 + (i + 1) % 4, r * 4 + 4 + (i + 1) % 4, r * 4 + 4 + i] for r in (0, 1) for i in range(4)], 'weight', TEAM, shade=.2)
m.tube([(-.20, 1.78, 1.96), (-.24, 1.78, 2.20), (0, 1.78, 2.38), (.24, 1.78, 2.20), (.20, 1.78, 1.96)], .075, STEEL, 'weight', seg=5)
# ---- boom: a neck of coloured rings
d = TIP - PIV
def along(k, off=0): return PIV + d * k + Vector((0, d.z, -d.y)).normalized() * off
for a, b, r0, r1, c in ((-.03, .20, .31, .29, YEL), (.20, .34, .29, .28, BLACK), (.34, .52, .28, .26, YEL), (.52, .66, .26, .25, BLACK), (.66, .84, .25, .23, YEL), (.84, .98, .23, .21, BLACK)):
    m.tube([along(a), along(b)], [r0 * 1.2, r1 * 1.2], c, 'boom', seg=4, up=(1, 0, 1), shade=.16)
m.tube([along(.02, .30), along(.5, .36), along(.95, .26)], .035, DARK, 'boom', seg=3)
m.tube([(0, -.02, 1.30), along(.36, -.16)], [.12, .09], STEEL, 'boom', seg=5)
# ---- the heron's head
m.lathe('head', (0, -2.19, 2.92), [(.30, -.14), (.30, .14)], BRASS, seg=8, rot=ry(90))
m.prism('head', [(-1.86, 2.74), (-1.86, 3.08), (-2.10, 3.22), (-2.42, 3.10), (-2.38, 2.90), (-2.17, 2.82)], .15, .29, DARK, mirror=True)
m.lathe('head', (.32, -2.24, 3.12), [(.25, 0), (.17, .09)], LAMP, seg=8, rot=rx(-68), glow=2.5, mirror=True)
m.lathe('head', (.32, -2.00, 3.02), [(.20, 0), (.29, .26)], DARK, seg=8, rot=rx(-68), mirror=True)
m.spike('head', (0, -2.36, 2.98), (0, -3.10, 2.80), .20, YEL, seg=4)                   # beak
m.prism('lids', [(-2.36, 3.32), (-2.16, 3.44), (-1.92, 3.34), (-1.92, 3.10), (-2.2, 3.22)], .05, .62, YEL, mirror=True, shade=.2)
for y, z in ((-1.62, 3.66), (-1.34, 3.36)): m.spike('head', (0, -1.98, 3.06), (0, y, z), .15, TEAM, seg=4)                       # crest
# ---- cable and hook
m.tube([TIP, HK], .05, DARK, 'cable', seg=4)
m.box('hook', HK - Vector((0, 0, .06)), (.44, .46, .40), YEL)
m.box('hook', HK - Vector((0, 0, .06)), (.46, .48, .12), BLACK, shade=0)
hx = [(.02, -.16), (.02, -.36), (.20, -.52), (.24, -.76), (.08, -.96), (-.16, -.98), (-.34, -.82), (-.36, -.60)]
m.tube([HK + Vector((0, y * 1.35, z * 1.3)) for y, z in hx], [.13, .15, .17, .19, .19, .17, .13, .02], '#b4c0cd', 'hook', seg=6, metal=True)
m.spike('hook', HK + Vector((0, -.38, -1.02)), HK + Vector((0, -.12, -.78)), .10, STEEL, seg=4)
for a in range(4): m.spike('spark', (0, -2.35, .66), (.55 * cos(a * pi / 2 + .4), -2.45, .66 + .55 * sin(a * pi / 2 + .4)), .12, '#ffe9a0', seg=3, glow=4)

# ---- clips
HOOK = [v - HK for v, w in zip(m.v, m.w) if 'hook' in w]
def hang(p, at, tilt=None):
    """Puts the hook's eye at `at` (model space, before the turret turns) and stretches the cable to it. tilt: a Pose for the hook."""
    at = Vector(at); q = tilt.q if tilt else Quaternion(); at.z = max(at.z, -min((q @ v).z for v in HOOK))        # it lies on the ground, not in it
    D = m.deltas(p, 'boom')['boom']; I = D.inverted(); loc = I @ at; v = loc - TIP; r0 = HK - TIP
    p['cable'] = Pose(r0.rotation_difference(v), s=(1, 1, max(v.length / r0.length, .05)))
    p['hook'] = Pose(I.to_quaternion() @ (tilt.q if tilt else Quaternion()), loc - HK)
    return p
def tipof(p): return m.point(p, 'boom', TIP)
def swing(p, length, side=0, front=0, tilt=1.0):
    """Hook on a cable of this length, swung out by degrees to the left side and to the front."""
    a, b = math.radians(side), math.radians(front); v = Vector((sin(a) * cos(b), -sin(b), -cos(a) * cos(b)))
    return hang(p, tipof(p) + v * length, ry(-side * tilt) * rx(front * tilt))
L0 = (HK - TIP).length
def roll(d): return {f'ax{i}': rx(-math.degrees(d / R)) for i in range(3)}
def smoke(t, n=1, big=1.0):
    p = {}
    for i in range(3):
        k = (t * n + i / 3) % 1; p[f'puff{i}'] = move(0, .45 * k, .8 * k) * size(max(.001, big * 1.3 * sin(pi * k ** .7)))
    return p

def idle(t):       # the heron tilts its head and peers at the hook
    look = bump(t, .30, .42, .62); blink = bump(t, .74, .77, .80)
    p = merge(smoke(t, 2, .6), {'hull': move(0, 0, .010 * wave(t, 0, 8)), 'boom': rx(1.5 * wave(t)), 'head': rx(-20 * look) * ry(16 * look) * rx(3 * wave(t)), 'lids': rx(-34 * blink - 6 * look), 'weight': rx(1.5 * wave(t, .3))})
    return swing(p, L0 + .05 * wave(t, .2), 7 * wave(t), 4 * wave(t, .25))
m.clip('idle', 3.0, idle)
I0 = idle(0)
def fix(fn): return lambda t: I0 if t <= 0 or t >= 1 else fn(t)

TURN = 2 * pi * R
def walk(t):
    p = merge(roll(TURN * t), smoke(t, 2), {'hull': rx(1.4 * wave(t, 0, 2)) * ry(1.6 * wave(t)) * move(0, 0, .02 + .02 * wave(t, .1, 4)), 'cab': rx(1.5 * wave(t, .2, 2)), 'boom': rx(-7 + 2.5 * wave(t, .1, 2)),
                    'head': rx(6 + 5 * wave(t, .25, 2)), 'weight': rx(3 * wave(t, .3, 2))})
    return swing(p, L0 * .82, 10 * wave(t, .2), -4 + 9 * wave(t, .35, 2))
m.clip('walk', 1.0, walk, speed=TURN)

def smack(t):      # swings the hook round like a wrecking ball
    yaw = track(t, (0, 0), (.32, 42), (.56, -34), (.72, -40), (1, 0)); side = track(t, (0, 0), (.30, 30), (.44, 25), (.60, -66), (.75, -30), (.88, 12), (1, 0))
    p = merge(smoke(t, 1), {'hull': ry(track(t, (0, 0), (.3, 5), (.58, -7), (1, 0))), 'boom': rx(track(t, (0, 0), (.32, 6), (.50, -14), (1, 0))) * rz(yaw), 'head': rx(track(t, (0, 0), (.3, 14), (.5, -14), (1, 0))) * ry(-yaw * .3),
              'lids': rx(-24 * bump(t, .1, .4, .9)), 'weight': rz(track(t, (0, 0), (.32, 20), (.56, -16), (1, 0)))})
    return swing(p, L0 + .55 * bump(t, .25, .52, .95), side, 26 * bump(t, .30, .50, .72))
m.clip('attack_a', 1.1, fix(smack))
m.attack('attack_a', 'Hook swing', 'melee', .52, 3.4, '#9aa7b5', radius=1.2, bone='hook', at=HK - Vector((0, 0, .6)))

def throw(t):      # leans back, whips the hook out over the ground and reels it in with somebody on it
    p = merge(smoke(t, 2, 1.3), {'hull': rx(track(t, (0, 0), (.2, 2), (.36, -4), (.5, -2), (.62, -3.5), (1, 0))), 'boom': rx(track(t, (0, 0), (.22, 26), (.34, -20), (.46, -16), (.56, -23), (.8, -6), (1, 0))),
              'head': rx(track(t, (0, 0), (.22, 20), (.34, -20), (.5, 10), (.6, -16), (1, 0))), 'lids': rx(-26 * bump(t, .1, .3, .9)),
              'drum': rx(track(t, (0, 0), (.22, 0), (.36, -500), (.48, -500), (.92, 360), (1, 360))), 'weight': rx(track(t, (0, 0), (.22, -8), (.36, 14), (.55, 10), (1, 0)))})
    a = tipof(p); out = track(t, (0, 0), (.20, -.55), (.36, 3.0), (.46, 3.0), (.88, .25), (1, 0)); z = track(t, (0, HK.z), (.20, 2.5), (.29, 2.5), (.37, .95), (.46, .85), (.84, 1.15), (1, HK.z))
    w = 1 - ramp(t, .86, 1); y = lerp(a.y - (TIP.y - HK.y), HK.y, w) - out
    return hang(p, (0, y, z), rx(track(t, (0, 0), (.20, -50), (.34, 74), (.46, 40), (.6, 62), (.88, 16), (1, 0))))
m.clip('special', 1.7, fix(throw))
m.attack('special', 'Hook throw', 'projectile', .61, 8.0, '#9aa7b5', effect='pull', bone='hook', at=HK - Vector((0, 0, .6)), about='Throws the hook and drags one enemy to it.')

def work(t):       # mends: taps with the hook, sparks fly
    tap = max(0, wave(t, 0, 2)) ** 2; lo = .5 + .5 * wave(t, -.25, 2)
    p = merge(smoke(t, 1), {'boom': rx(-14 + 5 * wave(t, .25, 2)) * rz(9 * wave(t)), 'head': rx(-16 + 9 * wave(t, .2, 2)), 'lids': rx(-14), 'drum': rx(40 * wave(t, 0, 2)), 'weight': rx(3 * wave(t, 0, 2)), 'hull': rx(1.2 * wave(t, .3, 2))})
    p = swing(p, .78 + .30 * lo, 0, 8 * wave(t, 0, 2)); p['spark'] = size(max(.001, 1.5 * bump((2 * t) % 1, .40, .52, .75))) * ry(90 * t); return p
m.clip('work', 1.6, work)

def death(t):      # the neck gives way, the head falls on the cab's nose, the weight sits down
    f = track(t, (0, 0), (.16, 10), (.55, -33), (.62, -28), (.70, -32), (1, -32)); k = ramp(t, .2, .6)
    p = {'root': rx(track(t, (0, 0), (.15, 4), (.6, -3), (1, -2))), 'hull': move(0, 0, track(t, (0, 0), (.14, .14), (.5, -.20), (.58, -.14), (.66, -.20), (1, -.20))) * ry(track(t, (0, 0), (.15, -4), (.6, 13), (1, 12))),
         'boom': rz(58 * k) * rx(f), 'head': rx(track(t, (0, 0), (.2, 24), (.6, -20), (.7, 4), (1, -6))) * ry(30 * k), 'lids': rx(-46 * ramp(t, .5, .85)),
         'weight': move(-1.75 * k, .35 * k, -1.02 * ramp(t, .25, .58) + .5 * bump(t, .15, .32, .5)) * ry(-74 * k) * rz(-30 * k), 'cab': move(0, -.42 * k, -.10 * k) * rx(track(t, (0, 0), (.40, 0), (.58, -30), (.66, -24), (1, -26))) * ry(-9 * k),
         'ax0': move(-.25 * k, -.10 * k, 0) * rz(-32 * k) * ry(-9 * k), 'ax2': move(.12 * k, .30 * k, 0) * rz(24 * k) * ry(8 * k), 'ax1': ry(4 * k)}
    p = merge(p, smoke(clamp(t * 1.0), 2, 1.9 * bump(t, .05, .4, 1)))
    a = tipof(p); g = Vector((a.x + .5, a.y - .35, 0)); z = track(t, (0, HK.z), (.2, HK.z + .2), (.5, .22), (1, .22))
    at = Vector(HK).lerp(Vector((g.x, g.y, z)), k); at.z = z
    return hang(p, at, rx(-10 * k) * ry(84 * k))
m.clip('death', 1.5, death)

def spawn(t):      # unfolds its neck like a bird that wakes
    s = track(t, (0, .25), (.35, 1), (1, 1)); up = track(t, (0, -36), (.35, -36), (.68, 9), (.84, -3), (1, 0)); q = bump(t, .30, .38, .55)
    p = {'root': size(s) * move(0, 0, track(t, (0, .9), (.32, 0), (.42, .10), (.52, 0), (1, 0))), 'hull': move(0, 0, -.09 * q), 'boom': rx(up), 'head': rx(track(t, (0, -40), (.45, -40), (.75, 22), (1, 0))),
         'lids': rx(track(t, (0, -44), (.55, -44), (.75, 12), (1, 0))), 'weight': rx(8 * bump(t, .3, .45, .7))}
    return blend(swing(p, L0 * track(t, (0, .3), (.4, .3), (.8, 1.1), (1, 1)), 0, 24 * wave(t, 0, 2.5) * (1 - t)), I0, ramp(t, .85, 1))
m.clip('spawn', 1.2, lambda t: I0 if t >= 1 else spawn(t))
m.done()
