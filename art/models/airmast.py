"""Air Mast: a wagon that folds out a round landing pad and raises a mast with a small airship on its nose."""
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


m = Lean('airmast', 'Air Mast', height=7.0, side='rig', about='Landing pad with a mooring mast: makes Gulls and Dredgers.')
m.bone('root', (0, 0, 0), (0, 0, .4))
AX = (-1.6, .1, 1.7); R = .46; Z = 1.36          # Z: top of the pad
for i, y in enumerate(AX): m.bone(f'axle{i}', (0, y, R), (.4, y, R), 'root')
m.bone('legs', (0, 0, 1.0), (0, 0, .7), 'root')
m.bone('body', (0, 0, .9), (0, 0, 1.4), 'root')
m.bone('wing_l', (1.0, -.4, 1.28), (2.0, -.4, 1.28), 'body')
m.bone('wing_r', (-1.0, -.4, 1.28), (-2.0, -.4, 1.28), 'body')
m.bone('ramp', (0, -2.4, 1.05), (0, -2.7, .4), 'body')
MX, MY = .55, 1.95
m.bone('mast', (MX, MY, 1.6), (MX, MY, 3.0), 'body')
m.bone('mast2', (MX, MY, 4.0), (MX, MY, 5.6), 'mast')
m.bone('arm', (MX, MY, 6.0), (MX, MY, 6.5), 'mast2')
m.bone('blimp', (MX - .55, MY, 6.0), (MX - 1.6, MY, 6.0), 'arm')
m.bone('prop', (MX - 3.02, MY, 6.0), (MX - 3.2, MY, 6.0), 'blimp')
m.bone('sock', (2.05, -2.05, 1.4), (2.05, -2.05, 2.9), 'wing_l')
m.bone('lights', (0, -.4, Z), (0, -.4, 1.6), 'body')
m.bone('pump', (-1.5, 1.95, 1.9), (-1.5, 1.95, 2.3), 'wing_r')
m.bone('kit', (0, -.4, 1.42), (0, -.4, 2.4), 'body', hidden=True)
m.bone('exit', (0, -2.9, 0), (0, -2.9, .3), 'root')
m.bone('lamp', (MX, MY, 6.8), (MX, MY, 7.0), 'arm')

for i, y in enumerate(AX):
    for s in (1, -1): m.wheel(f'axle{i}', (s * .96, y, R), R, .34)
    m.beam(f'axle{i}', (-.9, y, R), (.9, y, R), .14, DK)
for x in (-1, 1):
    for y in (-1, 1):
        m.beam('legs', (x * 1.42, y * 1.4 - .4, 1.2), (x * 1.95, y * 1.9 - .4, .06), .2, LT); m.box('legs', (x * 1.95, y * 1.9 - .4, .06), (.5, .5, .12), HZ)
m.box('body', (0, 0, .76), (1.4, 4.7, .34), DK)
m.box('body', (0, .05, 1.03), (2.0, 4.8, .2), OR)
# ---- the pad: a middle strip and two wings, painted with rings
C = (0, -.4); RAD = 2.2; N = 16
def ring_cut(r0, r1, lo, hi, z0, h, bone, color, a0=0, a1=2 * pi, n=N, **kw):
    """The part of a ring (or disc, r0 = 0) with x between lo and hi, as separate pieces."""
    for i in range(n):
        a, b = a0 + (a1 - a0) * i / n, a0 + (a1 - a0) * (i + 1) / n
        poly = [(r1 * cos(a), r1 * sin(a)), (r1 * cos(b), r1 * sin(b)), (r0 * cos(b), r0 * sin(b)), (r0 * cos(a), r0 * sin(a))]
        for lim, sg in ((lo, 1), (hi, -1)):
            out = []
            for p, q in zip(poly, poly[1:] + poly[:1]):
                ip, iq = sg * (p[0] - lim) >= -1e-9, sg * (q[0] - lim) >= -1e-9
                if ip: out.append(p)
                if ip != iq: k = (lim - p[0]) / (q[0] - p[0]); out.append((lim, lerp(p[1], q[1], k)))
            poly = out
            if not poly: break
        clean = []
        for p in poly:
            if not clean or (Vector(p) - Vector(clean[-1])).length > .03: clean.append(p)
        if len(clean) > 1 and (Vector(clean[0]) - Vector(clean[-1])).length < .03: clean.pop()
        if len(clean) > 2: m.prism(bone, [(C[0] + p[0], C[1] + p[1], z0) for p in clean], (0, 0, h), color, **kw)
def pad(bone, lo, hi):
    pts = [(RAD * cos(2 * pi * i / N), RAD * sin(2 * pi * i / N)) for i in range(N)]
    out = []
    for p, q in zip(pts, pts[1:] + pts[:1]):
        inn = lambda s: lo - 1e-9 <= s[0] <= hi + 1e-9
        cuts = sorted((lim - p[0]) / (q[0] - p[0]) for lim in (lo, hi) if (p[0] - lim) * (q[0] - lim) < -1e-9)
        if inn(p): out.append(p)
        for k in cuts: out.append((lerp(p[0], q[0], k), lerp(p[1], q[1], k)))
    m.prism(bone, [(C[0] + x, C[1] + y, Z - .2) for x, y in out], (0, 0, .2), LT, shade=.05)
    if hi > 1.5: m.wingpts = out
for bone, lo, hi in (('body', -1.0, 1.0), ('wing_l', 1.0, 3), ('wing_r', -3, -1.0)):
    pad(bone, lo, hi)
    ring_cut(1.9, 2.24, lo, hi, Z - .24, .3, bone, OR)
    ring_cut(1.05, 1.5, lo, hi, Z, .04, bone, TEAM, n=12)
for s, w in ((1, 'wing_l'), (-1, 'wing_r')): m.box(w, (s * 1.5, -.4, Z - .22), (.62, 2.5, .06), TEAM)
m.lathe('body', (0, -.4, 0), [(.68, Z), (.68, Z + .05)], CR, seg=12)
for a in (45, 135, 225, 315): m.box('lights', (2.06 * cos(math.radians(a)), -.4 + 2.06 * sin(math.radians(a)), Z + .14), (.2, .2, .16), WARM, glow=3)
m.box('lights', (0, -2.44, Z + .14), (.24, .2, .16), WARM, glow=3)
m.prism('ramp', [(-.7, -2.35, 1.02), (.7, -2.35, 1.02), (.7, -2.72, .06), (-.7, -2.72, .06)], (0, -.12, 0), DK)
for i in range(3): m.box('ramp', (0, -2.53 - .105 * i, .86 - .28 * i), (1.3, .14, .08), HZ)
# ---- cabin at the foot of the mast
m.box('body', (-.45, 2.0, 1.68), (.86, .76, 1.06), CR); m.box('body', (-.45, 2.0, 2.28), (1.0, .9, .16), TEAM, taper=.85)
m.box('body', (-.45, 1.61, 1.86), (.6, .04, .4), WARM, glow=2)
# mast: lattice below, tube above
m.box('body', (MX, MY, 1.36), (.9, .86, .5), DK)
P = [(-1, -1), (1, -1), (1, 1), (-1, 1)]
for i, (a, b) in enumerate(P):
    m.beam('mast', (MX + a * .33, MY + b * .33, 1.5), (MX + a * .24, MY + b * .24, 4.1), .13, OR)
    c, d = P[(i + 1) % 4]
    for j in range(3):
        z0, z1 = 1.65 + j * .8, 2.4 + j * .8; w0, w1 = .33 - .028 * j, .33 - .028 * (j + 1)
        if (i + j) % 2: a, b, c, d = c, d, a, b
        m.beam('mast', (MX + a * w0, MY + b * w0, z0), (MX + c * w1, MY + d * w1, z1), .08, CR)
m.box('mast', (MX, MY, 4.12), (.66, .66, .16), DK)
m.lathe('mast2', (MX, MY, 0), [(.2, 2.9), (.17, 5.7)], CR, seg=8)
for z in (4.6, 5.2): m.lathe('mast2', (MX, MY, 0), [(.21, z), (.2, z + .24)], OR, seg=8)
m.lathe('mast2', (MX, MY, 0), [(.3, 5.66), (.42, 5.72), (.42, 5.8), (.3, 5.86)], DK, seg=8)
m.lathe('arm', (MX, MY, 0), [(.2, 5.84), (.24, 6.1), (.1, 6.3), (.07, 6.62)], BR, seg=8, metal=True)
m.lathe('arm', (MX, MY, 0), [(.1, 6.6), (.16, 6.7), (.1, 6.86)], '#ff3a1c', seg=6, glow=4)
m.spike('arm', (MX - .15, MY, 6.0), (MX - .62, MY, 6.0), .24, BR, seg=6, metal=True)
# little airship on the cone, striped
B = [(0, .06), (.22, .32), (.7, .52), (1.2, .54), (1.7, .42), (2.2, .2), (2.4, .1)]
for i, ((a, r), (b, s)) in enumerate(zip(B, B[1:])):
    m.tube([(MX - .55 - a, MY, 6.0), (MX - .55 - b, MY, 6.0)], [r, s], (OR, CR, TEAM, CR, TEAM, OR)[i], 'blimp', seg=10, cap=False)
m.prism('blimp', [(MX - 2.4, MY - .04, 6.1), (MX - 2.98, MY - .04, 6.62), (MX - 3.05, MY - .04, 6.0), (MX - 2.98, MY - .04, 5.38), (MX - 2.4, MY - .04, 5.9)], (0, .09, 0), OR)
m.prism('blimp', [(MX - 2.4, MY + .1, 5.96), (MX - 2.98, MY + .62, 5.96), (MX - 3.05, MY, 5.96), (MX - 2.98, MY - .62, 5.96), (MX - 2.4, MY - .1, 5.96)], (0, 0, .09), OR)
m.box('blimp', (MX - 1.65, MY, 5.36), (.7, .3, .24), DK)
m.beam('prop', (MX - 3.1, MY, 5.66), (MX - 3.1, MY, 6.34), .1, LT); m.beam('prop', (MX - 3.1, MY - .34, 6.0), (MX - 3.1, MY + .34, 6.0), .1, LT)
# ---- wind sock at the front corner
m.beam('wing_l', (1.72, -1.72, 1.2), (2.05, -2.05, 1.3), .2, DK); m.beam('sock', (2.05, -2.05, 1.2), (2.05, -2.05, 3.0), .1, CR)
for i in range(4): m.tube([(2.05, -2.05 + .34 * i, 2.9 - .05 * i), (2.05, -2.05 + .34 * (i + 1), 2.9 - .05 * (i + 1))], [.25 - .035 * i, .215 - .035 * i], (OR, CR)[i % 2], 'sock', seg=6, cap=i in (0, 3))
# ---- gas bottles and pump on the other wing
for i in range(2):
    m.lathe('wing_r', (-1.4 - .62 * i, 1.9 - .22 * i, 0), [(.2, 1.1), (.27, 1.2), (.27, 1.9), (.14, 2.06), (.08, 2.14)], (BR, CR)[i], seg=8, metal=i == 0)
m.beam('wing_r', (-1.2, 1.4, 1.2), (-2.05, 1.4, 1.2), .3, DK)
m.box('pump', (-1.7, 1.42, 1.62), (.5, .34, .4), OR)
m.lathe('body', (MX, 1.38, 1.75), [(.3, -.36), (.3, -.28), (.17, -.26), (.17, .26), (.3, .28), (.3, .36)], BR, seg=8, rot=ry(90), metal=True)
m.box('body', (MX, 1.4, 1.5), (.9, .2, .3), DK)


# the gasbag that is filled on the pad while it works, with its net and hose
G = [(.5, 1.42), (1.0, 1.7), (1.2, 2.2), (1.05, 2.75), (.6, 3.15), (.16, 3.3)]
for i, (a, b) in enumerate(zip(G, G[1:])): m.lathe('kit', (0, -.4, 0), [a, b], (DK, CR, TEAM, CR, OR)[i], seg=10)


def pack(t):
    k = lambda a, b: ramp(t, a, b)
    wl, wr, mu, mt, bl = k(.02, .26), k(.08, .32), k(.26, .56), k(.48, .74), k(.70, .97)
    return {'legs': size(lerp(.38, 1, k(.02, .2)), lerp(.7, 1, k(.02, .2)), lerp(.2, 1, k(.14, .32))), 'body': move(0, 0, .08 * k(.2, .34)),
            'wing_l': ry(-88 * (1 - wl)), 'wing_r': ry(88 * (1 - wr)), 'ramp': rx(-150 * (1 - k(.2, .38))) * move(0, -.04 * (1 - k(.2, .38)), .04 * (1 - k(.2, .38))),
            'mast': rx(-86 * (1 - mu)) * move(0, 0, .3 * (1 - mu)), 'mast2': move(0, 0, -1.75 * (1 - mt)), 'arm': rz(0),
            'blimp': size(lerp(.28, 1, bl), lerp(.2, 1, bl), lerp(.2, 1, bl)) * rz(-80 * (1 - k(.5, .8))), 'sock': rx(84 * (1 - k(.3, .5))),
            'lights': size(1, 1, lerp(.2, 1, k(.9, 1)))}
def idle(t):
    return merge(pack(1), {'arm': rz(7 * wave(t)), 'blimp': ry(2.5 * wave(t)) * rx(4 * wave(t)), 'prop': rx(360 * t), 'sock': rx(1.5 * wave(t, 0, 2)) * rz(14 * wave(t)),
                           'lights': size(1, 1, 1 + .25 * wave(t, 0, 2))})
def work(t):
    b = wave(t, 0, 2); f = track(t, (0, 0), (.25, .45), (.7, 1), (.82, 1.04), (1, 0)); j = .04 * wave(t, 0, 8) * f
    hop = .5 * bump(t, .66, .80, .92)
    return merge(pack(1), {'arm': rz(11 * wave(t)), 'blimp': size(1, 1 + .09 * b, 1 + .09 * b) * rx(6 * wave(t)), 'prop': rx(360 * 5 * t), 'kit': size(max(f ** .6 * (1 + j), .001), max(f ** .6 * (1 + j), .001), max(f - j, .001)) * ry(4 * wave(t, 0, 2) * f) * move(0, 0, hop),
                           'pump': move(0, 0, .14 + .16 * wave(t, 0, 5)), 'sock': rx(2 * wave(t, 0, 3)) * rz(18 * wave(t)), 'lights': size(1, 1, 1.5 + 1.2 * wave(t, 0, 4)),
                           'mast': move(0, 0, .012 * wave(t, 0, 8))})
def drop(p, bone, mid, target, rot, k, arc=.5):
    """A part breaks off: at k = 1 its rest point `mid` lies at `target` (model space) and it is turned by `rot`."""
    h, _, par = m.bones[bone]; h = Vector(h); a = p.get(bone, Pose()); d = m.deltas(p, par)[par]; q = d.to_quaternion().inverted() @ rot.q
    to = d.inverted() @ Vector(target) - h - q @ Vector([x * s for x, s in zip(Vector(mid) - h, a.s)])
    p[bone] = Pose(a.q.slerp(q, k), a.loc.lerp(to, k) + Vector((0, 0, arc * 4 * k * (1 - k))), a.s)
    return p
def death(t):
    f = ramp(t, .1, .75) ** 1.5; g = ramp(t, .3, .85); b = bump(t, .72, .8, .92)
    p = merge(pack(1), {'mast': rx(-8 * bump(t, 0, .12, .3)) * ry(-74 * f) * rx(-8 * f), 'mast2': ry(-34 * g) * move(0, 0, -.3 * g), 'arm': rz(20 * g),
        'blimp': size(lerp(1, .9, g), lerp(1, 1.15, g), lerp(1, .2, g)) * ry(50 * g) * rz(-20 * g), 'body': move(0, 0, -.42 * g + .05 * b) * ry(9 * g) * rx(-11 * g), 'legs': size(1.12, 1.1, lerp(1, .5, g)) * move(0, 0, -.44 * g),
        'ramp': rx(30 * g) * move(0, 0, .1 * g), 'sock': rx(-50 * g) * ry(-20 * g), 'axle0': rz(14 * g), 'axle2': rz(-10 * g), 'lights': size(1, 1, lerp(1, .1, g)), 'pump': ry(-20 * g)})
    drop(p, 'wing_l', (1.6, -.4, 1.3), (2.35, -.95, .42), rz(-34) * ry(20), ramp(t, .28, .8), .35)
    return drop(p, 'wing_r', (-1.6, -.4, 1.3), (-2.1, .1, .95), rz(20) * ry(48), ramp(t, .22, .74), .35)
def walk(t):
    return merge(pack(0), {f'axle{i}': rx(-360 * t) for i in range(3)}, {'body': move(0, 0, .025 * wave(t, 0, 2)) * rx(.5 * wave(t, .2)) * ry(.8 * wave(t))})

m.clip('idle', 4.0, idle)
m.clip('work', 3.2, work)
m.clip('build', 3.0, pack)
m.clip('walk', 1.6, walk, speed=2 * pi * R / 1.6)
m.clip('death', 1.5, death)
m.done()
