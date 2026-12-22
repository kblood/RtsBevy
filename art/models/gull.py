"""Gull: a one-man gyrocopter of pipes and canvas dressed up as a sea gull: orange beak, cross brows, webbed feet and a bent wing."""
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

m = Lean('gull', 'Gull', height=1.6, side='rig', about='A gyrocopter of pipes and canvas, painted like the bird its pilot would rather be.')
WHITE, GREY = '#fbf6ea', '#9aa7b5'

m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('body', (0, .1, .55), (0, -.4, .55), 'root')
m.bone('pilot', (0, .02, .72), (0, .02, 1.0), 'body'); m.bone('head', (0, .0, 1.0), (0, 0, 1.2), 'pilot')
m.bone('scarf', (0, .12, 1.0), (0, .40, 1.0), 'pilot'); m.bone('scarf2', (0, .42, 1.0), (0, .75, .98), 'scarf')
m.bone('rotor', (0, .34, 1.50), (0, .34, 1.6), 'body')
m.bone('prop', (0, .74, .98), (0, .84, .98), 'body')
m.bones_lr('wing', (.18, .02, .62), (.62, .0, .84), 'body'); m.bones_lr('tip', (.62, .0, .84), (1.15, .12, .66), 'wing')
m.bone('tail', (0, .85, .64), (0, 1.25, .70), 'body')
m.bones_lr('leg', (.14, .10, .36), (.18, .16, .08), 'body'); m.bones_lr('foot', (.18, .16, .07), (.2, -.1, .03), 'leg')
m.bones_lr('flash', (.40, -.52, .60), (.40, -.7, .60), 'wing', hidden=True)
m.bone('smoke', (0, .60, .60), (0, .7, .8), 'body', hidden=True)

# ---- the bird: white canvas over hoops, orange beak, cross black eyes
m.tube([(0, -.70, .60), (0, -.28, .53), (0, .22, .53), (0, .66, .62), (0, 1.0, .68)], [.18, .29, .28, .15, .07], WHITE, 'body', seg=8, shade=.2)
m.tube([(0, -.86, .64), (0, -1.18, .62), (0, -1.36, .44)], [(.17, .14), (.13, .11), (.03, .03)], ORANGE, 'body', seg=6)
m.ball('body', (0, -.70, .66), (.25, .27, .22), WHITE, seg=8, rings=4)
m.ball('body', (.17, -.76, .76), (.10, .12, .12), YELLOW, seg=6, rings=3, mirror=True)
m.box('body', (.245, -.80, .77), (.05, .09, .10), BLACK, rot=rz(28), mirror=True)
m.box('body', (.15, -.74, .885), (.14, .28, .06), BLACK, rot=ry(14) * rx(-16) * rz(-14), mirror=True)
m.lathe('body', (0, -.06, .70), [(.26, 0), (.25, .10)], DARK, seg=7)
# ---- pilot
m.tube([(0, .02, .66), (0, .02, 1.0)], [.16, .13], LEATHER, 'pilot', seg=6)
m.ball('head', (0, -.02, 1.11), (.13, .13, .13), SKIN, seg=6, rings=4)
m.lathe('head', (0, .02, 1.10), [(.16, 0), (.155, .10), (.08, .19)], LEATHER, seg=7)
m.box('head', (0, -.13, 1.13), (.24, .09, .10), '#9fe6ff')
m.tube([(.12, .02, .94), (.20, -.14, .84), (.10, -.28, .82)], .05, LEATHER, 'pilot', seg=4, mirror=True)
m.lathe('pilot', (0, .02, .95), [(.17, 0), (.15, .10)], TEAM, seg=6)
m.tube([(0, .10, 1.0), (.03, .36, 1.02), (0, .60, .98), (.03, .84, 1.0)], [(.07, .03), (.08, .03), (.09, .025), (.11, .02)], TEAM, ['scarf', 'scarf2'], seg=4, up=(1, 0, 0))
# ---- mast, rotor, engine, prop
m.tube([(0, .34, .66), (0, .34, 1.52)], .045, STEEL, 'body', seg=5, metal=True)
m.tube([(0, .34, .74), (0, .72, .98)], .06, DARK, 'body', seg=5)
m.lathe('body', (0, .52, .90), [(.17, 0), (.17, .20)], DARK, seg=7, rot=rx(0)); m.tube([(.12, .52, .96), (.26, .62, .92)], .05, BRASS, 'body', seg=4, metal=True, mirror=True)
m.lathe('rotor', (0, .34, 1.47), [(.10, 0), (.10, .10), (.04, .15)], BRASS, seg=6, metal=True)
for k in (1, -1):
    m.box('rotor', (.62 * k, .34, 1.53), (1.0, .27, .04), CREAM, rot=rx(6 * k)); m.box('rotor', (1.30 * k, .34, 1.53), (.42, .30, .05), TEAM, rot=rx(6 * k))
m.box('prop', (0, .78, .98), (.09, .05, .66), YELLOW); m.box('prop', (0, .78, .98), (.66, .05, .09), YELLOW)
# ---- wings with the gull's elbow
def wing(x, z): return {'wing_l': 1} if x < .5 else {'tip_l': 1} if x > .75 else {'wing_l': .5, 'tip_l': .5}
def slab(pts, th, color, bones):       # a wing panel from (x, y front, y back, z) ribs
    v = []; w = []
    for x, a, b, z in pts: v += [(x, a, z - th / 2), (x, a, z + th / 2), (x, b, z + th / 3), (x, b, z - th / 3)]; w += [bones(x, z)] * 4
    f = [[0, 1, 2, 3]]
    for i in range(len(pts) - 1): f += [[4 * i + j, 4 * i + 4 + j, 4 * i + 4 + (j + 1) % 4, 4 * i + (j + 1) % 4] for j in range(4)]
    n = 4 * len(pts) - 4; f.append([n + 3, n + 2, n + 1, n]); m.raw(v, f, w, color, mirror=True)
slab([(.16, -.22, .26, .60), (.62, -.26, .20, .86), (.98, -.08, .24, .76)], .08, WHITE, wing)
slab([(.74, -.22, .24, .83), (1.02, -.09, .27, .755)], .15, ORANGE, wing)
slab([(.98, -.08, .24, .76), (1.38, .18, .36, .58)], .07, BLACK, wing)
m.tube([(.40, -.52, .62), (.40, .10, .62)], .055, DARK, 'wing_l', seg=4, mirror=True)
m.spike('flash_l', (.40, -.52, .62), (.40, -1.62, .58), .30, '#ffb43a', glow=4, mirror=True)
# ---- tail feathers, legs
for a, c in ((-26, WHITE), (0, TEAM), (26, WHITE)): m.box('tail', (.26 * sin(math.radians(a)), .85 + .28 * cos(math.radians(a)), .69 - .0), (.20, .54, .05), c, rot=rz(-a), taper=1)
m.tube([(.14, .10, .36), (.18, .16, .06)], .04, ORANGE, 'leg_l', seg=4, mirror=True)
m.hexa([(.03, -.16, 0), (.35, -.16, 0), (.22, .20, 0), (.14, .20, 0), (.05, -.14, .05), (.33, -.14, .05), (.22, .20, .08), (.14, .20, .08)], 'foot_l', ORANGE, mirror=True)
for i, (y, z, r) in enumerate(((.05, .08, .17),)): m.ball('smoke', (0, .60 + y, .80 + z), r, ('#6f6a74', '#8f8a92', '#a8a3a8')[i], seg=5, rings=4)

# ---- animation
def build(at=(0, 0, 0), b=(0, 0, 0), rot=0, prop=0, w=0, tip=0, wl=0, head=(0, 0, 0), pil=(0, 0, 0), sc=(0, 0), tail=(0, 0, 0), leg=0, ll=0, foot=0, flash=(0, 0), smoke=None):
    p = {'root': Pose(), 'body': move(*at) * E(b), 'rotor': rz(rot), 'prop': ry(prop), 'pilot': E(pil), 'head': E(head), 'scarf': rx(sc[0]) * rz(sc[1]), 'scarf2': rx(sc[0] * 1.3) * rz(sc[1] * 1.5), 'tail': E(tail)}
    for s, k, f, l in (('_l', 1, flash[0], ll), ('_r', -1, flash[1], -ll)):
        p['wing' + s] = ry(-k * w - wl); p['tip' + s] = ry(-k * tip); p['leg' + s] = rx(-leg + l); p['foot' + s] = rx(foot)
        if f > .03: p['flash' + s] = size(f)
    if smoke is not None: p['smoke'] = size(max(bump(smoke, 0, .4, 1), .001)) * move(0, .15 * smoke, .25 * smoke)
    return p
def idle(t):       # hangs in the air like a bird on the wind, feet paddling
    b = wave(t); return build(at=(.05 * wave(t, .1), .02 * wave(t, .3), .06 + .05 * wave(t, 0, 2)), b=(2 * wave(t, .2), 5 * wave(t, .1), 4 * wave(t, .3)), rot=360 * 6 * t, prop=360 * 6 * t, w=4 * wave(t, .3, 2), tip=9 * wave(t, .2, 2), head=(0, 0, 40 * wave(t, .15)), sc=(12 * wave(t, 0, 3), 14 * wave(t, .2, 3)),
                               tail=(6 * wave(t, .1, 2), 8 * wave(t, .4), 0), leg=6, ll=16 * wave(t, 0, 3), foot=14 * wave(t, .25, 3))
def walk(t):       # nose down, feet trailing, wings beating a little from pride
    return build(at=(0, 0, .08 + .035 * wave(t)), b=(-15 + 2 * wave(t, .2), 3 * wave(t, .4), 0), rot=720 * t, prop=720 * t, w=7 * wave(t, .1), tip=14 * wave(t, .95), head=(12, 0, 0), pil=(-10, 0, 0), sc=(6 + 10 * wave(t, .1, 2), 8 * wave(t, .3, 2)), tail=(10 + 5 * wave(t, .6), 0, 0), leg=58 + 6 * wave(t, .3), foot=-30, ll=5 * wave(t))
SH = (.22, .40, .58)
def attack(t):
    a = ramp(t, 0, .16) * (1 - ramp(t, .76, 1)); r = [kick(t, x, .16) for x in SH]; s = sum(r); f = [bump(t, x - .07, x, x + .12) for x in SH]; i = idle(0)
    p = build(at=(0, -.10 * a + .07 * s, .05 * a), b=(-15 * a + 4 * s, 3 * (r[0] - r[1] + r[2]), 0), rot=720 * t, prop=720 * t, w=10 * a, tip=-26 * a, head=(10 * a, 0, 0), pil=(-14 * a, 0, 0), sc=(14 * s, 0), tail=(16 * a, 0, 0), leg=40 * a, foot=-20 * a, flash=(f[0] + f[2], f[1] + f[2]))
    k = max(ramp(t, 0, .14) * (1 - ramp(t, .84, 1)), 0); i.pop('rotor'); i.pop('prop'); q = blend(i, p, 1); z = 1 - k
    b0 = i['body']; q['body'] = Pose(p['body'].q @ Quaternion().slerp(b0.q, z), p['body'].loc + b0.loc * z)
    for n in ('head', 'tail', 'wing_l', 'wing_r', 'tip_l', 'tip_r', 'leg_l', 'leg_r', 'foot_l', 'foot_r', 'scarf', 'scarf2'): q[n] = Pose(p[n].q @ Quaternion().slerp(i[n].q, z))
    return q
def death(t):       # the rotor stops with a clunk, it spins down, lands on its beak and falls over; one wing flies off
    f = track(t, (0, .06), (.12, .22), (1, .22)); g = ramp(t, .14, .56) ** 1.4; q = track(t, (0, 0), (.55, 0), (.76, 1), (.84, .93), (.92, 1), (1, 1))
    p = build(at=(.10 * g, -.05 * g, f * (1 - g) + .02 * g - .10 * q), b=(track(t, (0, 0), (.14, 16), (.54, -52), (.76, -10), (1, -10)), 26 * bump(t, .1, .35, .6) + 34 * q, 330 * track(t, (0, 0), (.12, 0), (.58, 1), (1, 1.04))), rot=track(t, (0, 0), (.4, 540), (.7, 640), (1, 650)), prop=track(t, (0, 0), (.6, 900), (1, 930)),
              w=track(t, (0, 0), (.3, 30), (.56, 34), (.76, -18), (1, -14)), tip=track(t, (0, 0), (.3, 20), (.76, -30), (1, -26)), head=(20 * q, 0, 20 * q), pil=(-20 * q, 10 * q, 0), sc=(-60 * bump(t, .2, .45, .6) + 20 * q, 20 * q), tail=(24 * q, 0, 0), leg=-60 * q, ll=40 * bump(t, .1, .3, .6) + 25 * q, smoke=(t * 2.2) % 1 if t < .9 else clamp((t - .9) * 10) if t < .99 else None)
    if t > .56:       # the right wing breaks off and skids away
        k = track(t, (.56, 0), (.86, 1), (1, 1)); D = m.deltas(p, 'body')['body']; h = m.bones['wing_r'][0]
        a = m.point(p, 'wing_r', h); want = Vector((lerp(a.x, a.x - .75, k), lerp(a.y, a.y - .55, k), lerp(a.z, .10, ramp(k, 0, .7)) + .35 * bump(t, .56, .68, .84)))
        q0 = D.to_quaternion(); qw = (q0 @ p['wing_r'].q).slerp((rz(70) * ry(16)).q, k); p['wing_r'] = Pose(q0.inverted() @ qw, D.inverted() @ want - h); p['tip_r'] = blend({'a': p['tip_r']}, {'a': ry(-12)}, k)['a']
    p['rotor'] = rx(16 * q) * ry(-14 * q) * p['rotor']
    return p
def spawn(t):       # stands on its webbed feet, runs up the rotor, hops off
    k = ramp(t, .45, .9); s = bump(t, .25, .42, .55); e = idle(0)
    p = build(at=(0, 0, -.06 * s), b=(0, 0, 0), rot=1080 * t * t, prop=1080 * t * t, w=46 * (1 - ramp(t, .1, .4)) - 14 * s, tip=-90 * (1 - ramp(t, .2, .5)), head=(-14 * s, 0, 30 * bump(t, 0, .15, .3)), sc=(26 * (1 - ramp(t, .4, .7)), 0), tail=(-10 * s, 0, 0), smoke=clamp(t / .5) if t < .5 else None)
    q = blend(p, {n: v for n, v in e.items() if n not in ('rotor', 'prop')}, k); q['rotor'], q['prop'] = p['rotor'], p['prop']; q['body'] = q['body'] * move(0, 0, .16 * bump(t, .5, .72, 1))
    return q

m.clip('idle', 2.4, idle); m.clip('walk', .8, walk, speed=5.0)
m.clip('attack_a', .8, attack); m.attack('attack_a', 'Nail guns', 'projectile', [round(a * .8, 2) for a in SH], 5, '#ffb43a', bone='body', at=(0, -.6, .55), about='Two light guns under the wings')
m.clip('death', 1.3, death); m.clip('spawn', 1.0, spawn)
m.done()
