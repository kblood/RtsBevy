"""Foundry: a furnace wagon. The decks fold down, chimneys rise, a ladle pours glowing metal from the furnace into moulds."""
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
        self.box(bone, (at[0] + k * w * .5, at[1], at[2]), (.06, r * 1.0, r * 1.0), hub)
        self.box(bone, (at[0] + k * w * .5, at[1], at[2]), (.12, r * .3, r * 1.45), CR)


m = Lean('foundry', 'Foundry', height=6.4, side='rig', about='Furnace wagon with a ladle: improves weapons and plates.')
m.bone('root', (0, 0, 0), (0, 0, .4))
AX = (-1.65, .1, 1.75); R = .48
for i, y in enumerate(AX): m.bone(f'axle{i}', (0, y, R), (.4, y, R), 'root')
m.bone('legs', (0, 0, 1.0), (0, 0, .7), 'root')
m.bone('body', (0, 0, .9), (0, 0, 1.4), 'root')
m.bone('heat', (0, .95, 2.4), (0, .95, 2.8), 'body')
m.bone('lid', (0, 1.75, 3.75), (0, 1.0, 3.8), 'body')
m.bone('stack', (-.85, 2.05, 2.0), (-.85, 2.05, 3.0), 'body')
m.bone('stack2', (-.85, 2.05, 4.6), (-.85, 2.05, 5.6), 'stack')
m.bone('smoke', (-.85, 2.05, 6.3), (-.85, 2.05, 6.7), 'stack2', hidden=True)
m.bone('deck_l', (1.3, 0, 1.04), (2.0, 0, 1.04), 'body')
m.bone('deck_r', (-1.3, 0, 1.04), (-2.0, 0, 1.04), 'body')
m.bone('awn', (-1.18, .9, 2.95), (-2.0, .9, 2.7), 'body')
m.bone('hammer', (-1.55, -.25, 1.72), (-1.95, -.8, 1.8), 'deck_r')
m.bone('jib', (1.08, -.45, 1.1), (1.08, -.45, 3.0), 'body')
m.bone('ladle', (2.08, -.45, 2.62), (2.08, -.45, 2.2), 'jib')
m.bone('stream', (2.08, -.80, 2.22), (2.08, -.8, 1.3), 'jib', hidden=True)
m.bone('exit', (0, -2.9, 0), (0, -2.9, .3), 'root')
m.bone('lamp', (-.65, -2.4, 2.5), (-.65, -2.6, 2.5), 'body')

# ---- wheels, legs, chassis
for i, y in enumerate(AX):
    for s in (1, -1): m.wheel(f'axle{i}', (s * 1.08, y, R), R, .36)
    m.beam(f'axle{i}', (-1, y, R), (1, y, R), .14, DK)
for x in (-1, 1):
    for y in (-1.9, 1.9):
        m.beam('legs', (x * 2.4, y, .95), (x * 2.4, y, .06), .18, LT); m.box('legs', (x * 2.4, y, .06), (.5, .5, .12), HZ)
m.box('body', (0, 0, .78), (1.6, 4.7, .34), DK)
m.box('body', (0, 0, 1.03), (2.56, 5.0, .14), LT)
for x in (-1.3, 1.3): m.beam('body', (x, -2.5, 1.03), (x, 2.5, 1.03), .1, OR, .2)
m.box('body', (0, -2.52, .92), (2.5, .16, .34), HZ)
for x in (-.9, -.3, .3, .9): m.box('body', (x, -2.61, .92), (.26, .04, .35), BK)
# cab, on one side in front
m.box('body', (-.68, -1.85, 1.62), (1.16, 1.1, 1.06), CR)
m.box('body', (-.68, -1.85, 2.24), (1.3, 1.26, .18), TEAM, taper=.86); m.box('body', (-.68, -1.72, 2.35), (.5, .8, .06), CR)
m.box('body', (-.68, -2.41, 1.86), (.92, .05, .42), WARM, glow=2)
m.box('body', (-1.27, -1.85, 1.86), (.05, .7, .42), DK)
m.box('body', (-.68, -2.43, 1.3), (.7, .08, .2), DK)
m.ball('body', (-.68, -2.3, 2.42), .13, WARM, seg=6, rings=4, glow=4)
# coke bunker beside it
m.box('body', (.66, -2.0, 1.28), (1.1, .84, .36), OR)
m.ball('body', (.66, -2.0, 1.42), (.46, .34, .2), BK, seg=7, rings=4, jitter=.05)
# ---- furnace
F = (0, .95, 0)
m.lathe('body', F, [(1.02, 1.08), (1.24, 1.5), (1.28, 2.1), (1.2, 2.6)], DK, seg=14, color2='#59637a')
m.lathe('body', F, [(1.2, 2.6), (.94, 3.2), (.78, 3.5), (.9, 3.56), (.9, 3.74), (.7, 3.74), (.62, 3.45)], OR, seg=14)
for z, r in ((1.42, 1.3), (2.5, 1.32)): m.lathe('body', F, [(r - .08, z - .1), (r, z - .08), (r, z + .08), (r - .08, z + .1)], BR, seg=14, metal=True)
m.lathe('body', F, [(.66, 3.46), (.69, 3.5)], BK, seg=10)
m.lathe('body', F, [(1.29, 1.76), (1.315, 1.8), (1.31, 2.2), (1.27, 2.26)], TEAM, seg=14)
m.lathe('heat', F, [(.70, 3.5), (.72, 3.68)], HOT, seg=10, glow=4)
# mouth with an arch
def arch(y, w, h, z0): return [(-w, y, z0), (w, y, z0), (w, y, z0 + h * .6), (w * .6, y, z0 + h), (-w * .6, y, z0 + h), (-w, y, z0 + h * .6)]
m.prism('body', arch(-.1, .66, 1.16, 1.12), (0, -.42, 0), BR, metal=True)
m.prism('heat', arch(-.5, .46, .86, 1.24), (0, -.06, 0), HOT, glow=4)
# spout on the ladle's side
m.prism('body', [(.95, .28, 2.0), (1.0, .72, 2.0), (1.62, .42, 1.86), (1.54, .16, 1.86)], (0, 0, .22), LT)
m.prism('heat', [(.95, .36, 2.16), (1.0, .64, 2.16), (1.6, .37, 2.05), (1.56, .22, 2.05)], (0, 0, .06), HOT, glow=3)
# lid
m.lathe('lid', (0, .95, 0), [(.98, 3.76), (.96, 3.9), (.5, 4.12), (.16, 4.2), (.16, 4.36)], LT, seg=12, metal=True)
m.beam('lid', (0, 1.0, 3.98), (0, 1.86, 3.76), .16, DK)
# ---- chimneys: pipes in pipes
for x, r in ((-.85, .42), (.85, .40)):
    m.lathe('body', (x, 2.05, 0), [(r + .06, 1.08), (r, 1.3), (r, 3.0), (r + .06, 3.02), (r + .06, 3.2)], DK, seg=10)
m.lathe('stack', (-.85, 2.05, 0), [(.33, 2.75), (.33, 4.72), (.39, 4.74), (.39, 4.9)], CR, seg=10)
m.lathe('stack2', (-.85, 2.05, 0), [(.25, 4.35), (.25, 5.9)], OR, seg=9)
m.lathe('stack2', (-.85, 2.05, 0), [(.32, 5.86), (.40, 6.2), (.28, 6.2), (.2, 6.05)], BK, seg=9)
m.lathe('stack2', (-.85, 2.05, 0), [(.27, 5.4), (.27, 5.62)], HZ, seg=9)
m.lathe('stack', (.85, 2.05, 0), [(.31, 2.75), (.31, 4.0), (.42, 4.3), (.3, 4.3), (.22, 4.15)], CR, seg=10)
m.lathe('stack', (.85, 2.05, 0), [(.33, 3.45), (.33, 3.8)], OR, seg=10)
for i, (x, y, z, r) in enumerate(((0, 0, 6.5, .34), (.22, .1, 6.92, .28), (-.12, -.1, 7.25, .2))): m.ball('smoke', (-.85 + x, 2.05 + y, z), r, '#c9c2bd', seg=7, rings=5)
# ---- left deck: moulds with glowing bars, a pile of ingots
m.box('deck_l', (1.98, 0, 1.04), (1.3, 4.8, .12), LT); m.beam('deck_l', (2.62, -2.42, 1.06), (2.62, 2.42, 1.06), .1, OR, .2)
m.box('deck_l', (2.0, -1.55, 1.2), (1.06, 1.36, .22), DK)
for i in range(3): m.box('deck_l', (2.0, -1.98 + i * .43, 1.32), (.8, .25, .06), HOT, glow=3)
for i in range(3): m.box('deck_l', (1.72 + i * .3, 1.55, 1.21), (.22, .9, .22), BR, taper=.8, metal=True)
for i in range(2): m.box('deck_l', (1.87 + i * .3, 1.55, 1.43), (.22, .9, .22), BR, taper=.8, metal=True)
for s, d in ((1, 'deck_l'), (-1, 'deck_r')): m.box(d, (s * 1.95, .1, .97), (.8, 3.4, .06), TEAM)
# quench tub on the empty corner
m.lathe('deck_r', (-2.2, -1.95, 0), [(.3, 1.08), (.36, 1.55), (.28, 1.55), (.27, 1.46)], BR, seg=9, metal=True)
# ---- right deck: anvil and hammer in front, tarp behind
m.box('deck_r', (-1.98, 0, 1.04), (1.3, 4.8, .12), LT); m.beam('deck_r', (-2.62, -2.42, 1.06), (-2.62, 2.42, 1.06), .1, OR, .2)
m.box('deck_r', (-2.05, -.95, 1.2), (.5, .5, .24), DK, taper=.7); m.box('deck_r', (-2.05, -.95, 1.42), (.44, .86, .22), LT, metal=True)
m.box('deck_r', (-2.05, -1.0, 1.56), (.2, .46, .08), HOT, glow=3)
m.box('deck_r', (-1.55, -.25, 1.4), (.36, .3, .7), OR)
m.beam('hammer', (-1.5, -.17, 1.82), (-2.05, -.98, 1.92), .16, CR); m.box('hammer', (-2.05, -.98, 1.86), (.4, .4, .46), DK)
m.box('deck_r', (-2.1, 1.0, 1.34), (.8, 1.9, .5), CR); m.box('deck_r', (-2.1, 1.0, 1.62), (.9, 2.0, .08), DK)
# awning in the player's colour, three bays with cream between
for i in range(3):
    y0 = -.12 + i * .82; mid = y0 + .39
    for a, b, za, zb in ((y0, mid, 0, .1), (mid, y0 + .78, .1, 0)):
        m.prism('awn', [(-1.15, a, 2.92 + za), (-1.15, b, 2.92 + zb), (-2.68, b, 2.42 + zb), (-2.68, a, 2.42 + za)], (0, 0, .08), TEAM)
for y in (-.14, .68, 1.5, 2.3): m.beam('awn', (-1.12, y, 2.93), (-2.7, y, 2.42), .09, CR)
for y in (.1, 2.1): m.beam('awn', (-1.15, y, 2.1), (-2.3, y, 2.5), .09, DK)
# ---- jib and ladle
m.lathe('jib', (1.08, -.45, 0), [(.24, 1.08), (.17, 1.3), (.17, 3.1)], OR, seg=8)
m.beam('jib', (.7, -.45, 3.16), (2.24, -.45, 3.16), .22, OR, .24); m.beam('jib', (1.12, -.45, 2.3), (1.8, -.45, 3.1), .13, OR)
m.box('jib', (.72, -.45, 3.1), (.34, .42, .42), HZ)
m.beam('jib', (2.08, -.45, 3.1), (2.08, -.45, 2.62), .09, BK)
L = (2.08, -.45, 0)
m.lathe('ladle', L, [(.3, 1.66), (.44, 1.78), (.52, 2.3), (.44, 2.3), (.38, 2.14)], DK, seg=10, color2=LT)
m.lathe('ladle', L, [(.44, 2.12), (.44, 2.24)], HOT, seg=9, glow=4)
m.lathe('ladle', L, [(.51, 1.96), (.53, 1.98), (.54, 2.1), (.5, 2.12)], BR, seg=10, metal=True)
for s in (1, -1): m.beam('ladle', (2.08 + s * .53, -.45, 2.05), (2.08 + s * .08, -.45, 2.64), .09, BK)
m.tube([(2.08, -.8, 2.24), (2.08, -.9, 1.9), (2.08, -.92, 1.3)], [.07, .1, .13], HOT, 'stream', seg=6, glow=5)
m.ball('stream', (2.08, -.92, 1.34), (.34, .3, .1), WARM, seg=7, rings=4, glow=5)


def pack(t):
    """0 packed on its wheels, 1 unfolded."""
    k = lambda a, b: ramp(t, a, b)
    legs, dl, dr, st, st2, aw, jb = k(.12, .3), k(.02, .24), k(.08, .30), k(.28, .58), k(.42, .74), k(.5, .74), k(.6, .92)
    over = lambda x, a=8: a * sin(pi * clamp(x)) * clamp(x)
    p = {'body': move(0, 0, .10 * k(.2, .34)), 'legs': size(lerp(.4, 1, k(.02, .18)), lerp(.55, 1, k(.02, .18)), lerp(.22, 1, legs)),
         'deck_l': ry(-88 * (1 - dl)), 'deck_r': ry(88 * (1 - dr)), 'stack': move(0, 0, -1.55 * (1 - st)), 'stack2': move(0, 0, -1.42 * (1 - st2)),
         'awn': ry(-86 * (1 - aw)) * size(1, 1, lerp(.7, 1, aw)), 'jib': rz(-122 * (1 - jb)) * move(0, 0, -.25 * (1 - jb)),
         'hammer': rz(-20 * (1 - dr)), 'lid': rx(34 * k(.84, 1))}
    return p
def puff(t, big):     # one puff that rises and thins out
    t %= 1.0
    return {'smoke': size(max(big * sin(pi * t) ** .6, .001) if 0 < t < 1 else .001) * move(.25 * t, .15 * t, -.35 + .6 * t)}
def idle(t):
    return merge(pack(1), {'lid': rx(2.5 * wave(t)), 'heat': size(1 + .012 * wave(t, 0, 2), 1 + .012 * wave(t, 0, 2), 1), 'ladle': rx(2.5 * wave(t)),
                           'jib': rz(3 * wave(t)), 'awn': ry(1.5 * wave(t))}, puff(t, .8))
def work(t):
    # the ladle fills at the spout, swings over the moulds, tips, swings back
    turn = track(t, (0, 0), (.14, 34), (.34, 34), (.56, -34), (.80, -34), (1, 0)); tip = track(t, (.52, 0), (.62, 58), (.76, 58), (.86, 0))
    pour = bump(t, .56, .66, .80); beat = lambda a: bump(t, a, a + .10, a + .14)
    ham = -sum(beat(a) for a in (.02, .27, .52, .77))
    shake = .02 * wave(t, 0, 8)
    return merge(pack(1), {'jib': rz(turn), 'ladle': rx(-tip * 1.0) * rx(4 * wave(t, .1, 2)), 'stream': size(1, 1, pour) if pour > .02 else size(.001),
                           'hammer': rz(0) * rx(-30 * ham) * move(0, 0, 0), 'lid': rx(16 + 10 * wave(t, .25, 4)), 'body': move(0, 0, shake),
                           'heat': size(1.03 + .03 * wave(t, 0, 4), 1.03 + .03 * wave(t, 0, 4), 1 + .02 * wave(t, .3, 4))}, puff((t * 2) % 1, 1.25))
def land(p, bone, target, rot, k, arc=0.0):
    """Throws a part: at k = 1 the head of its bone lies at `target` (model space), turned by `rot`; it starts from the pose it has."""
    h, _, par = m.bones[bone]; a = p.get(bone, Pose()); to = m.deltas(p, par)[par].inverted() @ Vector(target) - h
    p[bone] = Pose(a.q.slerp(rot.q, k), a.loc.lerp(to, k) + Vector((0, 0, arc * 4 * k * (1 - k))), a.s)
    return p
def death(t):
    f = ramp(t, .05, .6); g = ramp(t, .3, .85); b = bump(t, .55, .65, .8)
    p = merge(pack(1), {'body': move(0, 0, -.62 * g + .06 * b) * ry(-7 * g) * rx(4 * g), 'legs': size(1.05, 1, lerp(1, .3, g)) * move(0, 0, -.45 * g),
        'axle0': move(.1 * g, -.1 * g, 0) * rz(16 * g), 'axle2': rz(-12 * g), 'stack': move(0, 0, -.7 * g) * ry(-14 * f),
        'heat': size(lerp(1, .5, g)),
        'deck_l': ry(17 * g), 'deck_r': ry(-6 * g), 'awn': ry(14 * g) * rx(7 * g) * move(0, 0, -1.0 * g), 'jib': rz(-24 * f) * ry(38 * g) * move(0, 0, -.2 * g), 'ladle': rx(-75 * g) * ry(-30 * g),
        'hammer': rx(-20 * g)}, puff(min(t * 1.02, 1), 2.0))
    land(p, 'lid', (2.25, 1.55, .78), rz(-20) * ry(16), ramp(t, .06, .7), .9)
    return land(p, 'stack2', (-2.0, 1.55, 1.62), rx(-97) * rz(14), ramp(t, .2, .8) ** 1.3, .15)
def walk(t):
    return merge(pack(0), {f'axle{i}': rx(-360 * t) for i in range(3)}, {'body': move(0, 0, .025 * wave(t, 0, 2)) * rx(.5 * wave(t, .2)) * ry(.8 * wave(t))})

m.clip('idle', 3.0, idle)
m.clip('work', 3.2, work)
m.clip('build', 3.0, pack)
m.clip('walk', 1.6, walk, speed=2 * pi * R / 1.6)
m.clip('death', 1.5, death)
m.done()
