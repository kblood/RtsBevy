"""Leviathan: a whale with the tail of a sea serpent, hauling itself ashore on two flippers with a whole reef and its own tide pool on its back."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

TEAL, TEAL2, VIOLET, VIOLET2, SAND, CORAL, SPOT, DARK, WHITE = '#1f9e9a', '#3cc4b8', '#4b2f7a', '#6b48a6', '#f0d9ae', '#ff7d6b', '#7dfff0', '#1c1030', '#fff6e2'
WATER, FOAM, MAW, ROSE, IRON = '#4fe0dc', '#e4fff8', '#5a1c4c', '#ff9c86', '#8d8aa8'
m = Model('leviathan', 'Leviathan', height=5.0, side='brine', about='The sea came along with it. Slams the ground, and swallows one enemy whole.')

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .5))
m.bone('body', (0, .8, 1.6), (0, .8, 2.6), 'root')
m.bone('chest', (0, -.9, 2.2), (0, -1.7, 2.6), 'body')
m.bone('neck', (0, -1.7, 2.6), (0, -2.4, 3.0), 'chest')
m.bone('head', (0, -2.3, 3.1), (0, -5.6, 3.5), 'neck')
m.bone('jaw', (0, -2.2, 3.0), (0, -5.4, 2.8), 'head')
m.bone('tongue', (0, -3.4, 2.75), (0, -4.9, 2.85), 'jaw')
m.bones_lr('lid', (1.32, -3.95, 4.22), (1.32, -3.95, 4.7), 'head', hidden=True)
m.bone('crab', (0, -3.55, 4.7), (0, -3.55, 5.2), 'head')
m.bones_lr('claw', (.45, -3.72, 4.98), (.85, -4.0, 5.2), 'crab')
m.bone('anchor', (-1.62, -3.6, 2.75), (-1.62, -3.6, 1.6), 'jaw')
m.bone('gulp', (0, -2.7, 2.2), (0, -2.7, 2.8), 'chest', hidden=True)
m.bone('spout', (0, -2.55, 4.7), (0, -2.55, 5.6), 'head', hidden=True)
TY = [2.1, 3.2, 4.3, 5.3, 6.3, 7.25]; TZ = [1.6, 1.25, .95, .75, .58, .46]
for i in range(5): m.bone(f'tail{i + 1}', (0, TY[i], TZ[i]), (0, TY[i + 1], TZ[i + 1]), f'tail{i}' if i else 'body')
m.bone('fluke', (0, 7.25, .46), (0, 8.6, .4), 'tail5')
m.bones_lr('arm', (1.65, -1.05, 2.0), (2.75, -.95, 1.75), 'chest')
m.bones_lr('fore', (2.75, -.95, 1.75), (3.25, -1.75, .28), 'arm')
m.bones_lr('hand', (3.25, -1.75, .28), (3.75, -2.8, .12), 'fore')
m.bones_lr('fin', (1.35, 2.9, 1.0), (2.6, 3.7, .5), 'tail1')
m.bones_lr('frill', (1.3, -1.45, 3.4), (2.2, -1.0, 4.2), 'chest')
m.bone('reef', (.2, 2.0, 3.5), (.2, 2.1, 5.2), 'body')
m.bone('splash', (0, -2.2, .1), (0, -2.2, 1), 'root', hidden=True)

# ---- tools
def loft(rings, colour, weight, close=True, mirror=False, **kw):
    """Skin over rings of points. colour(i, j): colour or None for no face; weight(i, point) -> {bone: w}."""
    n = len(rings[0]); groups = {}; out = 0
    for a, b in zip(rings, rings[1:]):                   # which way round? the skin has to look outwards
        c = sum(a, Vector()) / n
        for j in range(n if close else n - 1): k = (j + 1) % n; out += (a[k] - a[j]).cross(b[j] - a[j]).dot(a[j] + a[k] - 2 * c)
    for i in range(len(rings) - 1):
        for j in range(n if close else n - 1):
            c = colour(i, j)
            if c: groups.setdefault(c, []).append((i, j))
    for c, cells in groups.items():
        ix, v, w, f = {}, [], [], []
        def vert(i, j):
            j %= n
            if (i, j) not in ix: ix[i, j] = len(v); v.append(rings[i][j]); w.append(weight(i, Vector(rings[i][j])))
            return ix[i, j]
        for i, j in cells: f.append([vert(i, j), vert(i, j + 1), vert(i + 1, j + 1), vert(i + 1, j)][::1 if out > 0 else -1])
        m.raw(v, f, w, c, mirror=mirror, **kw)
def chain(names, cuts, soft):
    def w(y):
        k = [ramp(y, c - soft, c + soft) for c in cuts]; out = {}
        for i, b in enumerate(names):
            v = (k[i - 1] if i else 1) * (1 - k[i] if i < len(cuts) else 1)
            if v > 1e-4: out[b] = v
        return out
    return w
def lump(bone, at, r, color, s=6, g=4, **kw): m.ball(bone, at, r, color, seg=s, rings=g, **kw)

# ---- body: stations of (y, middle z, half width, half height)
B = [(-2.5, 3.0, 1.2, 1.2), (-1.6, 2.8, 1.66, 1.58), (-.6, 2.42, 2.05, 1.85), (.6, 2.1, 2.2, 1.9), (1.8, 1.78, 1.95, 1.62), (2.9, 1.42, 1.54, 1.28), (3.3, 1.28, 1.4, 1.17), (4.2, 1.02, 1.1, .93), (4.6, .93, .99, .84), (5.4, .76, .77, .67), (5.8, .67, .66, .58), (6.6, .54, .47, .43), (7.4, .46, .34, .30)]
spine = chain(['neck', 'chest', 'body', 'tail1', 'tail2', 'tail3', 'tail4', 'tail5', 'fluke'], [-1.7, -.75] + TY, .42)
NB = 12
def bring(s):
    y, z, w, h = s; return [Vector((w * cos(a), y, max(z + h * sin(a), .06))) for a in [2 * pi * (j + .5) / NB for j in range(NB)]]
def bpaint(i, j):                    # j: 0..11 counter-clockwise from the left side; 2 is the top
    if j in (6, 7, 8, 9): return SAND
    if j in (5, 10) or i in (5, 7, 9): return VIOLET2      # stripes of a sea serpent
    return TEAL2 if j in (1, 2, 3) else TEAL
rb = [bring(s) for s in B]; loft(rb, bpaint, lambda i, p: spine(p.y), shade=.10)
m.raw([p for p in rb[0]], [list(range(NB))[::-1]], 'neck', MAW); 
def side(y, a):
    """Point on the body's skin at y, angle a (0 = left side, 90 = top) and the way out."""
    for p, q in zip(B, B[1:]):
        if y <= q[0]: k = (y - p[0]) / (q[0] - p[0]); _, z, w, h = [lerp(u, v, k) for u, v in zip(p, q)]; break
    a = math.radians(a); return Vector((w * cos(a), y, z + h * sin(a))), Vector((cos(a) / w, 0, sin(a) / h)).normalized()
def spot(y, a, r):
    p, d = side(y, a); u = Vector((0, 1, 0)); v = d.cross(u); n = 6; pts = [p + (u * cos(2 * pi * i / n) + v * sin(2 * pi * i / n)) * r + d * .01 for i in range(n)]
    m.raw(pts + [p + d * .09], [[(i + 1) % n, i, n] for i in range(n)], spine(y) if False else [spine(y)] * (n + 1), SPOT, glow=2.5, mirror=True)
for y, r in ((1.1, .20), (2.2, .17), (3.25, .15), (4.25, .12), (5.2, .09)): spot(y, 12, r)

# ---- head: an upper half and a jaw with a great pouch, both closed towards the mouth
HU = [(-1.75, 1.52, 3.42, 4.42), (-2.7, 1.74, 3.02, 4.74), (-3.8, 1.74, 2.92, 4.62), (-4.8, 1.42, 3.02, 4.22), (-5.55, .92, 3.22, 3.86), (-5.85, .45, 3.34, 3.60)]
HL = [(-1.75, 1.50, 3.36, 1.30), (-2.7, 1.84, 2.97, 1.02), (-3.8, 1.86, 2.87, 1.14), (-4.8, 1.55, 2.97, 1.62), (-5.6, 1.04, 3.17, 2.36), (-5.98, .55, 3.29, 2.86)]
NH = 9
def half(s): y, w, z0, z1 = s; return [Vector((w * cos(pi * j / (NH - 1)), y, z0 + (z1 - z0) * sin(pi * j / (NH - 1)) ** .8)) for j in range(NH)]
ru = [half(s) for s in HU]; loft(ru, lambda i, j: MAW if j == NH - 1 else VIOLET2 if j in (0, NH - 2) else TEAL2 if i and j in (2, 3, 4, 5) else TEAL, lambda i, p: {'head': 1}, shade=.08)
m.raw(ru[-1], [list(range(NH))], 'head', TEAL)
rl = [list(reversed(half(s))) for s in HL]; loft(rl, lambda i, j: '#a63a5e' if j == NH - 1 else SAND if j % 2 else '#e3bd8c', lambda i, p: {'jaw': 1}, shade=.13)
m.raw(rl[-1], [list(range(NH))], 'jaw', SAND)
# lip: a coral line all around the mouth
lip = [Vector((s[1] + .03, s[0], s[2])) for s in HL]; lip = lip + [Vector((-p.x, p.y, p.z)) for p in reversed(lip)]
m.tube(lip, [.08] + [.15] * 10 + [.08], CORAL, 'jaw', seg=5)
for x, y, h in ((1.70, -4.25, .50), (1.28, -5.10, .66), (.48, -5.92, .42)):                    # an underbite with few but proud teeth
    for k in (1, -1):
        hh = h * (.7 if (k < 0 and x > 1.6) else 1); z = 3.02 + (.12 if y < -5 else 0) + (.12 if y < -5.8 else 0); m.spike('jaw', (k * x, y, z), (k * (x - .06), y + .04, z + hh), .17, WHITE, seg=5)
m.tube([(0, -2.9, 2.84), (0, -3.8, 2.80), (0, -4.6, 2.86), (0, -5.2, 2.95)], [(.6, .08), (.8, .1), (.7, .1), (.3, .06)], CORAL, 'tongue', seg=6)
# eyes: large and curious, high up so that one sees them from above
E = Vector((1.32, -3.95, 4.22))
m.ball('head', E + Vector((-.06, .10, -.04)), (.60, .64, .58), TEAL, seg=8, rings=5, mirror=True)
m.ball('head', E + Vector((.04, -.10, .04)), (.52, .54, .52), WHITE, seg=9, rings=6, mirror=True)
m.ball('head', E + Vector((.20, -.44, .22)), (.32, .24, .34), DARK, seg=8, rings=5, mirror=True)
m.ball('head', E + Vector((.17, -.60, .42)), .09, SPOT, seg=5, rings=3, glow=2.5, mirror=True)
m.ball('lid_l', E + Vector((.04, -.10, .04)), (.76, .80, .80), VIOLET2, seg=9, rings=6, mirror=True)
m.tube([E + Vector((-.50, .02, .60)), E + Vector((-.02, .02, .80)), E + Vector((.52, .16, .42))], [.08, .16, .07], VIOLET, 'head', seg=4, mirror=True)
m.lathe('head', (0, -2.55, 4.62), [(.34, 0), (.30, .16), (.16, .18)], VIOLET2, seg=7)          # blowhole
for x, y, z, r in ((.75, -5.2, 2.0, .2), (1.15, -4.7, 1.75, .16), (.35, -5.35, 2.1, .14)): m.lathe('jaw', (x, y, z), [(r, 0), (r * .55, r)], WHITE, seg=5, rot=rx(-60) * ry(20))   # barnacles

# ---- the captain: a small crab on the brow
C, K = Vector((0, -3.55, 4.98)), 1.7
def cp(x, y, z): return C + Vector((x, y, z)) * K
m.ball('crab', C, (.36 * K, .27 * K, .20 * K), CORAL, seg=7, rings=4, color2=ROSE)
for k in (1, -1):
    s = 'l' if k > 0 else 'r'
    m.tube([cp(.12 * k, -.14, .1), cp(.15 * k, -.2, .36)], .045 * K, CORAL, 'crab', seg=3); lump('crab', cp(.15 * k, -.22, .40), .11 * K, WHITE, 5, 4); lump('crab', cp(.15 * k, -.305, .42), .06 * K, DARK, 4, 3)
    m.tube([cp(.26 * k, -.1, 0), cp(.48 * k, -.22, .08), cp(.50 * k, -.36, .30)], [.07 * K, .08 * K, .06 * K], CORAL, 'claw_' + s, seg=4)
    m.spike('claw_' + s, cp(.50 * k, -.36, .24), cp(.36 * k, -.46, .66), .15 * K, CORAL, seg=4); m.spike('claw_' + s, cp(.54 * k, -.36, .26), cp(.70 * k, -.42, .58), .10 * K, ROSE, seg=4)
    m.tube([cp(.24 * k, .08, -.05), cp(.48 * k, .16, .02), cp(.58 * k, .2, -.22)], .055 * K, CORAL, 'crab', seg=3)

# ---- somebody's anchor, worn as a lip ring
A = Vector((-1.92, -3.6, 2.6))
m.tube([A + Vector((.18 * cos(a), 0, .10 + .22 * sin(a))) for a in [2 * pi * i / 6 for i in range(7)]], .06, '#e8b64a', 'anchor', seg=4, metal=True)
m.tube([A, A + Vector((0, 0, -1.25))], .09, IRON, 'anchor', seg=5, metal=True); m.tube([A + Vector((0, -.32, -.25)), A + Vector((0, .32, -.25))], .07, IRON, 'anchor', seg=4, metal=True)
m.tube([A + Vector((0, .58, -.78)), A + Vector((0, .38, -1.18)), A + Vector((0, 0, -1.32)), A + Vector((0, -.38, -1.18)), A + Vector((0, -.58, -.78))], [.03, .11, .12, .11, .03], IRON, 'anchor', seg=5, metal=True)

# ---- frill: a ruff in the player's colour
def frill():
    a = [math.radians(x) for x in (-14, 4, 22, 40, 58, 74)]; inn, out = [], []
    for i, x in enumerate(a):
        inn.append(Vector((1.62 * cos(x), -1.62, 2.8 + 1.5 * sin(x)))); r = 1.55 if i % 2 else 1.0
        if i in (0, 5): r = .5
        out.append(Vector(((1.62 + r) * cos(x), -1.02 - .15 * (i % 2), 2.8 + (1.5 + r) * sin(x))))
    n = len(a); v = inn + out + [p + Vector((0, .13, 0)) for p in inn] + [p + Vector((0, .05, 0)) for p in out]; f = []
    for i in range(n - 1): f += [[i, i + 1, n + i + 1, n + i], [2 * n + i + 1, 2 * n + i, 3 * n + i, 3 * n + i + 1], [n + i, n + i + 1, 3 * n + i + 1, 3 * n + i]]
    m.raw(v, f, 'frill_l', TEAM, mirror=True, shade=.16)
    for i in (1, 3, 5): m.tube([inn[i] + Vector((0, -.05, 0)), out[i] + (out[i] - inn[i]) * .12], [.13, .05], CORAL, 'frill_l', seg=4, mirror=True)
frill()

# ---- flippers and fins
def limb(path, rad, colours, weight, up=(0, 1, 0), seg=8, mirror=True):
    path = [Vector(p) for p in path]; rings = []
    for i, p in enumerate(path):
        d = (path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)]).normalized(); s = Vector(up); s = (s - d * s.dot(d)).normalized(); u = d.cross(s); a, b = rad[i]
        rings.append([p + s * a * cos(2 * pi * j / seg) + u * b * sin(2 * pi * j / seg) for j in range(seg)])
    for r in rings:
        for p in r: p.z = max(p.z, .04)
    loft(rings, lambda i, j: colours[i], lambda i, p: weight[i], mirror=mirror, shade=.13)
    m.raw(rings[-1], [list(range(seg))], [weight[-1]] * seg, colours[-1], mirror=mirror)
H = lambda a, b=None: {a: 1} if not b else {a: .5, b: .5}
limb([(1.35, -1.05, 2.1), (2.0, -1.0, 2.0), (2.7, -.98, 1.72), (3.05, -1.32, 1.0), (3.3, -1.75, .32), (3.6, -2.35, .20), (3.8, -2.95, .15), (3.85, -3.4, .10)],
     [(.75, .62), (.85, .56), (.86, .44), (.92, .36), (.98, .24), (.92, .17), (.66, .13), (.18, .07)], [TEAL, TEAL, TEAL2, TEAM, TEAL2, TEAL2, VIOLET2],
     [H('chest'), H('arm_l'), H('arm_l', 'fore_l'), H('fore_l'), H('fore_l', 'hand_l'), H('hand_l'), H('hand_l'), H('hand_l')], up=(.45, 1, 0))
limb([(1.1, 2.75, 1.1), (1.7, 3.1, .95), (2.3, 3.6, .55), (2.7, 4.15, .3)], [(.55, .3), (.6, .24), (.5, .16), (.14, .06)], [TEAL, TEAL2, VIOLET2], [H('tail1'), H('fin_l'), H('fin_l'), H('fin_l')], seg=6)
def slab(pts, z, th, color):                                                            # a level leaf, thicker in the middle; one half, mirrored
    n = len(pts); cx, cy = sum(p[0] for p in pts) / n, sum(p[1] for p in pts) / n; v = [Vector((x, y, z + s * th * (.5 if x < .1 else .25))) for s in (1, -1) for x, y in pts] + [Vector((cx, cy, z + th * .6)), Vector((cx, cy, z - th * .6))]
    f = [q for i in range(n) for q in ([i, (i + 1) % n, 2 * n], [n + (i + 1) % n, n + i, 2 * n + 1], [n + i, n + (i + 1) % n, (i + 1) % n, i])]; m.raw(v, f, 'fluke', color, mirror=True, shade=.04)
slab([(0, 7.25), (.45, 7.30), (1.35, 7.62), (1.55, 8.55), (.75, 8.52), (0, 8.10)], .46, .42, TEAL2); slab([(1.35, 7.62), (2.05, 8.02), (2.55, 8.85), (1.55, 8.55)], .46, .26, TEAM)

# ---- the reef: a tide pool in a ring of stone that runs over at the sides
P = Vector((0, .35, 3.86))
def rim(r, z, wob=0): return [P + Vector((r * 1.02 * cos(a), r * 1.15 * sin(a), z + wob * (-1) ** i)) for i, a in enumerate([2 * pi * k / 12 for k in range(12)])]
loft([rim(1.52, -.62), rim(1.50, .06, .06), rim(1.30, .30, .06), rim(1.12, .10)], lambda i, j: (SAND, SAND, WHITE)[i], lambda i, p: {'body': 1}, shade=.14)
w0 = rim(1.16, .14); m.raw(w0, [list(range(12))], 'body', WATER, shade=0)
for x, y, r in ((.45, -.45, .17), (-.5, .1, .21), (.25, .6, .14)): m.raw([P + Vector((x + r * cos(2 * pi * i / 6), y + r * sin(2 * pi * i / 6), .13)) for i in range(6)] + [P + Vector((x, y, .30))], [[i, (i + 1) % 6, 6] for i in range(6)], 'body', SPOT, glow=2.5)      # lights in the pool
for k in (1, -1):                                                                      # two falls
    pts = [(1.02, .13), (1.42, .36), (1.74, .10), (2.06, -.75), (2.28, -1.7), (2.24, -2.6)]; v = []
    for i, (x, z) in enumerate(pts): b = .26 + .05 * i; v += [P + Vector((k * x, .25 - b, z)), P + Vector((k * x, .25 + b, z))]
    m.raw(v, [[2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1][::k] for i in range(5)], 'body', FOAM, color2=WATER, shade=0)
    for yy, zz, r in ((-.28, -2.55, .24), (.12, -2.7, .3), (.55, -2.5, .22)): lump('body', P + Vector((k * 2.2, .25 + yy, zz)), r, FOAM, 5, 3)
def branch(bone, base, tips, r, c, c2=None):
    base = Vector(base); mid = base + Vector((0, 0, 0))
    for t in tips:
        t = Vector(t); a = base.lerp(t, .5) + Vector((0, 0, .18)); m.tube([base, a, t], [r, r * .8, r * .55], c, bone, seg=5, color2=c2)
branch('reef', (.35, 2.0, 3.0), [(.25, 2.15, 6.0), (1.05, 2.0, 5.35), (-.45, 2.25, 5.15), (.75, 2.6, 4.9)], .27, CORAL, ROSE)                       # staghorn
branch('reef', (.28, 2.08, 4.6), [(.70, 2.3, 5.7), (-.15, 1.95, 5.75)], .19, CORAL, ROSE)
for x, y, h, r in ((-1.15, 1.75, 1.75, .30), (-.80, 2.25, 1.25, .26), (-1.45, 1.25, 1.15, .24)):                                                    # tube sponges
    z = 3.1 if x < -1 else 3.0; m.lathe('body', (x, y, z), [(r * .8, 0), (r * 1.1, h), (r * .8, h + .04)], VIOLET2, seg=6, color2='#9a78d8'); m.lathe('body', (x, y, z + h + .03), [(r * .68, 0), (r * .5, .03)], SPOT, seg=6, glow=2.5)
lump('body', (1.25, 1.55, 3.45), (.55, .55, .42), SAND, 8, 5, color2=WHITE); lump('body', (1.62, .95, 3.35), (.34, .34, .3), CORAL, 6, 4)
lump('body', (-1.45, -.35, 3.62), (.42, .42, .34), CORAL, 7, 4, color2=ROSE); lump('body', (1.35, -.62, 3.78), (.36, .36, .3), VIOLET2, 6, 4, color2='#9a78d8')
for i in range(3): y = 3.2 + i * 1.0; p, _ = side(y, 90); m.plate('tail1' if i == 0 else f'tail{i + 1}', [(-.42, -.18), (.42, -.18), (.55, .62 - .12 * i), (0, .42 - .1 * i)], .2, CORAL, at=(0, y, p.z), rot=rz(90))   # crest along the tail

# ---- shown only at times
lump('gulp', (0, -2.7, 2.2), (1.0, .95, .95), SAND, 9, 6)
m.tube([(0, -2.55, 4.7), (0, -2.55, 5.6), (0, -2.55, 6.1)], [.16, .22, .30], WATER, 'spout', seg=5, glow=1.4)
for a in range(5): b = 2 * pi * a / 5; m.tube([(.1 * cos(b), -2.55 + .1 * sin(b), 5.95), (.55 * cos(b), -2.55 + .55 * sin(b), 6.35), (.85 * cos(b), -2.55 + .85 * sin(b), 5.9)], [.14, .15, .05], WATER, 'spout', seg=4, glow=1.4)
SP = Vector((0, -2.2, .05)); n = 14; v = []
for i in range(n): a = 2 * pi * i / n; o = 1.0 if i % 2 else .8; v += [SP + Vector((3.0 * cos(a), 3.0 * sin(a), 0)), SP + Vector((3.7 * cos(a), 3.7 * sin(a), 1.5 * o)), SP + Vector((3.45 * cos(a), 3.45 * sin(a), 0))]
m.raw(v, [f for i in range(n) for f in ([3 * i, 3 * i + 1, 3 * ((i + 1) % n) + 1, 3 * ((i + 1) % n)][::-1], [3 * i + 2, 3 * i + 1, 3 * ((i + 1) % n) + 1, 3 * ((i + 1) % n) + 2])], 'splash', WATER, glow=1.4)

# ---- motion
FIT = .84                                  # drawn six metres high, but then it would be longer than two houses
def fitted(name, seconds, fn, speed=None):
    Model.clip(m, name, seconds, lambda t: merge(fn(t), {'root': size(FIT)}), speed and speed * FIT)
m.clip = fitted
LEGS = [dict(u='arm_' + s, l='fore_' + s, f='hand_' + s, phase=0, bend=(k * .5, .5, 1)) for s, k in (('l', 1), ('r', -1))]
CURL, LIFT = (-22, -30, -34, -34, -28, -16), (0, 0, 0, -16, -26, 14)
def tail(k=1.0, amp=0.0, t=0.0, lag=.12, lift=1.0):
    return {(f'tail{i + 1}' if i < 5 else 'fluke'): rz(CURL[i] * k + amp * wave(t, -lag * i)) * rx(LIFT[i] * lift + (amp * .5 * wave(t, .3 - lag * i) if i > 2 else 0)) for i in range(6)}
def legs(p, l=(0, 0, 0), r=None, tilt=0.0):
    """Flippers: offset (outwards, y, up) of each wrist from its home."""
    r = l if r is None else r
    for g, o, k in zip(LEGS, (l, r), (1, -1)):
        h = m.bones[g['l']][1]; m.reach(p, g['u'], g['l'], h + Vector((k * o[0], o[1], o[2])), g['bend'], last=g['f'], last_pose=rx(tilt))
    return p
def small(t):
    """What always lives: lids, crab, anchor, reef."""
    b = bump(t, .44, .475, .52); p = {'crab': rz(14 * wave(t, .1)) * move(0, 0, .05 * abs(wave(t, 0, 2))), 'claw_l': rx(22 * wave(t, 0, 2)), 'claw_r': rx(-22 * wave(t, 0, 2)),
        'anchor': rx(7 * wave(t, .3)), 'reef': ry(1.6 * wave(t)) * rx(1.6 * wave(t, .3))}
    if b > .02: p['lid_l'] = p['lid_r'] = size(b)
    return p
def idle(t):
    s = bump(t, .68, .76, .90)
    p = merge(small(t), tail(1, 4, t), {'body': move(0, 0, .05 * wave(t)), 'chest': rx(1.8 * wave(t, -.05)), 'neck': rx(1.5 * wave(t, -.12)) * rz(4 * wave(t, .1)), 'head': rx(2 * wave(t, -.2)) * rz(5 * wave(t, .05)),
              'jaw': rx(-2.5 - 2.5 * wave(t, -.25)), 'frill_l': rz(-6 * wave(t)), 'frill_r': rz(6 * wave(t)), 'fin_l': ry(5 * wave(t)), 'fin_r': ry(-5 * wave(t))})
    if s > .02: p['spout'] = size(.6 + .5 * s, .6 + .5 * s, s)
    return legs(p)
m.clip('idle', 3.0, idle)

STRIDE, DUTY, WT = 2.3, .60, 1.9
def walk(t):
    pull = wave(t, -.06)                       # up while the flippers carry, down on the belly while they swing forward
    p = merge(small(t), tail(.45, 11, t, .14), {'body': move(0, -.22 * wave(t, .16), .20 + .30 * pull) * rx(6 * pull), 'chest': rx(3.5 * wave(t, -.1)), 'neck': rx(-5 * wave(t, -.16)), 'head': rx(-3 * wave(t, -.22)),
              'jaw': rx(-4 - 4 * wave(t, -.3)), 'frill_l': rz(-12 * wave(t, .1)), 'frill_r': rz(12 * wave(t, .1)), 'fin_l': rz(20 * wave(t, .4)), 'fin_r': rz(-20 * wave(t, .4)), 'anchor': rx(20 * wave(t, .1))})
    p['tail1'] = p['tail1'] * rx(-6 * pull)
    return m.step(p, t, LEGS, STRIDE, .95, DUTY)
m.clip('walk', WT, walk, speed=STRIDE / (DUTY * WT))

def attack(t):
    up = bump(t, 0, .36, .56); hit = bump(t, .50, .58, .90); o = track(t, (0, 0), (.36, 1), (.57, 0), (1, 0))
    p = merge(idle(0), {'body': rx(24 * up - 5 * hit) * move(0, .5 * up - .5 * hit, .25 * up - .16 * hit), 'tail1': rx(-24 * up + 5 * hit), 'chest': rx(12 * up - 5 * hit), 'neck': rx(6 * up - 6 * hit), 'head': rx(9 * up - 5 * hit),
              'jaw': rx(-20 * up - 10 * hit), 'frill_l': rz(-22 * up + 10 * hit), 'frill_r': rz(22 * up - 10 * hit), 'crab': move(0, 0, .8 * bump(t, .54, .68, .84)), 'anchor': rx(-30 * up + 25 * hit), 'fluke': rx(18 * hit)})
    legs(p, (.35 * o, -.7 * o - .5 * hit, 3.1 * o), tilt=38 * o)
    if .53 < t < .84: k = ramp(t, .53, .84); p['splash'] = move(0, -.6 * k, 0) * size(.7 + .65 * k, .7 + .65 * k, 1.5 * bump(t, .50, .60, .86))
    return p
m.clip('attack_a', 1.2, attack)
m.attack('attack_a', 'Ground swell', 'area', .69, 4.5, SPOT, radius=3.6, effect='push', about='Rears up and lets everything fall: belly, flippers and reef.')

def special(t):
    back = bump(t, 0, .20, .36); go = track(t, (0, 0), (.22, 0), (.38, 1), (.46, 1), (.62, 0), (1, 0)); toss = bump(t, .44, .58, .80)
    gape = track(t, (0, 0), (.12, .15), (.30, 1), (.36, 1), (.42, -.04), (.80, 0), (.85, .35), (.93, 0), (1, 0))
    p = merge(idle(0), {'body': rx(12 * back - 5 * go + 8 * toss) * move(0, .7 * back - 1.8 * go, .2 * back), 'tail1': rx(-12 * back + 5 * go - 8 * toss), 'chest': rx(8 * back - 11 * go + 8 * toss), 'neck': rx(8 * back - 14 * go + 14 * toss),
              'head': rx(6 * back + 24 * max(gape, 0) * (t < .6) - 6 * go + 16 * toss), 'jaw': rx(-46 * gape), 'tongue': rx(12 * gape), 'frill_l': rz(-25 * gape), 'frill_r': rz(25 * gape), 'anchor': rx(35 * go), 'crab': rx(-14 * go) * move(0, 0, .3 * toss)})
    legs(p, (0, -.25 * go, 0))
    g = track(t, (.44, 0), (.52, 1), (.72, 1), (.84, 0))
    if .44 < t < .84: q = ramp(t, .46, .84); p['gulp'] = move(0, 2.9 * q, -.35 * q) * size(1.95 * g, 1.2 * g, 1.35 * g)
    if .82 < t < .99: s = bump(t, .82, .88, .99); p['spout'] = size(1.1 * s, 1.1 * s, 1.2 * s)
    if .42 < t < .56 : p['lid_l'] = p['lid_r'] = size(max(bump(t, .42, .48, .56), .001))
    return p
m.clip('special', 2.2, special)
m.attack('special', 'Swallow', 'melee', .84, 5.0, SPOT, effect='pull', bone='jaw', at=(0, -4.8, 3.0), about='One enemy goes in whole and is not in a hurry to come out.')

def death(t):
    up = bump(t, 0, .22, .46); k = track(t, (0, 0), (.22, -.10), (.62, 1.06), (.72, .97), (.82, 1), (1, 1)); e = clamp(k); d = ramp(t, .45, .8)
    p = merge(blend(idle(0), {}, 0), {'body': move(-.6 * e, 0, .72 * e) * rz(-8 * e) * ry(98 * k) * rx(16 * up), 'tail1': rx(-16 * up) * ry(-30 * e), 'tail2': ry(-30 * e), 'chest': rx(8 * up - 4 * e), 'neck': rx(8 * up + 6 * e), 'head': rx(10 * up + 5 * d), 'jaw': rx(-14 * up - 26 * d),
              'tongue': rx(-10 * d) * move(0, -1.1 * d, 0), 'frill_l': rz(25 * d), 'frill_r': rz(-18 * d), 'crab': move(0, 0, 1.2 * bump(t, .5, .62, .75)), 'reef': rx(3 * bump(t, .6, .68, .8))})
    q = legs(dict(p), (0, 0, 0)) if t < .001 else p
    a = {'arm_l': ry(30 * e), 'fore_l': ry(-18 * e), 'arm_r': ry(track(t, (0, 0), (.3, 50), (.62, 20), (.82, -74), (.90, -62), (1, -68))), 'fore_r': ry(-14 * d), 'hand_r': ry(-10 * d)}
    l = legs(dict(p)); 
    for b in ('arm_l', 'fore_l', 'hand_l', 'arm_r', 'fore_r', 'hand_r'): p[b] = blend({b: idle(0).get(b, Pose())}, {b: a.get(b, Pose())}, ramp(t, 0, .3))[b]
    if d > .02: p['lid_l'] = p['lid_r'] = size(d)
    return p
m.clip('death', 1.6, death)

def spawn(t):
    rise = track(t, (0, -5.6), (.42, 1.1), (.66, 0), (1, 0)); up = track(t, (0, 40), (.40, 30), (.66, -5), (.82, 1), (1, 0)); o = track(t, (0, 1), (.42, .9), (.66, 0), (1, 0)); hit = bump(t, .62, .70, .92)
    p = merge(idle(0), {'body': rx(up) * move(0, 1.2 * o, rise - .12 * hit) * size(track(t, (0, .35), (.3, 1), (1, 1))), 'tail1': rx(-up * .5), 'jaw': rx(-26 * o), 'frill_l': rz(-25 * o), 'frill_r': rz(25 * o), 'head': rx(8 * o - 4 * hit), 'crab': move(0, 0, 1.0 * bump(t, .62, .74, .9))})
    legs(p, (.4 * o, -.6 * o, 2.4 * o + min(rise, 0)), tilt=35 * o)
    s = 1.3 * max(bump(t, 0, .16, .40), bump(t, .60, .72, .90)); 
    if s > .06: p['splash'] = move(0, .9, 0) * size(track(t, (0, .4), (.4, 1), (.58, .5), (.95, 1.25)), track(t, (0, .4), (.4, 1), (.58, .5), (.95, 1.25)), s)
    return p
m.clip('spawn', 1.2, spawn)
m.done()
