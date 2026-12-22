"""Volteel: an electric eel with a raised head; the two ends of its moustache are electrodes."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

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
    def box(self, bone, at, size3, color, rot=None, bevel=0, taper=1.0, **kw):
        if bevel: return super().box(bone, at, size3, color, rot=rot, bevel=bevel, taper=taper, **kw)
        q = rot.q if rot else Quaternion(); x, y, z = (s / 2 for s in size3); k = taper
        self.raw([Vector(at) + q @ Vector(p) for p in ((-x, -y, -z), (x, -y, -z), (x, y, -z), (-x, y, -z), (-x * k, -y * k, z), (x * k, -y * k, z), (x * k, y * k, z), (-x * k, y * k, z))],
                 [[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], bone, color, **kw)

CORAL, TEAL, VIOLET, SAND, LIGHT = '#ff7d6b', '#1f9e9a', '#4b2f7a', '#f0d9ae', '#7dfff0'
WHITE, DARK = '#fbf7ee', '#1c1030'
m = Lean('volt', 'Volteel', height=1.3, side='brine', about='An electric eel with a moustache of two electrodes. Its lightning jumps on to neighbours.')
N, DS, Y0, ZB = 9, .235, -.38, .19

# ---- bones: the body lies on the ground, every piece moves by itself along one curve; neck and head stand on the first
m.bone('root', (0, 0, 0), (0, 0, .1))
for i in range(N): m.bone(f'b{i}', (0, Y0 + DS * i, ZB), (0, Y0 + DS * (i + 1), ZB), 'root')
m.bone('n1', (0, Y0 - .10, .24), (0, Y0 - .16, .60), 'b0')
m.bone('n2', (0, Y0 - .16, .60), (0, Y0 - .10, .92), 'n1')
H = Vector((0, Y0 - .10, .90))
m.bone('head', H, H + Vector((0, -.35, .1)), 'n2')
m.bone('jaw', H + Vector((0, -.02, -.02)), H + Vector((0, -.38, -.05)), 'head')
EY = H + Vector((.225, -.23, .225))
m.bones_lr('lid', EY, EY + Vector((0, 0, .12)), 'head')
B0, B1, B2 = H + Vector((.16, -.46, .05)), H + Vector((.56, -.68, .08)), H + Vector((.66, -.66, .36))
m.bones_lr('barb', B0, B1, 'head')
m.bones_lr('tip', B1, B2, 'barb')
G = H + Vector((.20, .02, .02))
m.bones_lr('gill', G, G + Vector((.3, .1, .1)), 'head')
m.bone('zap', H + Vector((0, -.74, .40)), H + Vector((0, -.70, .5)), 'head', hidden=True)
m.bone('bolt', H + Vector((0, -.42, .02)), H + Vector((0, -.8, .02)), 'head', hidden=True)

# ---- body: one tube from the tail to the head
YT = Y0 + DS * N
ST = [((0, YT + .02, .12), .06), ((0, YT - .22, .17), .14)] + [((0, YT - .22 - .234 * i, .20 + .06 * min(i / 3, 1)), .20 + .075 * min(i / 3, 1)) for i in range(1, 8)]
ST += [((0, Y0 - .10, .27), .27), ((0, Y0 - .23, .47), .24), ((0, Y0 - .17, .68), .20), ((0, Y0 - .10, .90), .17)]
def bw(p):
    """weights of a place on the middle line"""
    if p.y > Y0 - .02:
        x = clamp((p.y - Y0) / DS - .5, 0, N - 1); i = min(int(x), N - 2); k = x - i
        return {f'b{i}': 1 - k, f'b{i + 1}': k} if k > 0 else {f'b{i}': 1}
    a, b, c = ramp(p.z, .20, .42), ramp(p.z, .48, .74), ramp(p.z, .84, .98)
    w = {'b0': 1 - a, 'n1': a * (1 - b), 'n2': a * b * (1 - c), 'head': a * b * c}
    return {k: v for k, v in w.items() if v > 0}
SEG = 8; n = len(m.v)
m.tube([p for p, r in ST], [r for p, r in ST], TEAL, 'root', seg=SEG)
for i in range(len(ST)):
    p = Vector(ST[i][0]); w = bw(p)
    for j in range(SEG):
        q = n + i * SEG + j; v = m.v[q]; m.w[q] = w; ground = i < 9
        under = (v.z - p.z) < -.5 * ST[i][1] if ground else (v.y - p.y) < -.6 * ST[i][1]
        c = '#ffb09a' if under else '#8f62d0' if v.z > p.z + .5 * ST[i][1] or (not ground and v.y > p.y) else '#5f3c9c'; m.c[q] = tuple(clamp(x * (.9 if ground and v.z < p.z else 1.05)) for x in rgb(c))
# the fin: a wide ribbon in the player's colour all along the back
rib = []; wts = []
for i in range(1, len(ST) - 1):
    a, b = Vector(ST[i - 1][0]), Vector(ST[i + 1][0]); d = (b - a).normalized(); up = Vector((1, 0, 0)).cross(d); up = up if up.z > 0 or up.y > 0 else -up
    p, r = Vector(ST[i][0]), ST[i][1]; w = bw(p); hgt = (.21 if i % 2 else .05) + .01 * min(i, 4)
    rib += [p + up * r * .82 + Vector((.075, 0, 0)), p + up * (r + hgt) - d * .10, p + up * r * .82 - Vector((.075, 0, 0))]; wts += [w] * 3
k = len(rib) // 3; f = []
for i in range(k - 1): a, b = 3 * i, 3 * i + 3; f += [[a + 1, b + 1, b, a], [a + 2, b + 2, b + 1, a + 1]]
f += [[2, 1, 0], [3 * k - 3, 3 * k - 2, 3 * k - 1]]
m.raw(rib, f, wts, TEAM)
# lamps on both sides, on the violet rings
for i in range(1, len(ST) - 2):
    p, r = Vector(ST[i][0]), ST[i][1]; w = bw(p); d = (Vector(ST[i + 1][0]) - Vector(ST[i - 1][0])).normalized(); up = Vector((1, 0, 0)).cross(d); up = up if up.z > 0 or up.y > 0 else -up
    o = (Vector((.70, 0, 0)) + up * .72).normalized(); t2 = d.cross(o); s = .10 + .28 * (r - .14)
    c0 = p + o * r * .96; m.raw([c0 + d * s * .75 + o * .012, c0 + t2 * s * .8, c0 - d * s * .75 + o * .012, c0 - t2 * s * .8], [[3, 2, 1, 0]], [w] * 4, LIGHT, glow=2.5, mirror=True)
# tail paddle, lying flat so that one sees it from above
m.plate(f'b{N - 1}', [(0, -.12), (.20, .16), (.17, .36), (0, .24), (-.17, .36), (-.20, .16)], .08, CORAL, at=(0, YT + .06, .13), rot=rx(90))

# ---- head
m.ball('head', H + Vector((0, -.14, .07)), (.30, .37, .20), '#8f62d0', seg=9, rings=5, shade=.15)
m.ball('jaw', H + Vector((0, -.19, -.055)), (.285, .36, .12), CORAL, seg=8, rings=4)
m.ball('head', H + Vector((0, -.16, -.02)), (.26, .345, .06), '#5a1436', seg=6, rings=3)
for x in (-.15, .15): m.spike('jaw', H + Vector((x, -.46, -.03)), H + Vector((x * 1.1, -.51, .15)), .05, WHITE, seg=4)
m.ball('head', EY, .17, WHITE, seg=7, rings=5, mirror=True, shade=.05)
m.ball('head', EY + Vector((.010, -.112, .085)), (.088, .055, .095), DARK, seg=6, rings=3, rot=rx(36), mirror=True)
m.lathe('lid_l', EY, [(.205, .0), (.168, .122), (.055, .198)], '#5f3c9c', seg=6, rot=rx(76) * ry(-10), mirror=True)
m.tube([B0, B0.lerp(B1, .5) + Vector((0, -.05, -.08)), B1], [.065, .06, .05], '#ffb09a', 'barb_l', seg=3, mirror=True)
m.tube([B1, B2], [.05, .04], '#ffb09a', 'tip_l', seg=3, mirror=True)
m.ball('tip_l', B2, .115, LIGHT, seg=5, rings=3, glow=2.5, mirror=True)
q = rz(14) * rx(18)
m.plate('gill_l', [(0, -.10), (.30, -.24), (.26, -.02), (.46, .08), (.28, .15), (.22, .36), (0, .14)], .08, TEAM, at=G + Vector((-.03, .04, 0)), rot=q, mirror=True)

# ---- lightning, only seen in the attack and in the idle spark
def zig(bone, pts, r, glow=4): m.tube(pts, [r * .4] + [r] * (len(pts) - 2) + [r * .3], '#d8fffb', bone, seg=3, glow=glow)
Z = H + Vector((0, -.74, .40))
zig('zap', [Z + Vector(p) for p in ((-.46, 0, 0), (-.18, .02, .16), (-.04, -.02, -.12), (.14, .02, .14), (.46, 0, 0))], .05)
Q = H + Vector((0, -.46, .02))
zig('bolt', [Q + Vector(p) for p in ((0, 0, 0), (.12, -.22, .10), (-.10, -.40, -.06), (.12, -.75, .08), (0, -1.1, 0))], .08)
for a in (.6, 2.6, 4.4): m.spike('bolt', Q, Q + Vector((.36 * cos(a), -.42, .36 * sin(a))), .05, '#d8fffb', seg=3, glow=4)

# ---- the curve on which it lies
LAM = 1.70
def curve(om, phase, lift=None, twist=None, dy0=0.0, near=1.0):
    """A meander: the heading swings by om degrees along the body, so that it can slide along itself without slipping."""
    def th(s): return math.radians(om) * sin(2 * pi * (s / LAM + phase))
    x = y = mx = my = 0.0; J = sum(cos(th(LAM * i / 40)) for i in range(40)) / 40        # the middle line of the curve is x = 0
    for i in range(40):
        mx += x / 40; my += (y - J * LAM * i / 40) / 40; h = th(LAM * (i + .5) / 40); x -= sin(h) * LAM / 40; y += cos(h) * LAM / 40
    p, x, y = {}, -mx, Y0 - my
    for i in range(N):
        h = th(DS * (i + .0)); p[f'b{i}'] = move(x, y - Y0 - DS * i + dy0, lift(i) if lift else 0) * rz(math.degrees(h)) * ry(twist(i) if twist else 0)
        if i == 0: p['_a'] = math.degrees(h)
        for j in range(4): h = th(DS * (i + (j + .5) / 4)); x -= sin(h) * DS / 4; y += cos(h) * DS / 4
    return p, J
def lids(k): return {'lid_l': rx(-125 * k), 'lid_r': rx(-125 * k)}
def pair(b, f): return {b + '_l': f(1), b + '_r': f(-1)}
def idle(t):
    p, _ = curve(66, .06 + .015 * wave(t)); a = p.pop('_a'); w = wave(t); bl = bump(t, .42, .45, .49)
    turn = track(t, (0, 0), (.12, 22), (.36, 22), (.5, -20), (.72, -20), (.88, 0), (1, 0))
    p.update({'n1': rz(-a * .6) * rx(4 * w), 'n2': rz(-a * .4) * rx(-5 * wave(t, .1)) * ry(3 * w), 'head': rz(turn) * rx(3 * wave(t, .3)) * ry(turn * .35), 'jaw': rx(5 + 4 * wave(t, 0, 2))})
    p.update(pair('barb', lambda s: rx(8 * wave(t, .1 * s)) * rz(s * 5 * w))); p.update(pair('tip', lambda s: rx(14 * wave(t, .25 + .1 * s)) * rz(s * 10 * wave(t, .2))))
    p.update(pair('gill', lambda s: rz(s * 9 * wave(t, 0, 2)) * ry(-s * 6 * w))); p.update(lids(.18 + .8 * bl))
    sp = bump(t, .76, .785, .80) + bump(t, .81, .83, .86)
    if sp > .02: p['zap'] = size(1, 1, .3 + sp)
    return p
WALK = .70; L = LAM * curve(52, 0)[1]
def walk(t):
    p, _ = curve(52, -t); a = p.pop('_a')
    p.update({'n1': rz(-a * .7) * rx(-16) * ry(5 * wave(t)), 'n2': rz(-a * .3) * rx(-6 + 4 * wave(t, 0, 2)) * ry(-8 * wave(t)), 'head': rx(16 + 5 * wave(t, .3, 2)) * rz(5 * wave(t, .2)), 'jaw': rx(5)})
    p.update(pair('barb', lambda s: rx(22 + 10 * wave(t, .1, 2)) * rz(-s * 14))); p.update(pair('tip', lambda s: rx(26 + 14 * wave(t, .3, 2))))
    p.update(pair('gill', lambda s: rz(s * (22 + 8 * wave(t, 0, 2))))); p.update(lids(.22))
    return p
def attack(t):
    c = track(t, (0, 0), (.38, 1), (.46, -1), (.62, -.8), (1, 0)); ch = ramp(t, .05, .30) * (1 - ramp(t, .42, .50)); hit = bump(t, .41, .47, .68)
    j = hit * wave(t, 0, 14)
    p, _ = curve(66 + 8 * max(c, 0), .06, lift=lambda i: .10 * max(0, wave(t, i * .13, 3)) * hit, dy0=.12 * c); a = p.pop('_a')
    back = max(c, 0); fwd = max(-c, 0)
    p.update({'n1': rz(-a * .6) * rx(24 * back - 30 * fwd), 'n2': rz(-a * .4) * rx(14 * back - 24 * fwd) * ry(4 * j), 'head': rx(-26 * back + 40 * fwd) * ry(5 * j) * size(1 + .06 * hit), 'jaw': rx(5 + 34 * fwd * (hit > .02) + 4 * back)})
    p.update(pair('barb', lambda s: rz(s * (34 * ch - 26 * fwd)) * rx(-10 * ch + 30 * fwd))); p.update(pair('tip', lambda s: rz(s * (30 * ch - 20 * fwd)) * rx(24 * fwd)))
    p.update(pair('gill', lambda s: rz(-s * (24 * hit + 10 * ch)) * size(1 + .35 * hit + .1 * ch))); p.update(lids(track(t, (0, .18), (.3, .55), (.42, .55), (.47, 0), (.7, 0), (1, .18))))
    if ch > .1: p['zap'] = size(1.0 - .35 * ch, 1, ch * (1 + .6 * wave(t, 0, 15)))
    if hit > .03: p['bolt'] = size(1.1 + .5 * wave(t, 0, 12), .25 + 1.0 * min(1, hit * 1.5), 1.1 + .5 * wave(t, .3, 10))
    return p
def death(t):
    k = ramp(t, .22, .60); jolt = bump(t, .0, .10, .34) * wave(t, 0, 12) + .5 * bump(t, .68, .74, .80)
    p, _ = curve(66 - 14 * k, .06, dy0=.30 * k, lift=lambda i: .16 * abs(jolt) * (i % 2) + .16 * bump(t, .22, .4, .56), twist=lambda i: 180 * ramp(t, .22 + .015 * i, .56 + .02 * i)); a = p.pop('_a')
    # the neck: first stiff, then it falls to the ground in front, belly up
    p.update({'n1': rz(-a * .6 * (1 - k)) * rx(track(t, (0, 0), (.12, 20), (.3, 14), (.60, -56), (.68, -66), (.76, -56), (1, -56))), 'n2': rx(track(t, (0, 0), (.12, 12), (.62, -56), (1, -56))) * ry(10 * jolt),
              'head': rx(track(t, (0, 0), (.14, -16), (.6, 100), (1, 100))) * ry(-74 * k + 8 * jolt), 'jaw': rx(track(t, (0, 5), (.1, 34), (.6, 14), (.75, 30), (1, 30)))})
    p.update(pair('barb', lambda s: rz(-s * 30 * k) * rx(20 * jolt - 46 * k))); p.update(pair('tip', lambda s: rx(30 * jolt - 40 * k) * size(1 - .7 * ramp(t, .6, .9))))       # the lamps go out
    p.update(pair('gill', lambda s: rz(s * 20 * k))); p.update(lids(track(t, (0, 0), (.4, 0), (.62, .95), (1, .95)))); p['lid_l'] = rx(-55 * k)
    z = bump(t, .02, .1, .24) + bump(t, .68, .72, .78)
    if z > .05: p['zap'] = size(1.1, 1, z)
    return p
def spawn(t):
    k = ramp(t, 0, .7); up = track(t, (0, 1), (.35, 1), (.66, -.18), (.82, .05), (1, 0)); s = lerp(.35, 1, ramp(t, 0, .55))
    p, _ = curve(66 + 14 * (1 - k), .06 + .55 * (1 - k)); a = p.pop('_a'); p['root'] = size(s)
    p.update({'n1': rz(-a * .6) * rx(-52 * up), 'n2': rz(-a * .4) * rx(-30 * up), 'head': rx(66 * up) * ry(20 * wave(t, 0, 3) * bump(t, .5, .7, 1)), 'jaw': rx(5 + 26 * bump(t, .55, .7, .95))})
    p.update(pair('barb', lambda s: rx(-50 * up))); p.update(pair('tip', lambda s: rx(-60 * up))); p.update(pair('gill', lambda s: rz(s * 40 * up) * size(1 + .3 * bump(t, .55, .7, .95)))); p.update(lids(track(t, (0, 1), (.4, 1), (.6, .0), (1, .18))))
    sp = bump(t, .62, .70, .84)
    if sp > .05: p['zap'] = size(1, 1, sp)
    return p
m.clip('idle', 3.0, idle)
m.clip('walk', WALK, walk, speed=L / WALK)
m.clip('attack_a', 1.1, attack)
m.attack('attack_a', 'Chain lightning', 'beam', .51, 6.0, LIGHT, damage='energy', bone='bolt', at=tuple(Q), about='Charges its moustache; the lightning jumps on to neighbours.')
m.clip('death', 1.5, death)
m.clip('spawn', 1.1, spawn)
m.done()
