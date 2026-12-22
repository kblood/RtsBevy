"""Boxcar: a shipping container on six wheels, pulled along by a bulldog of a cab with an underbite. Somebody looks out of every hole."""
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

m = Lean('boxcar', 'Boxcar', height=2.6, side='rig', about='A shipping container on six wheels. Eight sit inside and shoot out of every hole.')
WR = .46; WY = (-1.72, .62, 1.62)

m.bone('root', (0, 0, 0), (0, 0, .3))
m.bone('chassis', (0, 0, .5), (0, 0, .8), 'root')
m.bone('cab', (0, -1.0, .75), (0, -1.6, .75), 'chassis')
m.bone('bumper', (0, -2.2, .62), (0, -2.4, .62), 'cab')
m.bone('box', (0, .75, .86), (0, .75, 1.6), 'chassis')
m.bone('ramp', (0, 2.24, .92), (0, 2.24, 1.6), 'box')
for i in range(3): m.bones_lr(f'w{i}', (.86, WY[i], WR), (1.1, WY[i], WR), 'root')
for i, y in enumerate((-.02, 1.38)): m.bones_lr(f'flap{i}', (1.08, y, 2.02), (1.4, y, 1.9), 'box')
m.bones_lr('fs', (1.40, .46, 1.78), (1.6, .46, 1.78), 'box', hidden=True)
HATCH = [(.50, -.12), (-.50, .30), (.50, 1.28), (-.50, 1.56)]
for i, (x, y) in enumerate(HATCH):
    m.bone(f'lid{i}', (x, y + .34, 2.42), (x, y + .5, 2.5), 'box')
    m.bone(f'g{i}', (x, y, 2.1), (x, y, 2.6), 'box')
for i in range(3): m.bone(f'gun{i}', (HATCH[i][0], HATCH[i][1] - .12, 2.68), (HATCH[i][0], HATCH[i][1] - .5, 2.68), f'g{i}')
m.bone('flag', (.98, 2.12, 3.0), (.98, 2.6, 3.0), 'box')
m.bone('smoke', (-.80, -.62, 2.15), (-.80, -.62, 2.4), 'chassis', hidden=True)

# ---- running gear
m.box('chassis', (0, .1, .62), (1.05, 4.3, .22), DARK)
for i, y in enumerate(WY):
    m.lathe(f'w{i}_l', (.98, y, WR), [(.42, -.19), (WR + .02, .10), (.33, .20)], BLACK, seg=10, rot=ry(90), mirror=True)
    m.lathe(f'w{i}_l', (1.17, y, WR), [(.24, 0), (.17, .07)], (YELLOW, CREAM, CREAM)[i], seg=5, rot=ry(90), mirror=True)
m.box('chassis', (.98, 1.12, 1.0), (.42, 1.95, .09), DARK, mirror=True)
# ---- the cab: a bulldog with an underbite
m.hexa([(-.80, -2.12, .62), (.80, -2.12, .62), (.92, -.86, .62), (-.92, -.86, .62), (-.70, -1.98, 1.30), (.70, -1.98, 1.30), (.90, -.86, 1.42), (-.90, -.86, 1.42)], 'cab', CREAM)
m.hexa([(-.78, -1.62, 1.33), (.78, -1.62, 1.33), (.88, -.86, 1.40), (-.88, -.86, 1.40), (-.66, -1.28, 1.96), (.66, -1.28, 1.96), (.76, -.84, 2.0), (-.76, -.84, 2.0)], 'cab', DARK)
m.hexa([(-.80, -1.56, 1.93), (.80, -1.56, 1.93), (.84, -.80, 1.99), (-.84, -.80, 1.99), (-.72, -1.46, 2.08), (.72, -1.46, 2.08), (.78, -.80, 2.14), (-.78, -.80, 2.14)], 'cab', CREAM)
m.box('cab', (.0, -1.62, 1.40), (.36, .76, .14), ORANGE, rot=rx(-6))
for k in (1, -1): m.box('cab', (.37 * k, -1.50, 1.65), (.46, .05, .36), '#9fd8e8', rot=rx(28))
m.box('cab', (0, -2.10, .98), (.62, .12, .42), DARK)
for x in (-.18, 0, .18): m.box('cab', (x, -2.17, .98), (.07, .06, .40), STEEL)
m.lathe('cab', (.55, -1.94, 1.20), [(.24, 0), (.29, .22)], DARK, seg=9, rot=rx(-78), mirror=True)
m.lathe('cab', (.55, -2.15, 1.245), [(.24, 0), (.15, .08)], LAMP, seg=9, rot=rx(-78), glow=2.6, mirror=True)
m.box('cab', (.56, -2.02, 1.50), (.60, .34, .10), ORANGE, rot=rx(-10) * ry(12), mirror=True)
m.hexa([(-1.02, -2.46, .40), (1.02, -2.46, .40), (1.02, -2.16, .40), (-1.02, -2.16, .40), (-1.06, -2.52, .72), (1.06, -2.52, .72), (1.02, -2.16, .72), (-1.02, -2.16, .72)], 'bumper', YELLOW)
for x in (-.55, 0, .55): m.hexa([(x - .20, -2.50, .41), (x, -2.50, .41), (x, -2.4, .41), (x - .20, -2.4, .41), (x, -2.55, .73), (x + .20, -2.55, .73), (x + .20, -2.4, .73), (x, -2.4, .73)], 'bumper', BLACK)
m.spike('bumper', (.70, -2.34, .70), (.76, -2.40, 1.02), .13, CREAM, seg=4, mirror=True)
m.tube([(-.80, -.66, .8), (-.80, -.66, 2.05), (-.80, -.56, 2.24)], .10, STEEL, 'chassis', seg=6, metal=True)
m.box('cab', (.92, -1.02, 1.02), (.10, .40, .60), TEAM, mirror=True)
# ---- the container
Y0, Y1 = -.50, 2.22; YM = (Y0 + Y1) / 2; LY = Y1 - Y0
m.box('box', (0, YM, 1.62), (2.0, LY, 1.48), ORANGE, shade=.2)
m.box('box', (0, YM, 2.385), (2.10, LY + .10, .07), LIGHT)
for y in (Y0, Y1): m.box('box', (1.0, y, 1.62), (.16, .16, 1.56), DARK, mirror=True)
for y in (.32, .68, 1.04, 1.76): m.box('box', (1.01, y, 1.42), (.09, .15, 1.0), '#d9661c', mirror=True)
m.box('box', (0, YM, .90), (2.12, LY + .06, .12), DARK)
m.box('box', (-1.03, 1.38, 1.28), (.09, .56, .50), CREAM, rot=rx(9)); m.box('box', (.58, .56, 2.44), (.62, .46, .06), CREAM, rot=rz(-12))
for y in (-.44, .24, .95, 2.16): m.box('box', (0, y, 2.435), (2.04, .13, .05), '#ffb878')
m.box('ramp', (0, 2.36, 1.60), (1.84, .10, 1.36), CREAM, shade=.18)
for z in (1.25, 1.95): m.box('ramp', (0, 2.42, z), (1.74, .10, .14), ORANGE)
m.box('box', (0, 2.24, 1.60), (1.7, .10, 1.3), '#4a2f22'); m.box('box', (0, 2.27, 2.08), (.5, .08, .14), LAMP, glow=2)
for i, y in enumerate((-.02, 1.38)):       # awnings with a pipe gun under each
    m.box('box', (1.0, y, 1.84), (.07, .62, .36), BLACK, mirror=True)
    m.box(f'flap{i}_l', (1.27, y, 2.0), (.44, .74, .07), TEAM, rot=ry(16), mirror=True)
    m.tube([(.9, y, 1.80), (1.42, y - .22, 1.78)], [.07, .06], STEEL, 'box', seg=4, mirror=True)
    m.spike('fs_l', (1.40, y - .22, 1.78), (1.95, y - 1.15, 1.77), .30, '#ffb43a', seg=5, glow=4, mirror=True)
# ---- hatches and the people in them
def lid(i, tilt):
    x, y = HATCH[i]; m.lathe(f'lid{i}', (x, y, 2.45), [(.35, 0), (.31, .08)], TEAM, seg=8)
for i in range(4):
    x, y = HATCH[i]; m.lathe('box', (x, y, 2.41), [(.40, 0), (.38, .06)], DARK, seg=8); lid(i, 0)
HATS = [YELLOW, CREAM, ORANGE, YELLOW]; FACE = [SKIN, SKIN2, SKIN, SKIN2]; COAT = ['#5f7f8f', LEATHER, '#5f7f8f', LEATHER]
for i in range(4):
    x, y = HATCH[i]; b = f'g{i}'
    m.tube([(x, y + .02, 2.12), (x, y, 2.60)], [.20, .17], COAT[i], b, seg=7)
    m.ball(b, (x, y - .02, 2.74), (.16, .16, .16), FACE[i], seg=7, rings=5)
    m.lathe(b, (x, y, 2.77), [(.26, 0), (.19, .10), (.08, .22)], HATS[i], seg=8, rot=rx(6))
    m.box(b, (x, y - .16, 2.76), (.26, .07, .09), BLACK)
    m.ball(b, (x, y - .20, 2.90), .06, LAMP, seg=5, rings=3, glow=3)
    if i < 3:
        g = f'gun{i}'; s = .12
        m.box(g, (x - s, y - .28, 2.60), (.13, .40, .16), DARK); m.tube([(x - s, y - .45, 2.62), (x - s, y - .92, 2.62)], [.06, .075], STEEL, g, seg=5, metal=True)
        m.tube([(x + .20, y + .02, 2.54), (x + .16, y - .22, 2.48), (x - .04, y - .34, 2.56)], .06, COAT[i], b, seg=5)
        m.bone(f'fl{i}', (x - s, y - .98, 2.62), (x - s, y - 1.2, 2.62), g, hidden=True)
        m.spike(f'fl{i}', (x - s, y - .98, 2.62), (x - s, y - 2.05, 2.62), .40, '#ffb43a', seg=5, glow=4)
m.tube([(.98, 2.18, 2.3), (.98, 2.18, 3.2)], .035, STEEL, 'box', seg=4)
m.hexa([(.96, 2.2, 2.86), (1.0, 2.2, 2.86), (1.0, 2.78, 2.92), (.96, 2.78, 2.92), (.96, 2.2, 3.18), (1.0, 2.2, 3.18), (1.0, 2.78, 3.12), (.96, 2.78, 3.12)], 'flag', TEAM)
for i, (y, z, r) in enumerate(((0, .05, .11), (.10, .20, .15), (.02, .36, .18))): m.ball('smoke', (-.80, -.54 + y, 2.25 + z), r, ('#8f8a92', '#a8a3a8', '#c2bdc0')[i], seg=5, rings=4)

# ---- animation
def build(ch=(0, 0, 0), dz=0, cab=(0, 0, 0), box=(0, 0, 0), bz=0, bump_=0, ramp_=0, roll=0, up=(1, 1, 1, .12), look=(0, 0, 0, 0), aim=(0, 0, 0), rec=(0, 0, 0), flaps=0, frec=0, lids=(-105, -118, -100, 0), smoke=None, flag=0, flash=(0, 0, 0), side=(0, 0)):
    p = {'chassis': move(0, 0, dz) * E(ch), 'cab': E(cab), 'box': move(0, 0, bz) * E(box), 'bumper': rx(bump_), 'ramp': rx(ramp_), 'flag': rz(flag)}
    for i in range(3):
        for s in '_l', '_r': p[f'w{i}{s}'] = rx(-roll)
    for i in range(4):
        p[f'g{i}'] = move(0, .05 * (rec[i] if i < 3 else 0), -.62 * (1 - up[i])) * rx(8 * (rec[i] if i < 3 else 0)) * rz(look[i]) * size(1.2)
        p[f'lid{i}'] = rx(-lids[i])
    for i in range(3):
        p[f'gun{i}'] = rx(aim[i] + 14 * rec[i]) * move(0, .16 * rec[i], 0)
        if flash[i] > .03: p[f'fl{i}'] = size(flash[i])
    for i in (0, 1):
        for s, k in (('_l', 1), ('_r', -1)): p[f'flap{i}{s}'] = ry(-k * (flaps + frec * (8 if i else -8)))
    for s, f in zip(('_l', '_r'), side):
        if f > .03: p['fs' + s] = size(1, f, f)
    if smoke is not None: p['smoke'] = size(max(1.1 * bump(smoke, 0, .4, 1), .001)) * move(0, .28 * smoke, .30 * smoke)
    return p
def idle(t):
    j = .006 * wave(t, 0, 10); peek = bump(t, .30, .42, .80)
    return build(dz=.012 * wave(t) + j, ch=(.6 * wave(t, .1), .7 * wave(t, .3), 0), cab=(1 * wave(t, .4), 0, 0), box=(0, 1 * wave(t, .2), 0),
                 up=(1 + .05 * wave(t, .1), 1 + .05 * wave(t, .5), 1 + .05 * wave(t, .8), .12 + .62 * peek), look=(28 * wave(t), 35 * wave(t, .4), -30 * wave(t, .2), 60 * bump(t, .42, .52, .74) - 30 * bump(t, .35, .42, .5)),
                 lids=(-105, -118, -100, -4 - 62 * peek), flaps=3 * wave(t, .3), smoke=(t * 2) % 1, flag=12 * wave(t, 0, 2))
def walk(t):
    b = wave(t, 0, 2); return build(dz=.035 * b, ch=(1.6 * wave(t, .2, 2), 1.6 * wave(t, .1), 0), cab=(2.2 * wave(t, .35, 2), 0, 0), box=(1.6 * wave(t, .55, 2), 2.4 * wave(t, -.02), 0), bz=.03 * max(0, wave(t, -.2, 2)), roll=360 * t,
                 up=(1 + .10 * wave(t, -.2, 2), 1 + .10 * wave(t, -.35, 2), 1 + .10 * wave(t, -.5, 2), .25 + .12 * wave(t, -.3, 2)), look=(6 * wave(t), 8 * wave(t, .3), 6 * wave(t, .6), 0), aim=(4 * b, -4 * b, 4 * b), lids=(-105 + 8 * b, -118 - 8 * b, -100 + 8 * b, -20 - 14 * wave(t, -.3, 2)),
                 flaps=7 * wave(t, -.25, 2), smoke=(t * 2) % 1, flag=22 * wave(t, 0, 2))
SHOTS = (.22, .44, .66)
def attack(t):
    r = [kick(t, a, .26) for a in SHOTS]; f = [bump(t, a - .06, a, a + .12) for a in SHOTS]; a = ramp(t, 0, .14) * (1 - ramp(t, .84, 1)); s = sum(r)
    return build(dz=-.03 * s, ch=(2.2 * s, 1.6 * (r[0] - r[1] + r[2]), 0), box=(1.5 * s, 2 * (r[0] - r[1] + r[2]), 0), up=(1 + .14 * a, 1 + .14 * a, 1 + .14 * a, lerp(.12, .62, a)), aim=(-4 * a, -4 * a, -4 * a), rec=r, flash=f, side=(f[1], max(f[0], f[2])), look=(0, 0, 0, 30 * wave(t, 0, 2) * a),
                 lids=(-105, -118, -100, -4 - 60 * a), flaps=26 * a, frec=s, smoke=0, flag=10 * wave(t, 0, 2))
def special(t):       # everybody out: brakes, down with the ramp, up with the awnings
    o = track(t, (0, 0), (.12, 0), (.34, 1), (.72, 1), (.94, 0), (1, 0)); n = bump(t, 0, .10, .26); b = kick(t, .36, .2)
    return build(ch=(-4 * n + 1.5 * o, 0, 0), dz=-.05 * n - .05 * b, box=(3 * o, 0, 0), ramp_=track(t, (0, 0), (.14, 0), (.34, 128), (.42, 118), (.48, 124), (.74, 124), (.95, 0), (1, 0)), flaps=40 * o, up=(1 + .2 * o, 1 + .2 * o, 1 + .2 * o, .12 + .7 * o),
                 look=(150 * o, 160 * o, 170 * o, 180 * o), aim=(20 * o,) * 3, lids=(-105, -118, -100, -4 - 90 * o), smoke=clamp(t * 1.4), flag=20 * wave(t, 0, 2))
def death(t):
    d = track(t, (0, 0), (.18, -.15), (.42, 1), (.52, .86), (.62, 1), (1, 1)); q = ramp(t, .25, .5)
    p = build(dz=.10 * bump(t, 0, .14, .3) - .30 * d, ch=(-3 * d, 7 * d, 3 * d), cab=(-17 * d, 5 * d, 13 * d), box=(0, 0, 0), bump_=-28 * d, ramp_=track(t, (0, 0), (.4, 0), (.62, 126), (.70, 112), (.8, 122), (1, 122)),
              up=tuple((1 + .25 * bump(t, 0, .10, .22) - ramp(t, .1 + .06 * i, .35 + .06 * i) * 1.5) if i < 3 else .12 + .9 * bump(t, .05, .2, .4) - .5 * ramp(t, .3, .5) for i in range(4)), flaps=track(t, (0, 0), (.3, 40), (.55, -62), (1, -58)), lids=(-105 + 88 * q, -118 - 40 * q, -100 + 60 * q, -4 - 90 * bump(t, .05, .2, .36) - 136 * q), smoke=clamp((t - .35) / .65) if t < .99 else None, flag=-60 * d)
    # the container tips off the frame and lies beside it, its hatches showing: a wreck with quite another outline
    a = track(t, (0, 0), (.16, 6), (.54, -100), (.62, -90), (.70, -97), (1, -97)); o = ramp(t, .2, .54)
    p['box'] = move(-1.12 * o, .22 * o, .42 * o + .30 * bump(t, .18, .32, .5)) * rz(-13 * o) * rx(4 * o) * ry(a)
    for i in (0, 1): p[f'flap{i}_r'] = size(1 - ramp(t, .4, .5))
    k = track(t, (0, 0), (.2, 0), (.95, 1), (1, 1))
    p['w0_r'] = move(-1.0 * k, -.5 * k, -.30 * ramp(t, .55, .85) + .6 * bump(t, .2, .42, .62)) * ry(-86 * ramp(t, .4, .85)) * rx(-300 * k)
    p['w0_l'] = ry(20 * d) * move(.08 * d, 0, 0); p['w1_l'] = ry(-24 * d) * move(.1 * d, 0, 0); p['w2_r'] = ry(-26 * d) * move(-.1 * d, 0, 0); p['w1_r'] = ry(12 * d); p['w2_l'] = ry(14 * d)
    return p
def spawn(t):
    z = track(t, (0, 1.0), (.30, 0), (1, 0)); sq = bump(t, .26, .38, .58) - .5 * bump(t, .5, .62, .78); u = lambda a: track(t, (0, -.2), (a, -.2), (a + .16, 1.25), (a + .3, 1), (1, 1))
    p = build(dz=-.16 * sq, ch=(-5 * bump(t, 0, .2, .4), 0, 0), cab=(-4 * sq, 0, 0), box=(3 * sq, 0, 0), bump_=-10 * sq, up=(u(.36), u(.46), u(.56), .12), lids=tuple(a * ramp(t, s, s + .12) for a, s in ((-105, .34), (-118, .44), (-100, .54))) + (-4,), flaps=track(t, (0, -62), (.4, -62), (.6, 14), (.75, 0), (1, 0)), smoke=clamp((t - .3) / .7) if t < .99 else 0)
    p['root'] = move(0, 0, z); return p

m.clip('idle', 3.0, idle); m.clip('walk', .8, walk, speed=2 * pi * WR / .8)
m.clip('attack_a', 1.0, attack); m.attack('attack_a', 'Hatch salvo', 'projectile', [round(a * 1.0, 2) for a in SHOTS], 7, '#ffb43a', bone='gun0', at=(.36, -1.25, 2.72), about='Everybody inside shoots at once')
m.clip('special', 1.6, special); m.attack('special', 'Everybody out', 'self', .55, 0, '#ffd27a', about='The ramp falls and all climb out')
m.clip('death', 1.4, death); m.clip('spawn', 1.0, spawn)
m.done()
