"""Kettle: a grumpy tea kettle on two clogs. Lamps for eyes, the spout for a nose, a furnace grin, and four flak pipes for shoulders."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

ORANGE, LIGHT, CREAM, DARK, STEEL, BRASS, YELLOW, LAMP, BLACK, SKIN, SKIN2, LEATHER = \
    '#f07a2a', '#ff9a4c', '#f3e3c0', '#3f4756', '#9aa7b5', '#d9a441', '#ffcf2e', '#ffd27a', '#20242e', '#e0a070', '#8a5638', '#7a4a2c'

class Lean(Model):       # thrifty shapes: small things get few sides, flat ends are one polygon, spikes are plain cones, boxes have sharp edges
    def raw(self, verts, faces, weights, color, **kw):
        n = getattr(self, 'ends', 0); self.ends = 0
        if n:
            b = len(verts) - 1 - n; faces = [list(range(n, 0, -1))] + faces[n:-n] + [list(range(b, b + n))]
            faces = [[i - 1 for i in f] for f in faces]; verts = verts[1:-1]; weights = weights if isinstance(weights, str) else weights[1:-1]
        super().raw(verts, faces, weights, color, **kw)
    def lathe(self, bone, at, profile, color, seg=12, **kw):
        self.ends = seg; super().lathe(bone, at, profile, color, seg=seg, **kw)
    def tube(self, path, radii, color, bones, seg=8, **kw):
        self.ends = seg if kw.get('cap', True) else 0; super().tube(path, radii, color, bones, seg=seg, **kw)
    def spike(self, bone, base, tip, r, color, seg=5, flat=1.0, **kw):
        a, b = Vector(base), Vector(tip); d = (b - a).normalized(); s = (Vector((1, 0, 0)) if abs(d.x) < .9 else Vector((0, 1, 0))); s = (s - d * s.dot(d)).normalized(); u = d.cross(s); n = seg
        self.raw([a + s * r * cos(2 * pi * i / n) + u * r * flat * sin(2 * pi * i / n) for i in range(n)] + [b], [[i, (i + 1) % n, n] for i in range(n)] + [list(range(n))[::-1]], bone, color, **kw)
    def box(self, bone, at, size3, color, rot=None, bevel=0, taper=1.0, **kw):
        if bevel: return super().box(bone, at, size3, color, rot=rot, bevel=bevel, taper=taper, **kw)
        q = rot.q if rot else Quaternion(); x, y, z = (s / 2 for s in size3); k = taper
        self.hexa([Vector(at) + q @ Vector(p) for p in ((-x, -y, -z), (x, -y, -z), (x, y, -z), (-x, y, -z), (-x * k, -y * k, z), (x * k, -y * k, z), (x * k, y * k, z), (-x * k, y * k, z))], bone, color, **kw)
    def hexa(self, pts, bone, color, **kw):       # any block from 8 corners: 4 below (counter-clockwise seen from above), 4 above them
        self.raw(pts, [[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], bone, color, **kw)
    def ring(self, bone, at, R, r, color, axis='z', n=10, seg=4, **kw):
        at = Vector(at); f = {'z': lambda a: (cos(a), sin(a), 0), 'y': lambda a: (cos(a), 0, sin(a)), 'x': lambda a: (0, cos(a), sin(a))}[axis]
        self.tube([at + Vector(f(2 * pi * i / n)) * R for i in range(n + 1)], r, color, bone, seg=seg, cap=False, **kw)

def kick(t, at, w=.22): return ramp(t, at - .045, at) * (1 - ramp(t, at, at + w))      # a blow: up at once, slowly back
def E(a): return rx(a[0]) * ry(a[1]) * rz(a[2])

m = Lean('kettle', 'Kettle', height=3.4, side='rig', about='A walking tea kettle with a temper. Four pipes pop flak at whatever flies.')
Z = 1.98; R = .92

m.bone('root', (0, 0, 0), (0, 0, .3))
m.bone('pot', (0, .02, 1.45), (0, .02, 2.2), 'root')
m.bone('lid', (0, .02, 2.66), (0, .02, 3.0), 'pot')
m.bone('spout', (0, -.84, 1.98), (0, -1.2, 2.2), 'pot')
m.bones_lr('brow', (.36, -.84, 2.40), (.6, -.8, 2.40), 'pot')
m.bone('jaw', (0, -.80, 1.60), (0, -1.0, 1.55), 'pot')
m.bone('cape', (0, .84, 2.34), (0, 1.1, 1.8), 'pot'); m.bone('cape2', (0, 1.08, 1.78), (0, 1.2, 1.3), 'cape')
m.bones_lr('guns', (.98, .10, 2.20), (1.3, .10, 2.20), 'pot')
m.bones_lr('pa', (1.18, .10, 2.20), (1.18, -.5, 2.8), 'guns'); m.bones_lr('pb', (1.50, .10, 2.20), (1.50, -.5, 2.8), 'guns')
m.bones_lr('thigh', (.46, .06, 1.42), (.62, .46, .92), 'pot')
m.bones_lr('shank', (.62, .46, .92), (.62, .04, .30), 'thigh')
m.bones_lr('foot', (.62, .04, .30), (.62, -.5, .10), 'shank')
m.bone('steam', (0, -1.64, 2.66), (0, -1.7, 2.9), 'root', hidden=True)
m.bone('puff', (0, .02, 2.74), (0, .02, 3.0), 'pot', hidden=True)

# ---- pot
m.lathe('pot', (0, .02, 0), [(.42, 1.26), (.80, 1.42), (1.0, 1.74)], DARK, seg=14, shade=.2)
m.lathe('pot', (0, .02, 0), [(1.0, 1.72), (1.02, 1.98), (.93, 2.30), (.72, 2.54)], ORANGE, seg=14, shade=.2)
m.lathe('pot', (0, .02, 0), [(.74, 2.50), (.76, 2.58), (.64, 2.64)], BRASS, seg=14, metal=True)
m.lathe('pot', (0, .02, 0), [(1.05, 1.68), (1.07, 1.75), (1.05, 1.82)], BRASS, seg=14, metal=True)
m.lathe('lid', (0, .02, 0), [(.71, 2.65), (.64, 2.76), (.38, 2.89), (.12, 2.94)], TEAM, seg=12)
m.lathe('lid', (0, .02, 0), [(.10, 2.90), (.17, 3.02), (.14, 3.13), (.05, 3.17)], BRASS, seg=7, metal=True)
# handle over the top
H = [(.90, .02, 2.36), (1.0, .02, 2.86), (.72, .02, 3.26), (.30, .02, 3.42)]
m.tube(H + [(-x, y, z) for x, y, z in H[::-1]], [.08, .08, .09, .11, .11, .09, .08, .08], DARK, 'pot', seg=6)
m.tube([(.40, .02, 3.39), (.30, .02, 3.42), (-.30, .02, 3.42), (-.40, .02, 3.39)], .165, CREAM, 'pot', seg=7)
# ---- face
m.lathe('pot', (.38, -.74, 2.18), [(.27, 0), (.30, .20)], DARK, seg=10, rot=rx(-66), mirror=True)
m.lathe('pot', (.38, -.915, 2.258), [(.245, 0), (.16, .08)], LAMP, seg=9, rot=rx(-66), glow=2.6, mirror=True)
m.ball('pot', (.35, -1.0, 2.285), (.085, .04, .10), BLACK, seg=6, rings=4, rot=rx(24), mirror=True)
m.box('brow_l', (.40, -.86, 2.50), (.62, .26, .12), DARK, rot=ry(-16) * rx(-20), mirror=True)
m.tube([(0, -.80, 1.90), (0, -1.16, 1.96), (0, -1.46, 2.22), (0, -1.62, 2.56)], [.27, .23, .17, .13], ORANGE, 'spout', seg=8)
m.tube([(0, -1.57, 2.48), (0, -1.65, 2.66)], [.15, .20], BRASS, 'spout', seg=8, metal=True)
m.tube([(-.56, -.80, 1.66), (-.30, -.96, 1.56), (0, -1.0, 1.53), (.30, -.96, 1.56), (.56, -.80, 1.66)], [(.10, .10), (.14, .12), (.15, .12), (.14, .12), (.10, .10)], '#ff6a1c', 'pot', seg=6, up=(0, 0, 1), glow=2.6)
for x, y in ((-.40, -1.0), (-.14, -1.10), (.14, -1.10), (.40, -1.0)): m.box('pot', (x, y, 1.565), (.09, .08, .36), DARK)
m.tube([(-.66, -.76, 1.50), (-.34, -1.02, 1.36), (0, -1.08, 1.32), (.34, -1.02, 1.36), (.66, -.76, 1.50)], .09, STEEL, 'jaw', seg=5, metal=True)
# ---- cape, coal box
m.tube([(0, .84, 2.40), (0, 1.02, 2.10), (0, 1.12, 1.74), (0, 1.28, 1.30)], [(.50, .06), (.60, .07), (.68, .06), (.78, .04)], TEAM, ['cape', 'cape2'], seg=6, up=(1, 0, 0))
# ---- flak pipes, pointing up and forward
D = Vector((0, -.62, .78)).normalized()
m.lathe('guns_l', (.92, .10, 2.20), [(.24, 0), (.24, .16), (.13, .22), (.13, .74)], DARK, seg=8, rot=ry(90), mirror=True)
for b, x, l in (('pa_l', 1.18, 1.12), ('pb_l', 1.50, .92)):
    c = Vector((x, .10, 2.20))
    m.tube([c - D * .34, c + D * l], [.15, .13], STEEL, b, seg=8, metal=True, mirror=True)
    m.tube([c + D * (l - .16), c + D * (l + .04)], [.15, .21], BRASS, b, seg=8, metal=True, mirror=True)
    m.tube([c + D * l, c + D * (l + .09)], [.15, .15], BLACK, b, seg=8, mirror=True)
    m.tube([c - D * .46, c - D * .20], [.17, .19], YELLOW, b, seg=8, mirror=True)
    for s in ('_l', '_r'):
        k = 1 if s == '_l' else -1; e = Vector((x * k, c.y, c.z)) + D * (l + .06); m.bone(f'f{b[:2]}{s}', e, e + D * .2, b[:2] + s, hidden=True)
        m.spike(f'f{b[:2]}{s}', e, e + D * .95, .34, '#ffb43a', seg=6, glow=4)
# ---- legs and clogs
m.tube([(.46, .06, 1.44), (.62, .46, .92)], [.21, .16], ORANGE, 'thigh_l', seg=7, mirror=True)
m.ball('shank_l', (.62, .46, .92), .20, BRASS, seg=7, rings=5, mirror=True, metal=True)
m.tube([(.62, .46, .92), (.62, .04, .30)], [.12, .15], STEEL, 'shank_l', seg=6, metal=True, mirror=True)
m.hexa([(.36, -.62, 0), (.88, -.62, 0), (.86, .34, 0), (.38, .34, 0), (.42, -.52, .24), (.82, -.52, .24), (.78, .26, .36), (.46, .26, .36)], 'foot_l', DARK, mirror=True)
m.hexa([(.33, -.70, 0), (.91, -.70, 0), (.90, -.34, 0), (.34, -.34, 0), (.40, -.60, .26), (.84, -.60, .26), (.84, -.34, .31), (.40, -.34, .31)], 'foot_l', YELLOW, mirror=True)
# ---- steam
for i, (y, z, r) in enumerate(((0, .02, .11), (-.12, .17, .17), (.10, .36, .23))): m.ball('steam', ((0, .10, -.08)[i], -1.66 + y, 2.72 + z), r, ('#cfd4da', '#e2e6ea', '#f6f8fa')[i], seg=6, rings=4)
for i in range(5):
    a = 2 * pi * i / 5 + .3; m.ball('puff', (.70 * cos(a), .02 + .70 * sin(a), 2.72), .15, '#eef1f4', seg=5, rings=4)

# ---- animation
LEGS = [dict(u='thigh_l', l='shank_l', f='foot_l', phase=0, bend=(.1, 1, 0)), dict(u='thigh_r', l='shank_r', f='foot_r', phase=.5, bend=(-.1, 1, 0))]
def build(pot=(0, 0, 0), at=(0, 0, 0), lid=0, lt=(0, 0, 0), brow=0, spout=(0, 0, 0), jaw=0, cape=0, cz=0, gl=0, gr=0, rec=(0, 0, 0, 0), flash=(0, 0, 0, 0), steam=None, sk=1, puff=0, gait=None, feet=None):
    p = {'root': Pose(), 'pot': move(*at) * E(pot), 'lid': move(0, 0, lid) * E(lt), 'brow_l': ry(-brow) * move(0, 0, -.0015 * abs(brow)), 'brow_r': ry(brow) * move(0, 0, -.0015 * abs(brow)), 'spout': E(spout), 'jaw': rx(jaw),
         'cape': rx(-cape) * rz(cz), 'cape2': rx(-cape * .7) * rz(cz), 'guns_l': rx(-gl), 'guns_r': rx(-gr)}
    for n, r, f in zip(('pa_l', 'pa_r', 'pb_l', 'pb_r'), rec, flash):
        p[n] = move(*(-D * .34 * r)); 
        if f > .03: p['f' + n] = size(f)
    if steam is not None:
        e = m.point(p, 'spout', (0, -1.65, 2.66)) - Vector((0, -1.65, 2.66)); p['steam'] = size(max(sk * bump(steam, 0, .4, 1), .001)) * move(e.x, e.y - .10 * steam, e.z + .40 * steam)
    if puff > .01 and puff < .99: p['puff'] = size(.6 + .9 * puff, .6 + .9 * puff, max(1.2 * bump(puff, 0, .3, 1), .001)) * move(0, 0, .2 * puff)
    if gait: m.step(p, gait[0], LEGS, *gait[1:])
    elif feet is not None:
        for g, (o, tl) in zip(LEGS, feet): m.reach(p, g['u'], g['l'], m.bones[g['l']][1] + Vector(o), g['bend'], last=g['f'], last_pose=rx(tl))
    else: m.plant(p, LEGS)
    return p
def idle(t):       # it simmers: the lid begins to rattle, then blows off a puff
    boil = bump(t, .35, .62, .72); hop = bump(t, .62, .68, .80); b = wave(t)
    return build(at=(.02 * wave(t, .2), 0, -.05 + .025 * b), pot=(1.5 * wave(t, .1), 1.5 * wave(t, .2), 5 * wave(t, .0)), lid=.02 * boil * abs(wave(t, 0, 9)) + .20 * hop, lt=(4 * boil * wave(t, 0, 8) - 9 * hop, 5 * boil * wave(t, .2, 9), 0), brow=4 * wave(t, .2) + 10 * boil - 16 * hop,
                 spout=(3 * b + 6 * hop, 0, 0), jaw=2 * b - 8 * hop, cape=2 * b, cz=3 * wave(t, .3), gl=4 * wave(t, .1), gr=4 * wave(t, .55), steam=(t * 2) % 1, sk=.7 + .5 * hop, puff=clamp((t - .63) / .25))
def walk(t):       # a heavy waddle: the pot swings over the standing foot, the lid hops at every step
    d = wave(t, .08, 2); h = abs(wave(t, .02))
    return build(at=(.13 * wave(t, .94), 0, -.10 + .055 * wave(t, .10, 2)), pot=(-4 + 2.5 * wave(t, .3, 2), 8 * wave(t, .94), 7 * wave(t, .25)), lid=.09 * max(0, wave(t, -.10, 2)), lt=(4 * wave(t, -.1, 2), 7 * wave(t, .85), 0), brow=4, spout=(5 * wave(t, -.05, 2), 0, 0), jaw=4 * d,
                 cape=12 + 6 * wave(t, .1, 2), cz=7 * wave(t, .1), gl=6 * wave(t, .2, 2), gr=6 * wave(t, .2, 2), steam=(t * 2) % 1, sk=1.0, gait=(t, 1.10, .26, .6))
SH = (.24, .38, .52, .66)
def attack(t):
    r = [kick(t, a, .26) for a in SH]; f = [bump(t, a - .06, a, a + .11) for a in SH]; a = ramp(t, 0, .16) * (1 - ramp(t, .82, 1)); s = sum(r); lr = r[0] - r[1] + r[2] - r[3]
    return build(at=(0, .06 * a, -.05 - .15 * a - .10 * min(s, 1.2)), pot=(9 * a + 3 * s, 5 * lr, -5 * lr), lid=.24 * min(s, 1.1), lt=(8 * s, 10 * lr, 0), brow=16 * a, spout=(-6 * a, 0, 0), jaw=-12 * a, cape=8 * s, gl=-6 * a, gr=-6 * a, rec=r, flash=f, steam=clamp((t - .2) / .7), sk=1.0, puff=clamp((t - .22) / .5))
def death(t):       # the lid shoots off, the knees go, the pot sits down hard and rolls on to its side
    d = track(t, (0, 0), (.20, 0), (.44, 1), (1, 1)); q = track(t, (0, 0), (.44, 0), (.68, 1), (.78, .90), (.88, 1), (1, 1)); u = ramp(t, .12, .24)
    p = build(at=(-.10 * wave(t * 2.2) * (1 - d) + .42 * q, .10 * d, -.05 + .04 * u - .32 * d - .30 * q), pot=(4 * d + 6 * q, 7 * wave(t * 2.2) * (1 - d) + 62 * q, -10 * q), brow=-22 * u + 34 * q, spout=(-16 * q, 0, 14 * q), jaw=-24 * q, cape=20 * bump(t, .2, .4, .6), gl=20 * d, gr=30 * d,
              steam=clamp((t - .14) / .5) if t < .64 else clamp((t - .64) / .36) if t < .99 else None, sk=1.8, puff=clamp((t - .12) / .4), feet=(((.12 * d + .10 * q, -.30 * d, .02 * q), 0), ((-.16 * d, -.34 * d, .0), 0)))
    # the lid flies in model space and lands beside
    k = ramp(t, .14, .86); L = Vector((0, .02, 2.70)); want = Vector((lerp(0, -1.75, k), lerp(.02, .35, k), track(t, (0, 2.66), (.14, 2.68), (.40, 4.1), (.80, .08), (1, .08)))) if t > .14 else None
    if want:
        d0 = m.deltas(p, 'pot')['pot']; h = m.bones['lid'][0]; loc = d0.inverted() @ want; qn = d0.to_quaternion().inverted() @ (rx(track(t, (.14, 0), (.80, 540 + 14), (1, 554))) * rz(200 * k)).q
        p['lid'] = Pose(qn, loc - h)
    return p
def spawn(t):       # squats like a pot on a stove, boils, stands up with a pop
    u = track(t, (0, 0), (.30, 0), (.56, 1.12), (.72, .94), (.84, 1), (1, 1)); b = bump(t, 0, .22, .36); h = bump(t, .42, .56, .78)
    return build(at=(0, .05 * (1 - u), -.05 - .72 * (1 - u)), pot=(0, 4 * b * wave(t, 0, 7), 0), lid=.03 * b * abs(wave(t, 0, 8)) + .50 * h, lt=(-16 * h, 10 * h, 0), brow=18 * (1 - u) - 10 * h, spout=(10 * h, 0, 0), jaw=-10 * h, cape=24 * h, gl=70 * (1 - u), gr=70 * (1 - u), steam=clamp((t - .4) / .6) if t > .4 else None, sk=1.6, puff=clamp((t - .44) / .4))

m.clip('idle', 3.0, idle); m.clip('walk', 1.0, walk, speed=1.10 / .6)
m.clip('attack_a', 1.1, attack); m.attack('attack_a', 'Flak pipes', 'projectile', [round(a * 1.1, 2) for a in SH], 9, '#ffb43a', radius=1.5, bone='pot', at=(1.2, -.65, 3.1), about='Pops shrapnel at flyers')
m.clip('death', 1.5, death); m.clip('spawn', 1.1, spawn)
m.done()
