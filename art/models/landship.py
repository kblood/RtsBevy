"""Old Bertha: a crooked house on a crawler. The whole attic turns, and a ship's cannon looks out of its gable like a nose between two
lit windows. Two small twin turrets sit on the track guards like paws, washing dries behind, the captain watches from a barrel."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

ORANGE, CREAM, DARK, STEEL, BRASS, HAZ, LAMP, RUST, BLACK, SKIN, WOOD = \
    '#f07a2a', '#f3e3c0', '#3f4756', '#9aa7b5', '#d9a441', '#f2c230', '#ffd27a', '#c4552a', '#23262e', '#c98a5e', '#94683c'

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


m = Lean('landship', 'Old Bertha', height=5.5, side='rig', about='A house on tracks with a cannon in the attic. Four of the crew live through its end.')
TX, DR, DZ, YF, YB = 1.78, .66, .72, -2.75, 2.85           # track: middle x, drum radius, axle height, front and rear axle
PITCH = 2 * pi * DR * 1.09 / 10
m.bone('root', (0, 0, 0), (0, 0, .3))
m.bones_lr('drumf', (TX, YF, DZ), (TX, YF, DZ + .4), 'root'); m.bones_lr('drumb', (TX, YB, DZ), (TX, YB, DZ + .4), 'root')
WY = (-1.5, .05, 1.6)
for i, y in enumerate(WY): m.bones_lr(f'wheel{i}', (TX, y, .47), (TX, y, .8), 'root')
m.bones_lr('tread', (TX, 0, 1.38), (TX, -.4, 1.38), 'root')
m.bone('hull', (0, .2, 1.0), (0, .2, 1.4), 'root')
m.bone('house', (0, 0, 1.75), (0, 0, 2.6), 'hull')
m.bone('turret', (0, 0, 3.1), (0, 0, 3.6), 'hull')
m.bone('attic', (0, 0, 3.15), (0, 0, 3.8), 'turret')
m.bone('gun', (0, -1.3, 3.95), (0, -2.6, 3.95), 'turret')
m.bone('flash', (0, -4.15, 3.95), (0, -4.6, 3.95), 'gun', hidden=True)
m.bone('chim', (.72, .85, 4.35), (.78, .9, 5.3), 'attic'); m.bone('pipe', (-.80, .95, 4.25), (-.88, 1.0, 5.1), 'attic')
m.bone('smoke', (.80, .92, 5.5), (.80, .92, 5.8), 'attic', hidden=True); m.bone('smoke2', (-.95, 1.0, 5.2), (-.95, 1.0, 5.5), 'attic', hidden=True)
m.bone('cap', (0, -.15, 4.85), (0, -.15, 5.2), 'attic'); m.bone('scope', (.12, -.30, 5.22), (.12, -.7, 5.22), 'cap')
m.bones_lr('paw', (1.62, -1.95, 1.75), (1.62, -1.95, 2.1), 'hull'); m.bones_lr('pawgun', (1.62, -2.2, 2.02), (1.62, -2.9, 2.02), 'paw')
m.bone('poles', (0, 2.75, 1.75), (0, 2.75, 4.3), 'hull')
for i, x in enumerate((-1.05, 0, 1.05)): m.bone(f'wash{i}', (x, 2.75, 4.30), (x, 2.75, 3.5), 'poles')
m.bone('puff', (0, 0, 1.4), (0, 0, 2.0), 'root', hidden=True)

# ---- tracks
stad = [(YF + DR * cos(a), DZ + DR * sin(a)) for a in [pi / 2 + pi * i / 5 for i in range(6)]] + [(YB + DR * cos(a), DZ + DR * sin(a)) for a in [-pi / 2 + pi * i / 5 for i in range(6)]]
for s in (1, -1): m.ext('root', stad, s * 1.36, s * 2.20, DARK, axis='x', shade=.25)
def cleat(b, y, z, q, color):                                               # a track plate without its underside
    X, Y, a, e = .5, .10, DR - .04, DR + .085; P = [(sx * X, sy * Y, h) for h in (a, e) for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    m.raw([Vector((TX, y, z)) + q.q @ Vector(p) for p in P], [[4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], b, color, mirror=True)
def spoke(b, at, a, r0, r1, w):                                             # dark window in a wheel: one flat piece
    q = rx(a).q; m.raw([Vector(at) + q @ Vector(p) for p in ((0, -w * .6, r0), (0, w * .6, r0), (0, w * 1.3, r1), (0, -w * 1.3, r1))], [[0, 1, 2, 3]], b, BLACK, mirror=True)
for d, y in (('drumf', YF), ('drumb', YB)):
    for i in range(10):
        q = rx(36 * i); cleat(d + '_l', y, DZ, q, BLACK if i % 2 else '#4d5666')
    m.disc(d + '_l', (2.20, y, DZ), .47, .12, ORANGE, seg=10, mirror=True); m.disc(d + '_l', (2.28, y, DZ), .17, .10, BRASS, seg=5, metal=True, mirror=True)
    for i in range(5):
        spoke(d + '_l', (2.275, y, DZ), 72 * i, .20, .42, .075)
for i in range(10):                                                         # the upper run; both its ends stay under the guards
    y = YF + PITCH * (i + 2.3)
    cleat('tread_l', y, DZ, rx(0), BLACK if i % 2 else '#4d5666')
for i, y in enumerate(WY):
    m.disc(f'wheel{i}_l', (2.22, y, .47), .42, .14, STEEL, seg=10, metal=True, mirror=True); m.disc(f'wheel{i}_l', (2.31, y, .47), .13, .08, BRASS, seg=5, mirror=True)
    for k in range(5):
        spoke(f'wheel{i}_l', (2.305, y, .47), 72 * k, .17, .36, .065)

# ---- crawler hull, guards, bumper
m.ext('hull', [(-2.95, .95), (-2.6, .48), (2.9, .48), (3.25, .9), (3.25, 1.72), (-2.75, 1.72)], -1.32, 1.32, DARK, axis='x', metal=True)
m.box('hull', (0, .22, 1.68), (2.8, 6.2, .18), WOOD)
for s in (1, -1):                                                           # hazard guards over both ends of the upper run
    for k in range(4): m.box('hull', (s * TX, -2.60 + k * .42, 1.64), (1.14, .42, .16), (HAZ, BLACK)[k % 2])
    for k in range(3): m.box('hull', (s * TX, 2.10 + k * .42, 1.64), (1.14, .42, .16), (HAZ, BLACK)[k % 2])
m.ext('hull', [(-3.05, .35), (-3.75, .30), (-3.35, .75), (-3.2, 1.35), (-2.85, 1.35)], -1.22, 1.22, STEEL, axis='x', metal=True)     # plough lip
for i in range(6): m.box('hull', ((i - 2.5) * .41, -3.33, 1.08), (.41, .14, .40), (BLACK, HAZ)[i % 2], rot=rx(-14))
for x in (-.85, .85): m.disc('hull', (x, -3.02, 1.52), .27, .30, BRASS, axis='y', seg=8, metal=True); m.disc('hull', (x, -3.19, 1.52), .21, .06, LAMP, axis='y', seg=8, glow=3)

# ---- ground floor
hx, hy = 1.34, 1.38
m.loft('house', [[(-hx, -hy, 1.74), (hx, -hy, 1.74), (hx, hy, 1.74), (-hx, hy, 1.74)], [(-hx - .12, -hy - .1, 2.98), (hx + .12, -hy - .1, 2.98), (hx + .12, hy + .1, 2.98), (-hx - .12, hy + .1, 2.98)]], CREAM, shade=.16)
for x in (-1, 1):
    for y in (-1, 1): m.tube([(x * hx, y * hy, 1.74), (x * (hx + .12), y * (hy + .1), 2.98)], .13, RUST, 'house', seg=4)
m.box('house', (0, 0, 2.97), (3.1, 3.05, .18), RUST)
m.disc('house', (0, 0, 3.10), 1.30, .14, BRASS, axis='z', seg=14, metal=True)
m.box('house', (0, -1.44, 2.27), (.72, .10, 1.06), TEAM); m.box('house', (0, -1.42, 2.29), (.92, .08, 1.20), WOOD)
m.box('house', (0, -1.72, 2.92), (1.2, .62, .09), TEAM, rot=rx(-20) * move(0, 0, 0))                                          # awning
for x in (-.88, .88): m.box('house', (x, -1.45, 2.40), (.40, .08, .48), LAMP, glow=2); m.box('house', (x, -1.50, 2.10), (.56, .20, .13), RUST)
for s in (1, -1):
    for y in (-.62, .62):
        m.box('house', (s * 1.42, y, 2.42), (.08, .50, .54), LAMP, glow=2); m.box('house', (s * 1.46, y - .37, 2.42), (.09, .20, .64), TEAM); m.box('house', (s * 1.46, y + .37, 2.42), (.09, .20, .64), TEAM)
        m.box('house', (s * 1.52, y, 2.07), (.22, .62, .14), WOOD)

# ---- attic: it turns. Gable, roof, cannon
ROOF = [(1.92, 3.36), (1.30, 4.22), (0, 4.98)]                              # eaves, bend, ridge
gable = [(-1.42, 3.18), (1.42, 3.18), (1.50, 3.62), (1.18, 4.15), (0, 4.84), (-1.18, 4.15), (-1.50, 3.62)]
m.ext('attic', gable, -1.32, 1.32, CREAM, shade=.14)
for s in (1, -1):
    for (x0, z0), (x1, z1) in zip(ROOF, ROOF[1:]):
        n = Vector((z0 - z1, 0, x1 - x0)); n = Vector((abs(n.x), 0, abs(n.z))).normalized() * .16
        for a, b, c in ((-1.72, 0, ORANGE), (0, 1.66, ORANGE)):
            m.ext('attic', [(s * x0, z0), (s * (x0 + n.x), z0 + n.z), (s * (x1 + n.x * (x1 > 0)), z1 + n.z), (s * x1, z1)], a, b, c, shade=.08)
def on_roof(s, u, y0, y1, u1, color, h=.05, bone='attic'):                  # a cloth or board lying on the roof: u 0 eaves, 1 bend, 2 ridge
    def P(k):
        i = min(int(k), 1); (x0, z0), (x1, z1) = ROOF[i], ROOF[i + 1]; n = Vector((z1 - z0, 0, x0 - x1)).normalized() * (.16 + h); f = k - i
        return (s * max(0, lerp(x0, x1, f) + n.x * (1 - .9 * (k == 2))), lerp(z0, z1, f) + n.z)
    ks = [u] + ([1] if u < 1 < u1 else []) + [u1]
    for a, b in zip(ks, ks[1:]):
        (xa, za), (xb, zb) = P(a), P(b); m.ext(bone, [(xa, za), (xb, zb), (xb * .97, zb - .1), (xa * .97, za - .1)], y0, y1, color, shade=.05)
for s in (1, -1):
    for u, c in ((.0, RUST), (.92, RUST)): on_roof(s, u, -1.76, 1.70, u + .16, c, .03)
on_roof(-1, .10, -1.0, .72, 1.95, TEAM, .07)                                # the tarpaulin
on_roof(1, .30, -1.35, -.62, .80, STEEL, .06); on_roof(1, 1.25, .2, .95, 1.75, HAZ, .06); on_roof(1, 1.2, -1.2, -.5, 1.6, CREAM, .06)
m.box('attic', (0, 0, 5.10), (.24, 3.5, .16), RUST)                         # ridge
m.box('attic', (1.42, .25, 3.98), (.62, .80, .62), CREAM); m.box('attic', (1.76, .25, 3.98), (.06, .50, .38), LAMP, glow=2); m.box('attic', (1.48, .25, 4.34), (.86, 1.0, .12), TEAM, rot=ry(14))
# face of the gable
for x in (-.80, .80):
    m.disc('attic', (x, -1.34, 3.95), .36, .16, RUST, axis='y', seg=10); m.disc('attic', (x, -1.42, 3.95), .27, .06, LAMP, axis='y', seg=10, glow=3)
    m.box('attic', (x, -1.47, 3.95), (.07, .05, .56), RUST); m.box('attic', (x, -1.52, 4.30), (.72, .30, .09), RUST, rot=ry(-20 if x > 0 else 20))
m.disc('attic', (0, -1.42, 3.85), .52, .34, DARK, axis='y', seg=12, metal=True)
m.tube([(0, -1.2, 3.85), (0, -1.9, 3.88), (0, -3.55, 3.95), (0, -3.62, 3.95), (0, -4.05, 3.97)], [.40, .38, .27, .38, .40], DARK, 'gun', seg=10, metal=True)
for y, r in ((-1.95, .43), (-2.75, .37)): m.disc('gun', (0, y, 3.89), r + .02, .18, BRASS, axis='y', seg=8, metal=True)
m.disc('gun', (0, -4.06, 3.97), .27, .04, BLACK, axis='y', seg=6); m.disc('gun', (0, -3.62, 3.955), .45, .14, ORANGE, axis='y', seg=8)
m.spike('flash', (0, -4.1, 3.97), (0, -5.5, 3.97), .55, '#ffb347', seg=5, glow=4)
for i in range(2): m.ball('flash', (.42 * cos(pi * i + .5), -4.35, 3.97 + .42 * sin(pi * i + .5)), .32, '#e9e0d4', seg=5, rings=4)
# chimneys
m.box('chim', (.76, .87, 4.80), (.46, .50, 1.05), RUST, rot=ry(7)); m.box('chim', (.83, .87, 5.33), (.62, .66, .16), CREAM, rot=ry(7)); m.disc('chim', (.84, .87, 5.42), .17, .08, BLACK, axis='z', seg=6)
m.tube([(-.82, .95, 4.2), (-.84, .95, 4.85), (-1.02, 1.0, 5.08), (-1.02, 1.0, 5.28)], .15, STEEL, 'pipe', seg=6, metal=True); m.spike('pipe', (-1.02, 1.0, 5.30), (-1.02, 1.0, 5.52), .32, DARK, metal=True)
# captain in the barrel
m.lathe('attic', (0, -.15, 4.82), [(.30, 0), (.40, .24), (.36, .46)], WOOD, seg=8); m.lathe('attic', (0, -.15, 4.82), [(.41, .19), (.42, .29)], BRASS, seg=8, metal=True)
m.tube([(0, -.15, 5.0), (0, -.15, 5.40)], [.24, .20], DARK, 'cap', seg=6); m.ball('cap', (0, -.17, 5.52), .20, SKIN, seg=7, rings=5); m.ball('cap', (0, -.30, 5.44), (.19, .12, .14), '#fff6e0', seg=6, rings=4)
m.lathe('cap', (0, -.15, 5.60), [(.20, 0), (.28, .12), (.24, .16)], TEAM, seg=7)
m.tube([(.12, -.34, 5.52), (.12, -.62, 5.54), (.12, -.62, 5.54), (.12, -.95, 5.56)], [.07, .07, .10, .10], BRASS, 'scope', seg=5, metal=True); m.tube([(.22, -.15, 5.3), (.14, -.62, 5.50)], .07, DARK, 'scope', seg=4)
# paws: twin turrets on the guards
m.lathe('paw_l', (1.62, -1.95, 1.72), [(.60, 0), (.60, .32), (.40, .58)], ORANGE, seg=10, mirror=True); m.lathe('paw_l', (1.62, -1.95, 2.28), [(.27, 0), (.24, .12)], TEAM, seg=8, mirror=True)
for d in (-.19, .19): m.tube([(1.62 + d, -2.3, 2.02), (1.62 + d, -3.2, 2.04)], [.11, .10], DARK, 'pawgun_l', seg=6, metal=True, mirror=True)
m.box('pawgun_l', (1.62, -3.02, 2.03), (.62, .16, .28), BRASS, metal=True, mirror=True)
# behind: poles, line, washing, coal and a tub
for s in (1, -1): m.tube([(s * 1.62, 2.75, 1.7), (s * 1.68, 2.75, 4.52)], .085, WOOD, 'poles', seg=4); m.box('poles', (s * 1.68, 2.75, 4.60), (.24, .24, .24), BRASS, rot=rz(45))
m.tube([(-1.68, 2.75, 4.44), (0, 2.75, 4.28), (1.68, 2.75, 4.44)], .035, BLACK, 'poles', seg=4)
def sheet(i, x0, x1, z0, color, stripe=None):
    m.box(f'wash{i}', ((x0 + x1) / 2, 2.75, (4.32 + z0) / 2), (x1 - x0, .09, 4.32 - z0), color)
    if stripe: m.box(f'wash{i}', ((x0 + x1) / 2, 2.75, z0 + .28), (x1 - x0, .11, .16), stripe)
sheet(0, -1.54, -.56, 2.95, TEAM, CREAM)
m.box('wash1', (0, 2.75, 3.94), (.60, .11, .70), '#fff6e0')                 # long johns
for s in (1, -1): m.box('wash1', (s * .17, 2.75, 3.33), (.24, .11, .66), '#fff6e0', rot=ry(-5 * s)); m.box('wash1', (s * .40, 2.75, 4.00), (.22, .11, .60), '#fff6e0', rot=ry(-24 * s))
sheet(2, .60, 1.52, 3.15, ORANGE, CREAM)
m.box('hull', (-1.0, 2.35, 2.0), (.9, .8, .5), RUST); m.ball('hull', (-1.0, 2.35, 2.24), (.42, .36, .22), '#ffd9e2', seg=5, rings=3)      # box of salt
m.lathe('hull', (.95, 2.3, 1.75), [(.34, 0), (.42, .45)], STEEL, seg=8, metal=True); m.disc('hull', (.95, 2.3, 2.16), .36, .06, '#e8f4f6', axis='z', seg=7)
for b, p, k in (('smoke', (.86, .9, 5.62), 1), ('smoke2', (-1.02, 1.0, 5.5), .8), ('puff', (0, 0, 2.0), 4)):
    for i in range(2): m.ball(b, Vector(p) + Vector((.17 * cos(3 * i), .17 * sin(3 * i), .10 * i)) * k, .26 * k, ('#d8d2cc', '#b9b4b2')[i % 2], seg=5, rings=4)

# ---- nothing on her is straight: the ridge sags, the walls lean out and the whole house has a twist
for i, (v, w) in enumerate(zip(m.v, m.w)):
    b = next(iter(w))
    if b in ('attic', 'chim', 'pipe', 'cap', 'scope', 'smoke', 'smoke2'):
        k = clamp((v.z - 3.5) / 1.3); v.z -= (.24 * (1 - (v.y / 1.72) ** 2) - .07) * k; v.x += .11 * k * (v.y + .2); v.y *= 1 + .05 * k
    elif b == 'house': k = (v.z - 1.75) / 1.25; v.x += .05 * k * v.y - .04 * sin(k * 3)
# ---- clips
def puffs(t, n, back=.4):
    out = {}
    for b, ph in (('smoke', 0), ('smoke2', .5)):
        k = (t * n + ph) % 1; out[b] = move(.1 * k, back * k, 1.2 * k) * size(1.5 * sin(pi * k) ** .7 if .01 < k < .99 else 0)
    return out
def wash(t, back, amp, n=1): return {f'wash{i}': rx(-back + amp * wave(t, .17 * i, n)) for i in range(3)}
def idle(t):
    look = track(t, (0, 0), (.2, 48), (.42, 48), (.65, -50), (.85, -50), (1, 0)); c = .012 * wave(t, 0, 4)
    return merge(puffs(t, 1), wash(t, 10, 9), {'house': size(1, 1, 1 + c * .5), 'attic': ry(.7 * wave(t)) * move(0, 0, c), 'chim': ry(1.5 * wave(t, .2)), 'pipe': ry(2 * wave(t, .4)),
        'cap': rz(look), 'paw_l': rz(16 * wave(t, .1)), 'paw_r': rz(14 * wave(t, .45))})
def still(): return {k: v for k, v in idle(0).items() if k not in m.hidden}
def walk(t):
    # the tracks move by whole plates in one loop, so the forge's note about a jump of .904 m is harmless
    D = 2 * PITCH * t; w = -72 * t; p = {}
    for s in ('_l', '_r'):
        p['drumf' + s] = p['drumb' + s] = rx(-w); p['tread' + s] = move(0, -D, 0)
        for i in range(3): p[f'wheel{i}{s}'] = rx(-w * 2)
    j = .022 * wave(t, 0, 2)
    return merge(p, puffs(t, 1, 1.3), wash(t, 30, 11), {'hull': move(0, 0, j) * rx(.8 * wave(t)), 'house': ry(1.6 * wave(t, .1)), 'attic': ry(3.2 * wave(t, 0)) * rx(1.4 * wave(t, .3)) * move(.05 * wave(t, .1), 0, .04 + .04 * wave(t, .3, 2)),
        'chim': ry(4 * wave(t, .85)), 'pipe': ry(6 * wave(t, .8)), 'poles': rx(2 * wave(t, .2)), 'cap': move(0, 0, .04 * wave(t, .1, 2)), 'gun': rx(.8 * wave(t, .1))})
def attack(t):
    r = track(t, (0, 0), (.20, -.10), (.25, 0), (.32, .85), (.45, .80), (.85, 0), (1, 0)); k = track(t, (0, 0), (.20, -1.2), (.34, 6.5), (.52, -2.5), (.72, .8), (1, 0)); hop = bump(t, .25, .38, .60)
    return merge(idle(0), {'gun': move(0, r, 0) * rx(track(t, (0, 0), (.2, 2), (.33, 6), (.6, 0), (1, 0))), 'flash': size(1.25 * bump(t, .24, .29, .46)), 'hull': rx(k) * move(0, .12 * hop, 0), 'house': size(1 + .05 * hop, 1 + .05 * hop, 1 - .10 * hop),
        'attic': move(0, .1 * hop, .26 * bump(t, .28, .42, .60)) * rx(k * .7), 'chim': ry(12 * hop) * move(0, 0, .3 * hop), 'pipe': ry(-16 * hop) * move(0, 0, .25 * hop), 'cap': move(0, 0, -.40 * bump(t, .12, .24, .70)), 'poles': rx(-k),
        'smoke': size(1.9 * bump(t, .26, .42, .85)) * move(0, .2, 1.1 * ramp(t, .26, .85)), 'smoke2': size(1.7 * bump(t, .28, .44, .9)) * move(0, .2, 1.1 * ramp(t, .28, .9)),
        'pawgun_l': move(0, .22 * (bump(t, .40, .44, .52) + bump(t, .58, .62, .70)), 0), 'pawgun_r': move(0, .22 * (bump(t, .49, .53, .61) + bump(t, .67, .71, .79)), 0)}, wash(t, 28 * bump(t, .25, .42, .9), 0))
def death(t):
    f = ramp(t, .22, .62); g = track(t, (0, 0), (.22, 0), (.55, 1), (.64, .93), (.74, 1), (1, 1)); sh = 2.0 * wave(t, 0, 7) * (1 - ramp(t, .18, .4))
    return merge(blend(still(), {}, f), {'hull': rx(-3 * g) * ry(sh + 4 * g) * move(0, 0, -.22 * g), 'house': size(1 + .12 * g, 1 + .12 * g, 1 - .72 * g) * ry(-4 * g),
        'attic': move(2.15 * g, .15 * g, -1.45 * g + .5 * bump(t, .05, .2, .4)) * rz(-9 * g) * ry(56 * g), 'gun': move(-.25 * g, .1 * g, -1.62 * g) * rz(-32 * g) * rx(-10 * g),          # the roof slides off over the side
        'chim': ry(62 * ramp(t, .45, .72)) * move(.1 * f, 0, -.1 * f), 'pipe': ry(-75 * ramp(t, .4, .66)), 'cap': move(0, 0, .5 * bump(t, .05, .2, .4) - .45 * f), 'paw_l': move(.15 * f, -.1 * f, -.12 * f) * ry(20 * f), 'paw_r': move(-.2 * f, -.2 * f, -.1 * f) * ry(-24 * f), 'pawgun_r': rx(-10 * f),
        'poles': rx(-46 * ramp(t, .35, .7)), 'wash0': rx(35 * f), 'wash1': rx(20 * f), 'wash2': rx(30 * f), 'drumf_l': move(.75 * ramp(t, .3, .8), -.75 * ramp(t, .3, .8), -.05 * f) * rz(-28 * f) * ry(14 * f), 'wheel1_r': move(-.9 * ramp(t, .35, .85), 0, -.80 * ramp(t, .5, .85)) * ry(86 * ramp(t, .5, .85)),
        'puff': move(0, 0, 1.4 * t) * size(1.25 * bump(t, .16, .42, .98)), 'flash': size(0)})
def spawn(t):
    h = track(t, (0, .06), (.12, .06), (.42, 1.14), (.56, .94), (.68, 1), (1, 1)); z = 1.36 * (h - 1); a = ramp(t, .45, .72); b = track(t, (0, 0), (.5, 0), (.72, 1.2), (.86, 1), (1, 1))
    return merge(blend({}, still(), ramp(t, .7, 1)), {'hull': move(0, 0, .12 * bump(t, .25, .42, .6)), 'house': size(1, 1, h), 'attic': move(0, 0, z) * ry(5 * bump(t, .3, .45, .7)), 'gun': move(0, 1.7 * (1 - a), z), 'chim': move(0, 0, -1.0 * (1 - b)), 'pipe': move(0, 0, -1.0 * (1 - b)),
        'cap': move(0, 0, -.6 * (1 - track(t, (0, 0), (.7, 0), (.88, 1.3), (1, 1)))), 'poles': size(1, 1, track(t, (0, .08), (.3, .08), (.62, 1.08), (.75, 1), (1, 1))), 'pawgun_l': move(0, .7 * (1 - a), 0), 'pawgun_r': move(0, .7 * (1 - a), 0),
        'smoke': size(1.6 * bump(t, .7, .84, .99)) * move(0, 0, .7 * ramp(t, .7, 1))}, {f'wash{i}': size(1, 1, track(t, (0, .05), (.55 + .06 * i, .05), (.74 + .06 * i, 1.1), (1, 1))) for i in range(3)})
m.clip('idle', 3.0, idle); m.clip('walk', .9, walk, speed=2 * PITCH / .9); m.clip('attack_a', 1.2, attack); m.clip('death', 1.6, death); m.clip('spawn', 1.2, spawn)
m.attack('attack_a', 'Attic cannon', 'projectile', hit_at=.32, reach=11, radius=1.6, color='#ffb347', bone='gun', at=(0, -4.1, 3.97), about='The house jumps when it fires.')
m.done()
