"""Dredger: a fat patched balloon with a painted fish face, carrying a riveted river barge with tyres on its sides. A crane claw at
the bow holds a ball of scrap and lets it go over the enemy. The skipper stands at the wheel in front and is very pleased."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

ORANGE, CREAM, DARK, STEEL, BRASS, HAZ, LAMP, RUST, BLACK, SKIN, WOOD = \
    '#f07a2a', '#f3e3c0', '#3f4756', '#9aa7b5', '#d9a441', '#f2c230', '#ffd27a', '#c4552a', '#23262e', '#c98a5e', '#b58a58'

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

    # ---- helpers for machines
    def solid(self, bone, verts, faces, color, **kw):          # convex piece: every face is turned outwards
        c = sum((Vector(v) for v in verts), Vector()) / len(verts); out = []
        for f in faces:
            p = [Vector(verts[i]) for i in f]; n = Vector()
            for i in range(len(p)): n += p[i].cross(p[(i + 1) % len(p)])
            out.append(list(f) if n.dot(sum(p, Vector()) / len(p) - c) > 0 else list(f)[::-1])
        self.raw(verts, out, bone, color, **kw)
    def loft(self, bone, rings, color, **kw):                  # rings of equally many points, closed at both ends
        n = len(rings[0]); v = [p for r in rings for p in r]
        f = [[i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j] for i in range(len(rings) - 1) for j in range(n)]
        self.solid(bone, v, f + [list(range(n)), list(range(len(v) - n, len(v)))], color, **kw)
    def ext(self, bone, outline, a, b, color, axis='y', **kw): # outline (x,z) drawn out along y, or (y,z) along x
        q = (lambda p, c: (p[0], c, p[1])) if axis == 'y' else (lambda p, c: (c, p[0], p[1]))
        self.loft(bone, [[q(p, a) for p in outline], [q(p, b) for p in outline]], color, **kw)
    def ring(self, bone, at, R, r, color, axis='z', n=8, seg=4, **kw):
        at = Vector(at); f = {'z': lambda a: (cos(a), sin(a), 0), 'y': lambda a: (cos(a), 0, sin(a)), 'x': lambda a: (0, cos(a), sin(a))}[axis]
        self.tube([at + Vector(f(2 * pi * i / n)) * R for i in range(n + 1)], r, color, bone, seg=seg, cap=False, **kw)
    def disc(self, bone, at, r, thick, color, axis='x', seg=10, **kw):
        d = {'x': Vector((1, 0, 0)), 'y': Vector((0, 1, 0)), 'z': Vector((0, 0, 1))}[axis] * (thick / 2); at = Vector(at); self.ends = seg
        Model.tube(self, [at - d, at + d], r, color, bone, seg=seg, **kw)


m = Lean('dredger', 'Dredger', height=3.4, side='rig', about='A barge under a balloon. It drops heavy scrap on whoever stands below.')
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('ship', (0, 0, 1.0), (0, 0, 1.3), 'root')
m.bone('bag', (0, .3, 1.25), (0, .3, 1.6), 'ship')
m.bone('bag_f', (0, -.9, 1.45), (0, -.9, 1.8), 'bag'); m.bone('bag_m', (0, .3, 1.35), (0, .3, 1.8), 'bag'); m.bone('bag_b', (0, 1.5, 1.7), (0, 1.5, 2.1), 'bag')
m.bone('tail', (0, 1.55, 2.4), (0, 2.1, 2.4), 'bag')
m.bone('lids', (0, -1.0, 2.75), (0, -1.0, 2.95), 'bag', hidden=True)
m.bones_lr('pod', (.70, .75, .95), (1.42, .75, .95), 'ship')
m.bones_lr('prop', (1.42, .28, 1.0), (1.42, .10, 1.0), 'pod')
m.bone('boom', (0, -1.70, 1.15), (0, -2.62, 1.95), 'ship')
m.bone('cable', (0, -2.62, 1.92), (0, -2.62, 1.5), 'boom')
m.bones_lr('claw', (.07, -2.62, 1.36), (.40, -2.62, .9), 'cable')
m.bone('bomb', (0, -2.62, .84), (0, -2.62, 1.1), 'cable')
m.bone('skip', (0, -1.42, 1.02), (0, -1.42, 1.4), 'ship'); m.bone('head', (0, -1.42, 1.45), (0, -1.42, 1.8), 'skip')
m.bones_lr('arm', (.19, -1.42, 1.40), (.17, -1.72, 1.32), 'skip')
m.bone('smoke', (.86, 1.55, 1.85), (.86, 1.55, 2.0), 'ship', hidden=True)
m.bone('smoke2', (0, .3, 2.2), (0, .3, 2.5), 'root', hidden=True)

# ---- balloon: rings of cells, each with its colour; soft along three bones
RY = [(-1.52, .16), (-1.36, .46), (-1.02, .77), (-.45, .98), (.32, 1.03), (.75, .97), (1.15, .83), (1.65, .57), (2.05, .30)]
SEG, CX, CZ, WX, WZ = 12, 0, 2.34, 1.16, .96
def skin(y, a, off=0.0):                 # a in degrees: 0 is its left side, 90 the top
    y = clamp(y, RY[0][0], RY[-1][0])
    for (y0, r0), (y1, r1) in zip(RY, RY[1:]):
        if y <= y1: r = lerp(r0, r1, (y - y0) / (y1 - y0)); break
    a = math.radians(a); return Vector((cos(a) * (WX * r + off), y, CZ + .10 * (y > 1) * (y - 1) + sin(a) * (WZ * r + off)))
def soft(y):
    if y < .3: k = smooth((y + .9) / 1.2); return {'bag_f': 1 - k, 'bag_m': k} if 0 < k < 1 else {'bag_f' if k <= 0 else 'bag_m': 1.0}
    k = smooth((y - .3) / 1.2); return {'bag_m': 1 - k, 'bag_b': k} if 0 < k < 1 else {'bag_m' if k <= 0 else 'bag_b': 1.0}
def cloth(cells, color, off=0.0, **kw):  # cells: (y0, y1, a0, a1)
    v, f, w = [], [], []
    for y0, y1, a0, a1 in cells:
        n = len(v); v += [skin(y0, a0, off), skin(y0, a1, off), skin(y1, a1, off), skin(y1, a0, off)]; f.append([n, n + 1, n + 2, n + 3][::-1]); w += [soft(y0)] * 2 + [soft(y1)] * 2
    m.raw(v, f, w, color, **kw)
bands = [CREAM, CREAM, ORANGE, TEAM, ORANGE, ORANGE, CREAM, ORANGE]
for c in (CREAM, ORANGE, TEAM):
    cloth([(RY[i][0], RY[i + 1][0], 30 * j, 30 * j + 30) for i in range(8) for j in range(SEG) if bands[i] == c], c, shade=.18)
m.disc('bag_f', (0, -1.54, CZ), .20, .10, BRASS, axis='y', seg=7, metal=True); m.disc('bag_b', (0, 2.06, CZ + .1), .34, .10, BRASS, axis='y', seg=8, metal=True)
def patch(y0, y1, a0, a1, color): cloth([(y0, (y0 + y1) / 2, a0, (a0 + a1) / 2), ((y0 + y1) / 2, y1, a0, (a0 + a1) / 2), (y0, (y0 + y1) / 2, (a0 + a1) / 2, a1), ((y0 + y1) / 2, y1, (a0 + a1) / 2, a1)], color, .035)
patch(.68, 1.10, 100, 138, HAZ); patch(-.92, -.56, 60, 92, RUST); patch(1.22, 1.58, 30, 75, RUST); patch(.36, .72, 45, 80, CREAM); patch(.72, 1.08, 10, 38, STEEL)
# net ropes over the balloon
for y in (-.45, .32):
    m.tube([skin(y, a, .03) for a in range(-30, 211, 40)], .045, DARK, 'bag_m', seg=4)
# painted eyes and grin
for s in (1, -1):
    e = skin(-1.08, 90 - s * 48, .0); q = Vector((s * .62, -.66, .50)).to_track_quat('Z', 'Y')
    for r, d, c in ((.35, .06, DARK), (.29, .11, '#fff6e0'), (.15, .15, BLACK)):
        o = e + q @ Vector((0, 0, 0 if c != BLACK else 0)) + (Vector((-s * .03, -.05, -.03)) if c == BLACK else Vector())
        m.lathe('bag_f', o, [(r, 0), (r * .92, d)], c, seg=10, rot=Pose(q))
    m.lathe('lids', e, [(.33, .02), (.27, .18)], ORANGE, seg=7, rot=Pose(q))
m.tube([skin(-1.36 + .16 * k * k, 270 + 66 * k, .035) for k in (-1.1, -.7, -.25, .25, .7, 1.1)], [.03, .06, .07, .07, .06, .03], DARK, 'bag_f', seg=4)
# tail: rudder and planes like a fish
m.ext('tail', [(1.35, 2.75), (1.75, 2.62), (2.62, 3.02), (2.55, 3.46), (2.12, 3.42)], -.06, .06, TEAM, axis='x')
m.ext('tail', [(1.55, 2.16), (2.30, 1.55), (2.55, 1.72), (2.05, 2.35)], -.06, .06, ORANGE, axis='x')
for s in (1, -1):
    o = [(.30, 1.38), (1.16, 1.95), (1.22, 2.45), (.80, 2.42), (.22, 2.08)]
    m.loft('tail', [[(s * x, y, 2.43) for x, y in o], [(s * x, y, 2.55) for x, y in o]], ORANGE)
    o = [(.86, 1.72), (1.19, 1.92), (1.25, 2.48), (.92, 2.46)]
    m.loft('tail', [[(s * x, y, 2.42) for x, y in o], [(s * x, y, 2.58) for x, y in o]], CREAM)

# ---- barge
def sec(y, wt, wb, zb, zt): return [(-wb, y, zb), (wb, y, zb), (wt, y, zt), (-wt, y, zt)]
m.loft('ship', [sec(-2.12, .50, .34, .66, .98), sec(-1.55, .70, .52, .20, .86), sec(-.7, .76, .60, 0, .82), sec(1.1, .76, .60, 0, .82), sec(1.80, .62, .46, .34, .92)], DARK, metal=True, shade=.2)
m.loft('ship', [sec(-2.22, .56, .54, .92, 1.16), sec(-1.55, .78, .75, .80, 1.05), sec(-.7, .84, .80, .74, 1.0), sec(1.1, .84, .80, .74, 1.0), sec(1.90, .68, .66, .86, 1.12)], ORANGE)
m.loft('ship', [sec(-2.10, .46, .46, 1.0, 1.19), sec(-1.55, .66, .66, .9, 1.08), sec(-.7, .72, .72, .9, 1.03), sec(1.1, .72, .72, .9, 1.03), sec(1.78, .56, .56, .9, 1.15)], WOOD)
for y in (-.95, -.10): m.ring('ship', (.86, y, .60), .20, .085, BLACK, axis='x', n=8, seg=4, mirror=True)          # tyres
for i, x in enumerate((-.36, -.12, .12, .36)): m.box('ship', (x, -2.20, 1.03), (.24, .10, .25), (HAZ, BLACK)[i % 2])
m.box('ship', (.79, .95, .42), (.10, .42, .34), RUST, mirror=True, metal=True)
for x, y in ((.70, -1.0), (.70, 1.1)): m.tube([(x, y, .95), (x * 1.02, y * .92, 1.40), (x * 1.05, y * .85, 1.98)], .045, DARK, ['ship', 'bag_f' if y < 0 else 'bag_b'], seg=3, mirror=True)
m.box('ship', (0, .1, 1.18), (.95, 1.5, .38), CREAM); m.box('ship', (.49, -.25, 1.2), (.04, .36, .2), LAMP, glow=2, mirror=True)     # cabin
m.tube([(.62, 1.45, 1.0), (.80, 1.52, 1.35), (.86, 1.55, 1.75)], [.10, .10, .13], DARK, 'ship', seg=6, metal=True); m.disc('ship', (.86, 1.55, 1.76), .17, .10, BRASS, axis='z', seg=6, metal=True)
m.box('ship', (-.22, 1.38, 1.18), (.42, .36, .36), RUST, rot=rz(25) * ry(12)); m.box('ship', (.18, 1.12, 1.2), (.34, .34, .30), STEEL, rot=rz(-20) * rx(20), metal=True); m.disc('ship', (.22, 1.50, 1.24), .22, .10, BRASS, axis='x', seg=6, metal=True)   # scrap in the stern
# engines
m.tube([(.70, .75, .92), (1.40, .75, 1.0)], .09, DARK, 'pod_l', seg=5, metal=True, mirror=True)
m.tube([(1.42, 1.18, 1.0), (1.42, 1.0, 1.0), (1.42, .55, 1.0), (1.42, .34, 1.0)], [.13, .25, .27, .18], CREAM, 'pod_l', seg=8, mirror=True)
m.disc('pod_l', (1.42, .72, 1.0), .295, .16, TEAM, axis='y', seg=8, mirror=True)
m.spike('prop_l', (1.42, .34, 1.0), (1.42, .06, 1.0), .15, BRASS, metal=True, mirror=True)
for a in (0, 120, 240):
    q = ry(a); m.box('prop_l', Vector((1.42, .24, 1.0)) + q.q @ Vector((0, 0, .36)), (.20, .06, .56), BRASS, rot=q * rz(22), metal=True, mirror=True)

# ---- crane, claw and the ball of scrap
m.tube([(.48, -1.72, 1.10), (.06, -2.66, 1.96)], .075, HAZ, 'boom', seg=4, mirror=True)
m.box('boom', (0, -2.22, 1.56), (.50, .10, .10), DARK); m.disc('boom', (0, -2.64, 1.96), .17, .20, DARK, axis='x', seg=8, metal=True)
m.tube([(0, -2.62, 1.92), (0, -2.62, 1.36)], .045, BLACK, 'cable', seg=4); m.box('cable', (0, -2.62, 1.38), (.26, .30, .18), HAZ)
for y in (-.18, .18): m.tube([(.07, -2.62 + y, 1.36), (.42, -2.62 + y * 1.4, 1.12), (.45, -2.62 + y * 1.4, .78), (.14, -2.62 + y, .48)], [.06, .085, .08, .035], STEEL, 'claw_l', seg=4, metal=True, mirror=True)
m.ball('bomb', (0, -2.62, .84), (.33, .35, .31), RUST, seg=7, rings=5, jitter=.05)
m.disc('bomb', (.02, -2.95, .88), .22, .08, STEEL, axis='y', seg=8, metal=True); m.disc('bomb', (.02, -3.0, .88), .09, .06, BLACK, axis='y', seg=5)
m.box('bomb', (-.16, -2.50, 1.06), (.26, .30, .16), CREAM, rot=rz(30) * ry(20)); m.box('bomb', (.08, -2.32, .74), (.12, .22, .42), BRASS, rot=rx(35), metal=True)
m.tube([(-.10, -2.62, .70), (-.36, -2.80, .50)], .06, DARK, 'bomb', seg=4, metal=True)

# ---- skipper
m.tube([(0, -1.42, 1.02), (0, -1.42, 1.22), (0, -1.42, 1.44)], [.19, .22, .15], DARK, 'skip', seg=7); m.tube([(0, -1.42, 1.41), (0, -1.42, 1.51)], [.19, .16], TEAM, 'skip', seg=7)
m.ball('head', (0, -1.43, 1.66), (.19, .19, .19), SKIN, seg=8, rings=5); m.ball('head', (0, -1.60, 1.57), (.15, .09, .10), CREAM, seg=5, rings=3)
m.lathe('head', (0, -1.42, 1.72), [(.20, 0), (.25, .10), (.21, .15)], CREAM, seg=8); m.box('head', (0, -1.62, 1.73), (.30, .16, .05), BLACK)
m.tube([(.19, -1.42, 1.40), (.25, -1.58, 1.24), (.16, -1.76, 1.32)], [.075, .07, .06], DARK, 'arm_l', seg=4, mirror=True); m.box('arm_l', (.16, -1.78, 1.34), (.12, .12, .13), SKIN, mirror=True)
m.ring('ship', (0, -1.86, 1.34), .17, .04, BRASS, axis='y', n=8); m.box('ship', (0, -1.88, 1.16), (.08, .08, .3), WOOD)
for b, p in (('smoke', (.86, 1.55, 1.95)), ('smoke2', (0, .3, 2.4))):
    k = 1 if b == 'smoke' else 2.4
    for i in range(2): m.ball(b, Vector(p) + Vector((.10 * cos(2.1 * i), .10 * sin(2.1 * i), .05 * i)) * k, .15 * k, ('#d8d2cc', '#b9b4b2')[i % 2], seg=5, rings=4)

# ---- clips
def base(t, fly=0.0):
    p = {'ship': move(0, 0, .06 + .06 * wave(t)) * rx(1.5 * wave(t, .2)), 'bag': rx(-1.5 * wave(t, .1)) * ry(1.5 * wave(t, .3)),
         'tail': rz((5 + 3 * fly) * wave(t)), 'cable': rx(5 * wave(t, .35)) * ry(5 * wave(t, .1)), 'bag_b': size(1 + .02 * wave(t)), 'bag_f': size(1 + .02 * wave(t, .5))}
    return p
def spin(t, n): return {'prop_l': ry(360 * n * t), 'prop_r': ry(-360 * n * t)}
def puff(t, n, back=.5):
    k = (t * n) % 1; return {'smoke': move(0, back * k, .75 * k) * size(1.5 * sin(pi * min(1, k * 1.02)) ** .7 if 0 < k < .98 else 0)}
def idle(t):
    look = track(t, (0, 0), (.2, 30), (.42, 30), (.6, -28), (.82, -28), (1, 0))
    return merge(base(t), spin(t, 3), puff(t, 2), {'head': rz(look), 'lids': size(1 if .50 < t < .56 or .62 < t < .66 else 0), 'arm_l': rx(6 * wave(t)), 'arm_r': rx(-6 * wave(t))})
def walk(t):
    p = base(t, 1); p['ship'] = move(0, 0, .06 + .07 * wave(t)) * rx(-6 + 1.5 * wave(t, .2)) * ry(2.5 * wave(t, .25)); p['bag'] = rx(3 - 1.5 * wave(t, .1))
    p['cable'] = rx(-20 + 6 * wave(t, .3)); return merge(p, spin(t, 5), puff(t, 2, 1.1), {'head': rx(5) * rz(6 * wave(t)), 'arm_l': rx(9 * wave(t)), 'arm_r': rx(-9 * wave(t))})
def attack(t):
    o = track(t, (0, 0), (.24, 0), (.32, 62), (.56, 62), (.68, 0), (1, 0)); d = track(t, (0, 0), (.2, 10), (.30, -20), (.42, -8), (.6, 0), (1, 0))
    up = track(t, (0, 0), (.22, -.05), (.36, .26), (.55, .10), (.75, -.03), (1, 0)); b = 0 if .345 < t < .70 else track(t, (0, 1), (.70, 0), (.84, 1.18), (.92, 1), (1, 1)) if t > .5 else 1
    return merge(idle(0), spin(t, 2), {'ship': move(0, 0, up) * rx(track(t, (0, 0), (.22, -7), (.40, 6), (.7, -1), (1, 0))), 'boom': rx(d), 'cable': rx(-d), 'claw_l': ry(-o), 'claw_r': ry(o),
        'bomb': move(0, 0, -5 * max(0, t - .27) if t < .5 else 0) * size(b), 'bag_m': size(1 + .05 * bump(t, .28, .38, .6)), 'tail': rz(8 * wave(t) * (1 - t)),
        'arm_r': rx(110 * bump(t, .10, .34, .7)), 'head': rx(-22 * bump(t, .2, .4, .8)), 'skip': move(0, 0, .10 * bump(t, .3, .42, .56))})
def death(t):
    f = ramp(t, .08, .62); s = track(t, (0, 1), (.08, 1.12), (.5, .42), (.7, .20), (1, .16)); w = lerp(1, 1.16, f)
    z = track(t, (0, 0), (.15, .35), (.5, .10), (.62, .22), (.75, 0), (1, 0))
    fizz = 9 * wave(t, 0, 5) * (1 - ramp(t, .4, .7))
    return merge(base(0), {'ship': move(.1 * f, 0, z + .04 * f) * rx(track(t, (0, 0), (.3, 11), (.5, -12), (.75, -3), (1, -3))) * ry(track(t, (0, 0), (.3, -8), (.7, 30), (.85, 24), (1, 26))),
        'bag': move(1.05 * f, .1 * f, -.42 * f) * ry(fizz * .5 + 12 * f) * rz(fizz + 20 * f),          # slides off and uncovers the barge
        'bag_f': size(w, 1.0, s * 1.25) * move(.1 * f, .1 * f, -.12 * f), 'bag_m': size(w * 1.08, 1, s), 'bag_b': size(w, 1, s * .9) * move(-.1 * f, 0, -.42 * f),
        'tail': move(.05, .1 * f, -1.15 * f) * rx(track(t, (0, 0), (.6, 20), (.8, -22), (1, -18))) * rz(16 * f), 'prop_l': ry(260 * smooth(t)), 'prop_r': ry(-300 * smooth(t)),
        'pod_l': ry(18 * ramp(t, .55, .7)), 'pod_r': ry(16 * ramp(t, .5, .66)), 'boom': rx(-22 * ramp(t, .4, .66)), 'cable': rx(24 * ramp(t, .4, .66)) * ry(20 * f),
        'claw_l': ry(-50 * ramp(t, .5, .65)), 'claw_r': ry(65 * ramp(t, .5, .65)), 'bomb': move(.25 * f, -.3 * f, -.02), 'skip': move(0, .1, 0) * rx(20 * f) * size(1), 'head': rx(-30 * f),
        'arm_l': rx(130 * bump(t, .05, .3, .8)), 'arm_r': rx(120 * bump(t, .1, .35, .85)), 'smoke2': move(0, 0, 1.3 * t) * size(1.5 * bump(t, .04, .3, .85))})
def spawn(t):
    s = track(t, (0, .16), (.12, .16), (.42, .7), (.62, 1.14), (.80, .95), (1, 1)); w = track(t, (0, .9), (.4, .8), (.62, 1.08), (1, 1)); z = track(t, (0, 0), (.45, 0), (.72, .28), (1, .06)); k = ramp(t, .2, .6)
    return merge(blend({}, {n: v for n, v in idle(0).items() if n not in m.hidden}, k), spin(t * t, 3), {'ship': move(0, 0, z) * rx(5 * bump(t, .4, .65, 1)), 'bag_f': size(w, 1, s), 'bag_m': size(w, 1, s), 'bag_b': size(w, 1, s) * move(0, 0, -.45 * (1 - clamp(s))),
        'tail': move(0, 0, -.9 * (1 - k)) * rx(-20 * (1 - k)), 'bomb': size(track(t, (0, 0), (.6, 0), (.8, 1.2), (1, 1))), 'claw_l': ry(-45 * (1 - ramp(t, .6, .8))), 'claw_r': ry(45 * (1 - ramp(t, .6, .8))),
        'arm_l': rx(120 * bump(t, .3, .6, .95)), 'arm_r': rx(120 * bump(t, .3, .6, .95))})
m.clip('idle', 3.0, idle); m.clip('walk', 2.0, walk, speed=2.0); m.clip('attack_a', 1.2, attack); m.clip('death', 1.6, death); m.clip('spawn', 1.2, spawn)
m.attack('attack_a', 'Scrap bomb', 'projectile', hit_at=.40, reach=2.5, radius=1.8, color='#c4552a', bone='bomb', at=(0, -2.62, .6), about='A ball of scrap falls and bursts on the ground.')
m.done()
