"""Slipway: two rolling side beams move apart, the slip folds down between them and the crane frame rises out of its sleeves."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

OR, CR, DK, LT, BR, HZ, BK, WARM = '#f07a2a', '#f3e3c0', '#3f4756', '#9aa7b5', '#d9a441', '#f5c62c', '#23262e', '#ffd27a'
HOT = '#ff7a1c'


class Lean(Model):
    def raw(self, verts, faces, weights, color, **kw):
        n = getattr(self, 'ends', 0); self.ends = 0
        if n:       # flat ends without a middle point
            b = len(verts) - 1 - n; faces = [list(range(n, 0, -1))] + faces[n:-n] + [list(range(b, b + n))]
            faces = [[i - 1 for i in f] for f in faces]; verts = verts[1:-1]; weights = weights if isinstance(weights, str) else weights[1:-1]
        super().raw(verts, faces, weights, color, **kw)
    def lathe(self, bone, at, profile, color, seg=12, **kw):
        self.ends = seg; super().lathe(bone, at, profile, color, seg=seg, **kw)
    def tube(self, path, radii, color, bones, seg=8, **kw):
        self.ends = seg if kw.get('cap', True) else 0; super().tube(path, radii, color, bones, seg=seg, **kw)
    def prism(self, bone, pts, off, color, **kw):
        """A flat outline (points in space) pushed along `off`."""
        pts = [Vector(p) for p in pts]; off = Vector(off); n = len(pts)
        nor = sum(((pts[i] - pts[0]).cross(pts[i + 1] - pts[0]) for i in range(1, n - 1)), Vector())
        if nor.dot(off) < 0: pts.reverse()
        self.raw(pts + [p + off for p in pts], [list(range(n))[::-1], list(range(n, 2 * n))] + [[i, (i + 1) % n, n + (i + 1) % n, n + i] for i in range(n)], bone, color, **kw)
    def box(self, bone, at, size3, color, rot=None, bevel=0, taper=1.0, **kw):
        if bevel: return super().box(bone, at, size3, color, rot=rot, bevel=bevel, taper=taper, **kw)
        q = rot.q if rot else Quaternion(); x, y, z = (s / 2 for s in size3); k = taper
        self.raw([Vector(at) + q @ Vector(p) for p in ((-x, -y, -z), (x, -y, -z), (x, y, -z), (-x, y, -z), (-x * k, -y * k, z), (x * k, -y * k, z), (x * k, y * k, z), (-x * k, y * k, z))],
                 [[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], bone, color, **kw)
    def beam(self, bone, a, b, w, color, h=None, **kw):
        """Square beam from a to b, w wide and h high."""
        a, b = Vector(a), Vector(b); d = (b - a).normalized(); s = d.cross(Vector((0, 0, 1)) if abs(d.z) < .95 else Vector((0, 1, 0))).normalized() * w / 2
        u = s.normalized().cross(d) * (h or w) / 2
        self.prism(bone, [a - s - u, a + s - u, a + s + u, a - s + u], b - a, color, **kw)
    def wheel(self, bone, at, r, w, hub=OR):
        self.lathe(bone, at, [(r * .82, -w / 2), (r, -w * .28), (r, w * .28), (r * .82, w / 2)], BK, seg=10, rot=ry(90))
        k = 1 if at[0] > 0 else -1
        self.box(bone, (at[0] + k * w * .5, at[1], at[2]), (.08, r * 1.15, r * .42), hub)
        self.box(bone, (at[0] + k * w * .5, at[1], at[2]), (.09, r * .42, r * 1.15), hub)


m = Lean('slip', 'Slipway', height=6.8, side='rig', about='Open heavy frame with a travelling crane: makes Piledrivers, Kettles and Old Bertha.')
m.bone('root', (0, 0, 0), (0, 0, .4))
SX, IN, R = 2.2, .98, .5            # side beams stand at +-SX, packed they come in by IN
WY = (-2.7, .3, 3.0); PY = (-2.15, .55, 3.2)
m.bones_lr('side', (SX, 0, .9), (SX, 0, 1.5), 'root')
for i, y in enumerate(WY): m.bones_lr(f'wheel{i}', (SX, y, R), (SX + .4, y, R), 'side')
m.bones_lr('floor', (1.80, 0, .92), (1.2, 0, .92), 'side')
m.bone('top', (0, 0, 3.0), (0, 0, 4.2), 'root')
m.bone('trolley', (0, -.8, 6.05), (0, -.8, 6.5), 'top')
m.bone('hook', (0, -.8, 5.7), (0, -.8, 5.0), 'trolley')
m.bone('cargo', (0, -.8, 4.0), (0, -.8, 3.4), 'hook', hidden=True)
m.bone('job', (0, -.5, .5), (0, -.5, 1.2), 'root')
m.bone('spark', (0, -.5, 1.6), (0, -.5, 2.0), 'root', hidden=True)
m.bone('smoke', (SX, 1.9, 3.2), (SX, 1.9, 3.6), 'side_l', hidden=True)
m.bone('exit', (0, -3.9, 0), (0, -3.9, .3), 'root')
m.bone('lamp', (-1.5, -2.35, 6.0), (-1.5, -2.6, 5.9), 'top')

M = dict(mirror=True)
for i, y in enumerate(WY):
    m.lathe(f'wheel{i}_l', (SX, y, R), [(R * .84, -.27), (R, -.17), (R, .17), (R * .84, .27)], BK, seg=10, rot=ry(90), **M)
    m.box(f'wheel{i}_l', (SX + .27, y, R), (.06, R, R), OR, **M); m.box(f'wheel{i}_l', (SX + .27, y, R), (.12, R * .3, R * 1.45), CR, **M)
# side beams, open at the wheels
m.box('side_l', (SX, .12, 1.12), (.82, 7.1, .34), DK, **M)
m.beam('side_l', (SX + .4, -3.42, 1.14), (SX + .4, 3.66, 1.14), .12, OR, .38, **M)
m.box('side_l', (SX, .12, 1.31), (.7, 7.0, .06), LT, **M)
for y in PY:                         # sleeves with struts
    m.box('side_l', (SX, y, 2.3), (.56, .56, 2.1), DK, color2='#59637a', **M)
    m.box('side_l', (SX, y, 3.36), (.68, .68, .22), HZ, **M)
for y, a, b in ((PY[0], 1, 1.0), (PY[1], -1, 1.0), (PY[1], 1, 1.0), (PY[2], -1, 1.0)):
    m.beam('side_l', (SX, y + a * b, 1.3), (SX, y + a * .2, 2.9), .2, OR, **M)
for y in (-1.2, 1.65): m.box('side_l', (SX + .46, y, 1.14), (.05, 1.7, .28), TEAM, **M)
# slip: two halves that fold up
def fl(x, y): return lerp(.10, .92, (y + 3.45) / 6.9)
m.prism('floor_l', [(1.80, -3.45, fl(0, -3.45)), (.02, -3.45, fl(0, -3.45)), (.02, 3.45, fl(0, 3.45)), (1.80, 3.45, fl(0, 3.45))], (0, 0, -.1), LT, shade=.05, **M)
m.prism('floor_l', [(1.16, -3.5, fl(0, -3.5) + .1), (.92, -3.5, fl(0, -3.5) + .1), (.92, 3.4, fl(0, 3.4) + .1), (1.16, 3.4, fl(0, 3.4) + .1)], (0, 0, -.14), HZ, **M)
for i in range(6):
    y = -2.9 + i * 1.16; m.prism('floor_l', [(1.7, y - .13, fl(0, y - .13) + .05), (.02, y - .13, fl(0, y - .13) + .05), (.02, y + .13, fl(0, y + .13) + .05), (1.7, y + .13, fl(0, y + .13) + .05)], (0, 0, -.06), DK, **M)
# control cab in front on the right, cable drum on the left, donkey engine behind it
m.box('side_r', (-SX, -3.02, 1.92), (.86, .86, 1.16), CR); m.box('side_r', (-SX, -3.02, 2.58), (1.0, 1.0, .18), OR, taper=.85)
m.box('side_r', (-SX, -3.46, 2.12), (.66, .05, .46), WARM, glow=2); m.box('side_r', (-SX + .43, -3.02, 2.12), (.05, .56, .46), WARM, glow=2)
m.lathe('side_l', (SX, -3.0, 1.8), [(.5, -.4), (.5, -.3), (.3, -.28), (.3, .28), (.5, .3), (.5, .4)], BR, seg=10, rot=ry(90), metal=True)
m.lathe('side_l', (SX, 1.9, 0), [(.36, 1.32), (.36, 2.1), (.2, 2.4), (.2, 2.95), (.28, 3.0), (.28, 3.14)], CR, seg=8); m.lathe('side_l', (SX, 1.9, 0), [(.39, 1.6), (.39, 1.85)], OR, seg=8)
m.box('side_r', (-SX, 1.85, 1.6), (.6, 1.3, .5), OR); m.box('side_r', (-SX, 1.85, 1.9), (.66, 1.36, .1), CR)
for i, (x, y, z, r) in enumerate(((0, 0, 3.4, .3), (.12, .1, 3.75, .24), (-.1, -.08, 4.0, .17))): m.ball('smoke', (SX + x, 1.9 + y, z), r, '#c9c2bd', seg=7, rings=5)
# ---- upper frame: posts slide in the sleeves; its width is drawn in when packed
for y in PY:
    m.beam('top', (SX, y, 3.05), (SX, y, 5.55), .38, OR, **M)
    m.box('top', (0, y, 5.86), (4.9, .42, .46), OR)
    m.beam('top', (SX, y, 4.7), (1.35, y, 5.7), .2, OR, **M)
m.beam('top', (SX, -2.75, 5.58), (SX, 3.5, 5.58), .4, CR, .3, **M)       # crane rails
for a, b in ((PY[0], PY[1]), (PY[2], PY[1])): m.beam('top', (SX, a, 3.75), (SX, b, 5.45), .15, DK, **M)
for x in (-1.6, -.8, 0, .8, 1.6): m.box('top', (x, PY[0] - .22, 5.86), (.4, .05, .47), HZ if x in (-1.6, 0, 1.6) else BK)
# tarp in the player's colour over the rear bay, with cream edges
E1, E2 = PY[1] + .22, PY[2] - .22
for i, (a, b) in enumerate(((-2.3, -1.15), (-1.15, 0), (0, 1.15), (1.15, 2.3))):
    za, zb = 6.12 + .34 * (1 - abs(a) / 2.3), 6.12 + .34 * (1 - abs(b) / 2.3)
    m.prism('lamp', [(a, E1 + .02, za), (b, E1 + .02, zb), (b, E2 + .4, zb), (a, E2 + .4, za)], (0, 0, .08), TEAM, shade=.06)      # the tarp rides on `lamp`, so that it can blow off
m.beam('lamp', (0, E1, 6.55), (0, E2 + .42, 6.55), .16, CR, .1)
for s in (1, -1): m.beam('lamp', (s * 1.15, E1, 6.41), (s * 1.15, E2 + .42, 6.41), .1, CR, .06)
m.prism('lamp', [(-1.0, E1 + .5, 6.29), (-.35, E1 + .42, 6.45), (-.3, E1 + 1.1, 6.46), (-.95, E1 + 1.2, 6.3)], (0, 0, .09), OR)
for y in (E1, E2 + .42):
    for s in (1, -1): m.beam('lamp', (s * 2.36, y, 6.14), (0, y, 6.5), .14, CR)
m.box('lamp', (-1.5, -2.46, 6.2), (.5, .24, .3), DK); m.box('lamp', (-1.5, -2.6, 6.18), (.4, .06, .22), WARM, glow=4)
m.box('lamp', (1.5, -2.46, 6.2), (.5, .24, .3), DK); m.box('lamp', (1.5, -2.6, 6.18), (.4, .06, .22), WARM, glow=4)
# ---- crane bridge
Y = -.8
for y in (Y - .34, Y + .34): m.box('trolley', (0, y, 6.24), (4.7, .22, .34), HZ)
for i in range(4): m.box('trolley', (-1.8 + i * 1.2, Y, 6.42), (.36, .9, .03), BK)
m.box('trolley', (SX, Y, 5.96), (.36, 1.3, .3), DK, **M)
m.box('trolley', (0, Y, 6.5), (.9, .96, .5), CR); m.box('trolley', (0, Y, 6.8), (.74, .8, .12), OR)
for x in (-.2, .2): m.beam('hook', (x, Y, 6.1), (x * .8, Y, 4.75), .08, BK)
m.box('hook', (0, Y, 4.66), (.56, .34, .3), HZ)
m.tube([(0, Y, 4.5), (0, Y, 4.28), (.17, Y, 4.12), (.0, Y, 3.98), (-.17, Y, 4.1)], [.08, .08, .08, .07, .04], LT, 'hook', seg=5, metal=True)
# what the crane carries: a boiler
m.lathe('cargo', (0, Y, 3.2), [(.5, -.8), (.62, -.7), (.62, .7), (.5, .8)], CR, seg=10, rot=rx(90))
for y in (-.45, .45): m.lathe('cargo', (0, Y + y, 3.2), [(.62, -.1), (.67, -.08), (.67, .08), (.62, .1)], OR, seg=10, rot=rx(90))
for y in (-.4, .4): m.beam('cargo', (0, Y + y, 3.8), (0, Y, 4.16), .08, BK)
# ---- the machine being made: tracks, ribs, engine
J = -.55
for s in (1, -1):
    m.prism('job', [(s * 1.35, J - 1.3, .95), (s * 1.35, J - 1.0, .5), (s * 1.35, J + 1.0, .62), (s * 1.35, J + 1.35, .98), (s * 1.35, J + 1.15, 1.26), (s * 1.35, J - 1.1, 1.26)], (-s * .46, 0, 0), BK)
    for y in (-.8, 0, .8): m.box('job', (s * 1.37, J + y, .9), (.06, .4, .4), BR)
m.box('job', (0, J, 1.06), (1.8, 2.2, .2), OR)
for y in (-.9, 0, .9):
    for s in (1, -1): m.beam('job', (s * .84, J + y, 1.1), (s * .78, J + y, 1.95), .13, LT)
for s in (1, -1): m.beam('job', (s * .8, J - .95, 1.95), (s * .8, J + .95, 1.95), .12, LT)
m.box('job', (0, J + .72, 1.45), (1.1, .7, .6), BR, taper=.8, metal=True)
# welding light
for i in range(6):
    a = i * pi / 3; m.spike('spark', (.0, J - .9, 1.7), (.75 * cos(a), J - .9 + .75 * sin(a), 1.75 + .35 * (i % 2)), .12, WARM, seg=3, glow=5)
m.ball('spark', (0, J - .9, 1.72), .2, '#fff2c0', seg=6, rings=4, glow=5)


def pack(t):
    k = lambda a, b: ramp(t, a, b)
    out, fl_, up, jb = k(.03, .3), k(.26, .5), k(.42, .8), k(.8, 1)
    return {'side_l': move(-IN * (1 - out)), 'side_r': move(IN * (1 - out)), 'floor_l': ry(87 * (1 - fl_)), 'floor_r': ry(-87 * (1 - fl_)),
            'top': size(lerp((SX - IN) / SX, 1, out), 1, 1) * move(0, 0, -1.98 * (1 - up)),
            'trolley': move(0, 1.3 * (1 - k(.7, .95))), 'hook': move(0, 0, .25 * (1 - jb)) * size(1, 1, lerp(.3, 1, k(.6, .85))), 'job': size(max(jb, .001))}
def puff(t, big): return {'smoke': size(max(big * sin(pi * t) ** .6, .001) if 0 < t < 1 else .001) * move(.12 * t, .1 * t, -.3 + .6 * t)}
def idle(t):
    return merge(pack(1), {'hook': rx(2.5 * wave(t)) * ry(2 * wave(t, .25)), 'trolley': move(0, .12 * wave(t))}, puff(t % 1, .7))
def work(t):
    # forward for a boiler, up, back over the machine, down, weld
    y = track(t, (0, 0), (.14, -1.0), (.34, -1.0), (.54, .25), (.86, .25), (1, 0)); z = track(t, (.1, 0), (.2, -.85), (.26, -.85), (.38, .55), (.54, .55), (.66, -.75), (.72, -.75), (.86, 0))
    c = ramp(t, .16, .23) * (1 - ramp(t, .72, .79)); s = max(0, sin(t * 90)) * .7 + .5 if .7 < t < .97 else (max(0, sin(t * 90)) * .5 + .3 if .02 < t < .14 else 0)
    ln = (4.8 - z) / 4.8
    return merge(pack(1), {'trolley': move(0, y), 'hook': move(0, 0, z) * rx(5 * wave(t, 0, 2) * bump(t, .3, .5, .7)), 'cargo': size(max(c, .001)),
                           'spark': size(max(s, .001)) * rz(400 * t), 'job': move(0, 0, -.04 * bump(t, .64, .68, .74))}, puff((t * 3) % 1, 1.2))
def drop(p, bone, mid, target, rot, k, arc=.5):
    """A part breaks off: at k = 1 its rest point `mid` lies at `target` (model space) and it is turned by `rot`."""
    h, _, par = m.bones[bone]; h = Vector(h); a = p.get(bone, Pose()); d = m.deltas(p, par)[par]; q = d.to_quaternion().inverted() @ rot.q
    to = d.inverted() @ Vector(target) - h - q @ Vector([x * s for x, s in zip(Vector(mid) - h, a.s)])
    p[bone] = Pose(a.q.slerp(q, k), a.loc.lerp(to, k) + Vector((0, 0, arc * 4 * k * (1 - k))), a.s)
    return p
def death(t):
    f = ramp(t, .08, .62) ** 1.4; g = ramp(t, .3, .85); b = bump(t, .6, .7, .85)
    p = merge(pack(1), {'side_l': ry(13 * g) * move(.1 * g, 0, -.3 * g), 'side_r': ry(-24 * g) * rz(-9 * g) * move(-.15 * g, 0, -.05 * g),
        'top': move(.35 * g, -.3 * g, -3.0 * f + .12 * b) * ry(24 * f) * rx(-9 * g) * rz(15 * g), 'trolley': move(0, -.9 * f, 0) * rz(12 * g), 'hook': size(1, 1, lerp(1, .4, f)),
        'job': size(1, 1, lerp(1, .6, g)) * ry(6 * g), 'wheel0_l': ry(16 * g) * move(.15 * g), 'wheel2_r': ry(-20 * g) * move(-.15 * g), 'spark': size(max(1.6 * bump(t, .4, .5, .7), .001))}, puff(clamp(t * 1.02), 2.2))
    return drop(p, 'lamp', (0, 2.0, 6.3), (-1.5, .9, 2.3), rz(32) * ry(-28) * rx(12), ramp(t, .2, .85), .8)
def walk(t):
    w = {f'wheel{i}{s}': rx(-360 * t) for i in range(3) for s in ('_l', '_r')}
    return merge(pack(0), w, {'top': move(0, 0, .02 * wave(t, 0, 2)) * ry(.5 * wave(t)), 'hook': rx(3 * wave(t))})

m.clip('idle', 3.0, idle)
m.clip('work', 4.0, work)
m.clip('build', 3.0, pack)
m.clip('walk', 1.8, walk, speed=2 * pi * R / 1.8)
m.clip('death', 1.5, death)
m.done()
