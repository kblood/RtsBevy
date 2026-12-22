"""Angler: an anglerfish that is all mouth, on two sturdy waddling legs. Set: buried, only its lure dances above the sand; then the lid opens."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

CORAL, CORAL2, TEAL, TEAL2, VIOLET, VIOLET2, SAND, SAND2, SPOT = '#f0624f', '#ff9a82', '#1f9e9a', '#4fcfc4', '#4b2f7a', '#7a55b8', '#dcbf8c', '#f7e6c2', '#7dfff0'
DARK, MOUTH = '#1d1430', '#b8304e'


class Lean(Model):       # thrifty shapes: flat ends are one polygon, spikes are plain cones, sides follow the size
    def raw(self, verts, faces, weights, color, **kw):
        n = getattr(self, 'ends', 0); self.ends = 0
        if n:
            b = len(verts) - 1 - n; faces = [list(range(n, 0, -1))] + faces[n:-n] + [list(range(b, b + n))]
            faces = [[i - 1 for i in f] for f in faces]; verts = verts[1:-1]; weights = weights if isinstance(weights, str) else weights[1:-1]
        super().raw(verts, faces, weights, color, **kw)
    def lathe(self, bone, at, profile, color, seg=12, **kw):
        self.ends = seg; super().lathe(bone, at, profile, color, seg=seg, **kw)
    def tube(self, path, radii, color, bones, seg=6, **kw):
        self.ends = seg if kw.get('cap', True) else 0
        super().tube(path, radii, color, bones, seg=seg, **kw)
    def spike(self, bone, base, tip, r, color, seg=4, flat=1.0, **kw):
        a, b = Vector(base), Vector(tip); d = (b - a).normalized(); s = (Vector((1, 0, 0)) if abs(d.x) < .9 else Vector((0, 1, 0)))
        s = (s - d * s.dot(d)).normalized(); u = d.cross(s); n = seg
        self.raw([a + s * r * cos(2 * pi * i / n) + u * r * flat * sin(2 * pi * i / n) for i in range(n)] + [b],
                 [[i, (i + 1) % n, n] for i in range(n)], bone, color, **kw)          # open below: always stuck into something

m = Lean('angler', 'Angler', height=1.8, side='brine', about='Buries itself, shows only its lure and rises for one enormous bite.')
# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('body', (0, .10, .50), (0, -.2, .55), 'root')
m.bone('head', (0, .52, .84), (0, .2, 1.2), 'body')          # the lid of the mouth, hinged at the back
m.bone('lure0', (0, .02, 1.30), (0, -.10, 1.68), 'head')
m.bone('lure1', (0, -.10, 1.68), (0, -.52, 1.78), 'lure0')
m.bone('lure2', (0, -.52, 1.78), (0, -.80, 1.50), 'lure1')
m.bones_lr('lid', (.36, -.40, 1.14), (.36, -.5, 1.3), 'head', hidden=True)
m.bone('tail', (0, .56, .66), (0, .85, .72), 'body')
m.bone('tail2', (0, .85, .72), (0, 1.15, .80), 'tail')
m.bones_lr('fin', (.60, .12, .70), (.95, .25, .72), 'body')
m.bones_lr('leg', (.30, .16, .46), (.42, -.04, .30), 'body')
m.bones_lr('shin', (.42, -.04, .30), (.40, .10, .07), 'leg')
m.bones_lr('foot', (.40, .10, .07), (.42, -.2, .04), 'shin')
m.bone('mound', (0, 0, 0), (0, 0, .2), 'root', hidden=True)
LEGS = [dict(u='leg_l', l='shin_l', f='foot_l', phase=0, bend=(.4, -1, .2)), dict(u='leg_r', l='shin_r', f='foot_r', phase=.5, bend=(-.4, -1, .2))]
# ---- the bowl: belly, lower jaw and all the teeth
C = (0, -.06, .82); SQ = 1.12
m.lathe('body', C, [(.24, -.52), (.52, -.40), (.67, -.18), (.70, 0)], TEAL, seg=12, squash=SQ, color2=VIOLET); m.f.pop(); m.fm.pop()          # open above
m.ball('body', (0, -.32, .70), (.26, .36, .10), CORAL2, seg=6, rings=3, color2='#ffb8a4')       # tongue
m.tube([(.70 * sin(2 * pi * i / 12), C[1] - .70 * SQ * cos(2 * pi * i / 12), .83) for i in range(13)], .065, CORAL2, 'body', seg=3, cap=False)
v = [(r * cos(2 * pi * j / 12), C[1] + r * SQ * sin(2 * pi * j / 12), z) for r, z in ((.69, .84), (.40, .62)) for j in range(12)] + [(0, C[1], .58)]
m.raw(v, [[j, (j + 1) % 12, 12 + (j + 1) % 12, 12 + j] for j in range(12)] + [[12 + j, 12 + (j + 1) % 12, 24] for j in range(12)], 'body', MOUTH, color2='#e0506a')
def rimpt(deg, r, z): a = math.radians(deg); return Vector((r * sin(a), C[1] - r * SQ * cos(a), z))
for a, h in ((-84, .17), (-60, .26), (-36, .20), (-13, .33), (12, .22), (35, .34), (60, .20), (84, .24)):
    m.spike('body', rimpt(a, .69, .83), rimpt(a, .74, .86 + h), .075, SAND2, seg=3)
# ---- the lid: forehead, eyes, upper teeth
v = [(r * cos(2 * pi * j / 12), C[1] + r * SQ * sin(2 * pi * j / 12), C[2] + z) for r, z in ((.63, .03), (.65, .14), (.55, .32), (.33, .46)) for j in range(12)] + [(0, C[1], C[2] + .51)]
m.raw(v, [[i * 12 + j, i * 12 + (j + 1) % 12, i * 12 + 12 + (j + 1) % 12, i * 12 + 12 + j] for i in range(3) for j in range(12)] + [[36 + j, 36 + (j + 1) % 12, 48] for j in range(12)], 'head', VIOLET, color2=VIOLET2)
m.raw(v[:12] + [(0, C[1], C[2] + .22)], [[(j + 1) % 12, j, 12] for j in range(12)], 'head', '#e0506a', color2=MOUTH)       # the palate
for a, h in ((-70, .16), (-46, .20), (-23, .15), (0, .22), (23, .14), (47, .22), (72, .15)): m.spike('head', rimpt(a, .60, .88), rimpt(a, .60, .87 - h), .06, SAND2, seg=3)
for s, r in ((1, .20), (-1, .165)):
    b = Vector((s * .37, -.42, 1.17)); m.ball('head', b, r, '#fff0c8', seg=7, rings=4); m.ball('head', b + Vector((s * .02, -r * .72, .02)), (r * .55, r * .42, r * .6), DARK, seg=5, rings=3)
    m.ball('head', b + Vector((s * .05, -r * 1.08, r * .35)), .03, SPOT, seg=4, rings=2, glow=3)
    m.ball('lid_l' if s > 0 else 'lid_r', b, (r * 1.22, r * 1.36, r * 1.22), VIOLET2, seg=6, rings=4)
for x, y, z, r in ((.0, -.42, 1.24, .055), (.30, .16, 1.23, .06), (-.34, .10, 1.2, .07), (-.16, .32, 1.22, .05)): m.spike('head', (x, y, z), (x * 1.15, y * 1.05, z + r), r * 1.3, SPOT, seg=5, glow=1.5)
# lure: a rod, a shining bulb and two tiny leaves that dance
m.tube([(0, .10, 1.0), (0, .0, 1.50), (0, -.10, 1.70), (0, -.32, 1.80), (0, -.54, 1.77), (0, -.74, 1.60)], [.075, .06, .05, .045, .04, .035], VIOLET2, ['lure0', 'lure1', 'lure2'], seg=4, color2=CORAL2)
m.ball('lure2', (0, -.80, 1.47), (.14, .14, .16), SPOT, seg=7, rings=4, glow=4)
for s in (1, -1): m.spike('lure2', (s * .06, -.78, 1.58), (s * .34, -.76, 1.72), .10, TEAM, seg=3, flat=.5, shade=.05)
# ---- fins in the player's colour
def fan(bone, pts, thick, color, **kw):          # flat fan: first point is the root, both sides
    p = [Vector(q) for q in pts]; n = len(p); nrm = (p[1] - p[0]).cross(p[-1] - p[0]).normalized() * thick / 2
    m.raw([q - nrm for q in p] + [q + nrm for q in p], [[0, i + 1, i] for i in range(1, n - 1)] + [[n, n + i, n + i + 1] for i in range(1, n - 1)] +
          [[i, (i + 1) % n, n + (i + 1) % n, n + i] for i in range(n)], bone, color, **kw)
m.raw([(-.05, .02, 1.30), (.05, .02, 1.30), (0, .16, 1.66), (-.05, .28, 1.28), (.05, .28, 1.28), (0, .40, 1.62), (-.05, .48, 1.12), (.05, .48, 1.12), (0, .74, 1.42), (-.04, .60, .92), (.04, .60, .92)],
      [[0, 1, 2], [1, 4, 2], [3, 0, 2], [4, 5, 2], [3, 2, 5], [4, 7, 5], [6, 3, 5], [7, 8, 5], [6, 5, 8], [7, 10, 8], [9, 6, 8], [10, 9, 8]], 'head', TEAM, shade=.06)
m.tube([(0, .50, .66), (0, .82, .70), (0, 1.08, .78)], [.30, .19, .10], VIOLET, ['body', 'tail', 'tail2'], seg=5, color2=VIOLET2)
fan('tail2', [(0, 1.02, .77), (0, 1.36, .48), (0, 1.32, .78), (0, 1.42, 1.18), (0, 1.16, 1.04)], .06, TEAM, shade=.05)
fan('fin_l', [(.60, .10, .72), (.92, -.06, .86), (1.06, .16, .80), (1.02, .42, .72), (.72, .36, .66)], .05, TEAM, shade=.05, mirror=True)
# ---- legs
m.tube([(.28, .16, .50), (.42, -.04, .32)], [.20, .15], VIOLET, 'leg_l', seg=5, color2=VIOLET2, mirror=True)
m.tube([(.42, -.05, .33), (.40, .10, .05)], [.14, .11], VIOLET2, 'shin_l', seg=5, mirror=True)
f = [(.40, .22, .10), (.16, -.22, .015), (.30, -.18, .06), (.44, -.36, .015), (.52, -.17, .06), (.70, -.20, .015)]
m.raw([*f, (.40, .24, 0)], [[0, 1, 2], [0, 2, 3], [0, 3, 4], [0, 4, 5], [6, 5, 4, 3, 2, 1], [0, 6, 1], [0, 5, 6]], 'foot_l', CORAL, color2=CORAL2, mirror=True)
# sand it throws up
sv = [(r * (1 + .07 * sin(j * 4.1 + r * 9)) * cos(2 * pi * j / 10), r * (1 + .07 * sin(j * 4.1 + r * 9)) * sin(2 * pi * j / 10), z) for r, z in ((.92, .0), (.60, .19), (.36, .07)) for j in range(10)]
m.raw(sv, [[i * 10 + j, i * 10 + (j + 1) % 10, i * 10 + 10 + (j + 1) % 10, i * 10 + 10 + j] for i in range(2) for j in range(10)] + [list(range(20, 30))], 'mound', '#8d7657', color2='#c4a87c')

# ---- poses
def blend(a, b, k):      # a hidden bone that a pose does not name stays hidden
    out = {}
    for n in set(a) | set(b):
        z = size(.001) if n in m.hidden else Pose(); p, q = a.get(n, z), b.get(n, z); out[n] = Pose(p.q.slerp(q.q, k), p.loc.lerp(q.loc, k), p.s.lerp(q.s, k))
    return out
def lids(k): return {'lid_l': size(k), 'lid_r': size(k)} if k > .03 else {}
def lure(a=0, b=0, c=0, side=0): return {'lure0': rx(a) * ry(side), 'lure1': rx(b) * ry(side), 'lure2': rx(c) * ry(side * .5)}
def idle(t):
    b = wave(t); p = {'body': move(0, 0, .018 * b) * ry(1.5 * wave(t, .25)), 'head': rx(9 + 5 * wave(t, -.1) + 5 * bump(t, .55, .62, .75))}; m.plant(p, LEGS)
    p.update(lure(4 * wave(t, .1), 5 * wave(t), 9 * wave(t, -.15), 6 * wave(t, .3))); p.update({'fin_l': ry(-14 * wave(t, 0, 2)), 'fin_r': ry(14 * wave(t, 0, 2)), 'tail': rz(10 * wave(t)), 'tail2': rz(14 * wave(t, -.2))})
    p.update(lids(max(bump(t, .3, .33, .36), bump(t, .4, .43, .46)))); return p
def walk(t):            # a heavy waddle, the lid claps at each step
    p = {'body': move(.07 * wave(t, .05), 0, .05 * wave(t, .12, 2)) * ry(8 * wave(t, .05)) * rz(7 * wave(t, .25)) * rx(-3), 'head': rx(12 + 9 * wave(t, -.1, 2))}
    m.step(p, t, LEGS, .46, .17, duty=.56)
    p.update(lure(9 * wave(t, -.1, 2), 8 * wave(t, -.2, 2), 16 * wave(t, -.3, 2), 9 * wave(t, -.05))); p.update({'fin_l': ry(-22 * wave(t, 0, 2)), 'fin_r': ry(22 * wave(t, 0, 2)), 'tail': rz(-16 * wave(t, .2)), 'tail2': rz(-22 * wave(t, .05))}); return p
I0 = idle(0)
def snap(t, a=.38, b=.5):          # how far the lid stands open during a bite
    return track(t, (0, 10), (a, 84), (b, -2), (b + .1, 5), (b + .18, 0), (1, 9))
def attack(t):
    w, s = track(t, (0, 0), (.30, 1), (.48, 0), (1, 0)), track(t, (0, 0), (.30, 0), (.48, 1), (.62, .9), (1, 0)); e = 1 - ramp(t, 0, .12) + ramp(t, .85, 1)
    p = {'body': move(0, .14 * w - .42 * s, -.08 * w + .10 * bump(t, .3, .42, .55) - .05 * s) * rx(16 * w - 14 * s), 'head': rx(snap(t))}; m.plant(p, LEGS)
    p.update(lure(-20 * w + 24 * s, 20 * s, 34 * s)); p.update({'fin_l': ry(-40 * w + 24 * s), 'fin_r': ry(40 * w - 24 * s), 'tail': rx(-14 * w + 20 * s), 'tail2': rx(-14 * w + 24 * s)}); return blend(p, I0, clamp(e))
DEEP = -1.42            # buried so far that the rod and the bulb look out
def buried(t, d=1.0):
    p = {'body': move(0, .10 * d, DEEP * d), 'head': rx(9 * (1 - d)), 'mound': size(d) if d > .02 else size(.001)}
    p.update({'leg_l': rx(0), 'fin_l': ry(60 * d), 'fin_r': ry(-60 * d)}); return p
def set_idle(t):
    p = buried(t); h = abs(wave(t, 0, 2)); p.update(lure(4 * wave(t, 0, 1), 8 * wave(t, .1, 2), 16 * wave(t, 0, 2), 14 * wave(t))); p['lure0'] = p['lure0'] * move(0, 0, .07 * h) * rz(24 * wave(t, .2)) * move(0, 0, .34); p['lure2'] = p['lure2'] * size(1.25); return p
S0 = set_idle(0)
def special(t):         # wriggles itself into the sand
    d = ramp(t, .15, .9); sh = wave(t, 0, 5) * bump(t, .05, .5, .95); p = buried(t, d); p['body'] = p['body'] * rz(16 * sh) * ry(7 * wave(t, .2, 5) * bump(t, .05, .5, .95)); p['mound'] = size(max(.001, ramp(t, .05, .4) * (1 + .35 * bump(t, .3, .6, 1))))
    fold = 1 - ramp(d, .05, .5)
    for s in 'lr': p[f'leg_{s}'] = rx(50 * (1 - fold)); p[f'shin_{s}'] = rx(-30 * (1 - fold))
    p.update(lure(-14 * bump(t, .1, .4, .9), 10 * sh, 20 * sh)); p.update(lids(bump(t, .1, .4, .9)))
    if t < .15: p = blend(I0, p, ramp(t, 0, .15))
    return blend(p, S0, ramp(t, .85, 1)) if t > .85 else p
def set_attack(t):      # up out of the ground, wide open, and shut
    u = track(t, (0, 0), (.12, -.05), (.36, 1.12), (.50, .92), (.66, .92), (1, 0)); p = {'body': move(0, .10 * (1 - u) - .12 * u, DEEP * (1 - u) + .1 * u) * rx(12 * bump(t, .1, .32, .5)), 'mound': size(1 + .5 * bump(t, .1, .34, .8))}
    p['head'] = rx(track(t, (0, 0), (.12, 0), (.34, 96), (.42, 96), (.50, -2), (.58, 5), (.66, 0), (1, 0)))
    for s, k in (('_l', 1), ('_r', -1)): p['fin' + s] = ry(k * (60 - 110 * bump(t, .1, .36, .8))); p['leg' + s] = rx(-20 * u); p['shin' + s] = rx(-24 * u)
    p.update({'tail': rx(20 * u)}); p.update(lure(-20 * u, -10 * u, 10 * u)); return blend(p, S0, clamp(1 - ramp(t, 0, .08) + ramp(t, .9, 1)))
def death(t):           # falls on its back, legs in the air; the light goes out
    a, b = ramp(t, 0, .2), ramp(t, .18, .62); k = b + .05 * bump(t, .62, .75, .9)
    p = {'root': move(0, -.62 * b, .50 * bump(t, .15, .4, .65) + .0) * rx(0), 'body': move(0, .50 * b, .36 * b) * rx(158 * k) * ry(10 * k), 'head': rx(9 + 24 * a - 21 * b + 16 * bump(t, .55, .68, .85))}
    for i, s in enumerate('lr'): tw = 26 * wave(t, .3 * i, 4) * b * (1 - ramp(t, .65, 1)); p['leg_' + s] = rx(-24 * b + tw); p['shin_' + s] = rx(-30 * b - tw); p['foot_' + s] = rx(-40 * b)
    p.update(lure(-34 * b, 34 * b, 60 * b)); p['lure2'] = p['lure2'] * size(1 - .35 * ramp(t, .6, 1)); p.update({'fin_l': ry(-30 * b), 'fin_r': ry(30 * b), 'tail': rx(-24 * b)}); p.update(lids(ramp(t, .55, .75))); return blend(I0, p, ramp(t, 0, .15))
def spawn(t):           # hops out of a splash of sand and lands on its feet
    g = track(t, (0, .1), (.3, .8), (.55, 1), (1, 1)); z = track(t, (0, -1.4), (.34, .55), (.58, -.02), (1, 0)); sq = bump(t, .5, .62, .85)
    p = {'body': move(0, 0, z - .10 * sq) * size(g * (1 + .10 * sq), g * (1 + .10 * sq), g * (1 - .14 * sq)) * rz(-360 * (1 - ramp(t, 0, .5)) if t < .5 else 0), 'head': rx(9 + 55 * bump(t, .05, .32, .6) + 14 * bump(t, .6, .72, .9)), 'mound': size(max(.001, bump(t, 0, .2, .75)))}
    if t > .52: m.plant(p, LEGS)
    else:
        for s in 'lr': p['leg_' + s] = rx(20); p['shin_' + s] = rx(-20)
    p.update(lure(24 * sq, 20 * sq, 30 * sq)); p.update({'fin_l': ry(-40 * bump(t, .1, .35, .7)), 'fin_r': ry(40 * bump(t, .1, .35, .7))}); return blend(p, I0, ramp(t, .85, 1)) if t > .85 else p
m.clip('idle', 2.6, idle); L = .8; m.clip('walk', L, walk, speed=.46 / (.56 * L))
m.clip('attack_a', .9, attack); m.attack('attack_a', 'Snap', 'melee', .45, 1.6, SPOT, bone='body', at=(0, -.8, .9))
m.clip('special', 1.1, special); m.clip('set_idle', 2.4, set_idle)
m.clip('set_attack', 1.2, set_attack); m.attack('set_attack', 'The enormous bite', 'melee', .6, 2.0, SPOT, radius=1.2, bone='body', at=(0, -.8, .9))
m.clip('death', 1.4, death); m.clip('spawn', 1.0, spawn)
m.done()
