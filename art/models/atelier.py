"""Atelier: a glass workshop. A slanting studio window, a gold crook with a hoop of hanging glass, and a table where a tube of mirrors is made."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *


class Lean(Model):       # thrifty shapes: flat ends without a middle point, sharp boxes, and flat glass in a frame
    def raw(self, verts, faces, weights, color, **kw):
        n = getattr(self, 'ends', 0); self.ends = 0
        if n:
            b = len(verts) - 1 - n; faces = [list(range(n, 0, -1))] + faces[n:-n] + [list(range(b, b + n))]
            faces = [[i - 1 for i in f] for f in faces]; verts = verts[1:-1]; weights = weights if isinstance(weights, str) else weights[1:-1]
        super().raw(verts, faces, weights, color, **kw)
    def lathe(self, bone, at, profile, color, seg=12, **kw):
        self.ends = seg; super().lathe(bone, at, profile, color, seg=seg, **kw)
    def tube(self, path, radii, color, bones, seg=6, **kw):
        self.ends = seg if kw.get('cap', True) else 0; super().tube(path, radii, color, bones, seg=seg, **kw)
    def box(self, bone, at, size3, color, rot=None, taper=1.0, **kw):
        q = rot.q if rot else Quaternion(); x, y, z = (s / 2 for s in size3); k = taper
        self.raw([Vector(at) + q @ Vector(p) for p in ((-x, -y, -z), (x, -y, -z), (x, y, -z), (-x, y, -z), (-x * k, -y * k, z), (x * k, -y * k, z), (x * k, y * k, z), (-x * k, y * k, z))],
                 [[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], bone, color, **kw)
    def slab(self, bone, pts, thick, color, **kw):
        """Flat polygon in space, points counter-clockwise seen from outside, `thick` through both ways."""
        p = [Vector(a) for a in pts]; n = len(p); no = Vector()
        for a, b in zip(p, p[1:] + p[:1]): no += (a - p[0]).cross(b - p[0])
        no = no.normalized() * thick / 2
        self.raw([a + no for a in p] + [a - no for a in p], [list(range(n)), list(range(2 * n - 1, n - 1, -1))] + [[n + i, n + (i + 1) % n, (i + 1) % n, i] for i in range(n)], bone, color, **kw)
    def pane(self, bone, pts, color, edge=.07, thick=.10, frame='#2b2e3c', out=.05, **kw):
        """Glass in its lead: a dark slab, and a smaller, slightly thicker one of glass."""
        p = [Vector(a) for a in pts]; c = sum(p, Vector()) / len(p); inner = []
        for i, a in enumerate(p):       # move every corner inwards by `edge` from both of its sides
            u, w = (p[i - 1] - a).normalized(), (p[(i + 1) % len(p)] - a).normalized(); s = max(u.cross(w).length, .35)
            inner.append(a + (u + w) * edge / s)
        self.slab(bone, p, thick, frame, metal=frame != '#2b2e3c'); self.slab(bone, inner, thick + out * 2, color, **kw)
    def octa(self, bone, at, r, lo, hi, color, seg=6, **kw):
        """Crystal: points `lo` below and `hi` above its girdle."""
        x, y, z = at; v = [(x, y, z - lo)] + [(x + r * cos(2 * pi * i / seg), y + r * sin(2 * pi * i / seg), z) for i in range(seg)] + [(x, y, z + hi)]
        self.raw(v, [[0, 1 + (i + 1) % seg, 1 + i] for i in range(seg)] + [[1 + i, 1 + (i + 1) % seg, seg + 1] for i in range(seg)], bone, color, **kw)
    def hoop(self, bone, at, r, w, h, color, seg=16, rot=None, **kw):
        """Ring with a square section: r middle radius, w width, h height."""
        q = rot.q if rot else Quaternion(); at = Vector(at); v = []
        for i in range(seg):
            a = 2 * pi * i / seg
            v += [at + q @ Vector((k * cos(a), k * sin(a), z)) for k, z in ((r - w / 2, -h / 2), (r + w / 2, -h / 2), (r + w / 2, h / 2), (r - w / 2, h / 2))]
        self.raw(v, [[4 * i + k, 4 * ((i + 1) % seg) + k, 4 * ((i + 1) % seg) + (k + 1) % 4, 4 * i + (k + 1) % 4] for i in range(seg) for k in range(4)][::1], bone, color, **kw)


WHITE, CREAM, GOLD, LEAD = '#f4f1ea', '#d9d4cc', '#e8b64a', '#2b2e3c'
RED, ORANGE, YELLOW, GREEN, BLUE, VIOLET = '#ff4438', '#ff8a2a', '#ffd23e', '#3fe07a', '#3f8cff', '#b05cff'

G = 1.1; PALE, DEEP, MIRROR, LAMP = '#d08cff', '#7a3cf0', '#a9cfe6', '#fff0c8'
m = Lean('atelier', 'Atelier', height=6.0, side='vit', about='Glass is cut, ground and hung up to dry in the light. Facets and Kaleidos are made at its table.')

m.bone('root', (0, 0, 0), (0, 0, .3))
m.bone('floor', (0, 0, 0), (0, 0, .3), 'root')
m.bone('shed', (0, 1.5, .3), (0, 1.5, 1.3), 'root')
m.bone('roof', (0, 1.4, 2.6), (0, 1.4, 3.1), 'root')
m.bone('roof_b', (1.0, 1.4, 2.6), (1.0, 1.4, 3.1), 'roof')
m.bone('crook', (0, 2.45, .3), (0, 2.45, 2.3), 'root')
HY, TY = -.55, -1.5          # middle of the hoop and of the table
HC = (0, HY, 4.45); HR = 1.82; NP = 6
m.bone('hoop', (0, HY, 5.2), (0, HY, 5.7), 'crook')
PA = [2 * pi * i / NP - pi / 2 + pi / 6 for i in range(NP)]
for i, a in enumerate(PA): m.bone(f'p{i}', (HR * cos(a), HY + HR * sin(a), 4.4), (HR * cos(a), HY + HR * sin(a), 4.7), 'hoop')
m.bone('table', (0, TY, .3), (0, TY, .8), 'root')
m.bones_lr('arm', (1.25, TY, 1.15), (.4, TY, 1.9), 'table')
m.bone('piece', (0, TY, 1.75), (0, TY, 2.2), 'table')
m.bone('spark', (0, TY, 1.75), (0, TY, 2.0), 'piece', hidden=True)
m.bone('rack', (0, .2, .3), (0, .2, .8), 'root')
m.bone('exit', (0, -3.3, 0), (0, -3.3, .3), 'root')
m.bone('lamp', (0, TY, 2.4), (0, TY, 2.7), 'root')

# ---- floor: eight-sided stage with a step
def stage(z0, z1, r, color, **kw):
    c = .45; o = [(-r + r * c, -r), (r - r * c, -r), (r, -r + r * c), (r, r - .5), (r - .5, r), (-r + .5, r), (-r, r - .5), (-r, -r + r * c)]; n = 8
    m.raw([(x, y, z0) for x, y in o] + [(x, y, z1) for x, y in o], [list(range(n, 2 * n))] + [[i, (i + 1) % n, n + (i + 1) % n, n + i] for i in range(n)], 'floor', color, **kw)
stage(0, .16, 2.68, CREAM); stage(.16, .23, 2.6, GOLD, metal=True); stage(.23, .34, 2.48, WHITE)
m.box('floor', (0, -2.42, .19), (1.3, .5, .34), TEAM); m.lathe('floor', (0, TY, 0), [(1.32, .33), (1.32, .39)], TEAM, seg=12); m.box('floor', (0, -2.1, .35), (1.3, .6, .07), TEAM)

# ---- shed with one great slanting window: the north light of every workshop
X, Y0, Y1, Z0, Z1 = 2.1, .55, 2.35, 1.55, 3.75
m.raw([(-X, Y0, .3), (X, Y0, .3), (X, Y1, .3), (-X, Y1, .3), (-X, Y0, Z0), (X, Y0, Z0), (X, Y1, Z1), (-X, Y1, Z1)], [[4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], 'shed', WHITE)
for k in (1, -1): m.pane('shed', [(k * (X + .02), (Y0 + .35, Y1 - .3)[k < 0], .7), (k * (X + .02), (Y1 - .3, Y0 + .35)[k < 0], .7), (k * (X + .02), (Y1 - .3, Y0 + .35)[k < 0], (2.85, 1.45)[k < 0]), (k * (X + .02), (Y0 + .35, Y1 - .3)[k < 0], (1.45, 2.85)[k < 0])], VIOLET, .1, .14, GOLD, glow=G)
A, B = Vector((0, Y0 - .15, Z0 - .02)), Vector((0, Y1 + .1, Z1 + .20)); NX, NY = 4, 3
TINT = [[DEEP, DEEP, VIOLET, DEEP], [VIOLET, DEEP, DEEP, DEEP], [DEEP, VIOLET, DEEP, VIOLET]]
def on(u, v): q = A.lerp(B, v); return Vector((lerp(-X - .1, X + .1, u), q.y, q.z + .06))
for i in range(NX):
    for j in range(NY):
        c = TINT[j][i]; m.pane('roof_b' if i > 1 else 'roof', [on(i / NX, j / NY), on((i + 1) / NX, j / NY), on((i + 1) / NX, (j + 1) / NY), on(i / NX, (j + 1) / NY)], c, .06, .14, LEAD, .03, **(dict(glow=G) if c == VIOLET else {}))
for b, u0, u1 in (('roof', -.02, .5), ('roof_b', .5, 1.02)): m.tube([on(u0, 1.01), on(u1, 1.01)], .13, GOLD, b, seg=4, metal=True); m.tube([on(u0, 0), on(u1, 0)], .10, GOLD, b, seg=4, metal=True)
for k in (0, 1): m.tube([on(k, 0), on(k, 1)], .10, TEAM, 'roof_b' if k else 'roof', seg=4)

for k in (1, -1):
    m.lathe('shed', (k * 1.08, Y1 - .02, 2.0), [(.72, 0), (.72, .12)], GOLD, seg=10, rot=rx(90), metal=True)
    m.lathe('shed', (k * 1.08, Y1 - .02, 2.0), [(.56, .05), (.56, .17)], VIOLET, seg=10, rot=rx(90), glow=G)
for k in (1, -1): m.octa('roof_b' if k > 0 else 'roof', (k * (X + .1), Y1 + .12, Z1 + .5), .2, .3, .6, TEAM, 4)
# ---- a shepherd's crook of gold carries the hoop with the finished pieces
m.tube([(0, 2.5, .3), (0, 2.55, 2.5), (0, 2.45, 4.4), (0, 1.9, 5.4), (0, .9, 5.85), (0, .1, 5.8), (0, HY, 5.45)], [.2, .17, .15, .14, .13, .12, .10], GOLD, 'crook', seg=6, metal=True)
m.octa('crook', (0, HY, 5.4), .22, .3, .25, LAMP, 4, glow=3)
m.hoop('hoop', HC, HR, .13, .12, GOLD, 18, metal=True); m.hoop('hoop', HC, HR + .12, .11, .17, TEAM, 18)
for i in range(3):
    a = PA[2 * i]; m.tube([(0, HY, 5.2), (HR * cos(a), HY + HR * sin(a), 4.48)], .045, LEAD, 'hoop', seg=3)
SH = {'disc': [(.46 * cos(i * pi / 5), .46 * sin(i * pi / 5) - .46) for i in range(10)], 'diamond': [(0, -1.35), (.45, -.68), (0, 0), (-.45, -.68)], 'tri': [(-.6, -1.0), (.6, -1.0), (0, 0)],
      'drop': [(0, 0), (-.30, -.55), (-.40, -.92), (-.2, -1.22), (.2, -1.22), (.40, -.92), (.30, -.55)], 'hex': [(.52 * cos(i * pi / 3 + pi / 6), .52 * sin(i * pi / 3 + pi / 6) - .52) for i in range(6)], 'kite': [(0, -1.4), (.42, -.42), (0, 0), (-.42, -.42)]}
for i, (s, c, d) in enumerate((('disc', YELLOW, .35), ('diamond', BLUE, .5), ('hex', GREEN, .3), ('drop', RED, .4), ('tri', ORANGE, .35), ('kite', VIOLET, .5))):
    a = PA[i]; o = Vector((HR * cos(a), HY + HR * sin(a), 4.4 - d)); u = Vector((1.45, 0, 0)); up = Vector((0, .52, 1.32))      # all look to the front, leaning back
    m.pane(f'p{i}', [o + u * x + up * z for x, z in SH[s]], c, .075, .12, GOLD, .035, glow=G)
    m.tube([o + Vector((0, 0, d)), o - Vector((0, 0, .05))], .04, LEAD, f'p{i}', seg=3); m.octa(f'p{i}', (o.x, o.y, 4.4), .13, .14, .14, GOLD, 4, metal=True)
    e = o + up * {'disc': -.46, 'diamond': -.68, 'hex': -.52, 'drop': -.8, 'tri': -.68, 'kite': -.52}[s]; no = u.cross(up).normalized()      # a cut star in the middle
    m.raw([e + no * .17] + [e + no * .09 + (u * cos(k * pi / 4) + up * sin(k * pi / 4)) * (.27 if k % 2 == 0 else .11) for k in range(8)], [[0, 1 + k, 1 + (k + 1) % 8] for k in range(8)], f'p{i}', LAMP, glow=G)

# ---- work table: a round stone, two gold arms, and the turning tube with its three mirrors
m.lathe('table', (0, TY, 0), [(.80, .3), (.55, .5), (.55, .85), (1.05, 1.0), (1.05, 1.14)], WHITE, seg=10); m.lathe('table', (0, TY, 0), [(1.12, 1.02), (1.12, 1.10)], GOLD, seg=10, metal=True)
m.lathe('table', (0, TY, 0), [(.6, 1.12), (.5, 1.22)], VIOLET, seg=8, glow=3)
for i in range(3):
    a = 2 * pi * i / 3 - pi / 2; b = a + 2 * pi / 3; C = Vector((0, TY, 0)); f = lambda q, r, z: C + Vector((r * cos(q), r * sin(q), z))
    m.pane('piece', [f(a, .62, 1.45), f(b, .62, 1.45), f(b, .62, 2.6), f(a, .62, 2.6)], MIRROR, .08, .09, GOLD, .03, metal=True)
m.octa('piece', (0, TY, 2.1), .30, .5, .85, LAMP, 5, glow=3)
for s, k in (('_l', 1), ('_r', -1)):
    m.octa('table', (k * 1.25, TY, 1.15), .24, .25, .25, GOLD, 6, metal=True)
    m.tube([(k * 1.25, TY, 1.15), (k * 1.45, -.98, 1.85), (k * 1.05, -1.02, 2.35), (k * .72, -1.0, 2.1)], [.11, .10, .08, .05], GOLD, 'arm' + s, seg=4, metal=True)
    m.octa('arm' + s, (k * .70, -1.0, 2.05), .12, .16, .1, VIOLET, 4, glow=3)
for i in range(6):
    a = i * pi / 3; q = Vector((cos(a), sin(a), 0)); m.octa('spark', tuple(Vector((0, TY, 1.8 + .25 * (i % 2))) + q * .75), .10, .12, .12, LAMP, 4, glow=3)

# ---- racks: raw sheets leaning side by side
for k, cs in ((1, (PALE, MIRROR, DEEP)), (-1, (DEEP, PALE, MIRROR))):
    m.box('rack', (k * 2.1, -.35, .45), (.75, 1.5, .22), GOLD, metal=True)
    for i, c in enumerate(cs):
        y = -.85 + i * .48; h = (1.05, 1.35, 1.6)[i]
        m.pane('rack', [(k * 2.1 - .36, y, .5), (k * 2.1 + .36, y, .5), (k * 2.1 + .36, y + .28 * h, .5 + h), (k * 2.1 - .36, y + .28 * h, .5 + h)], c, .06, .1, LEAD, .02)

# ================= motion =================
def swing(t, k, n=1): return {f'p{i}': rx(k * 5 * wave(t, i / 6, n)) * ry(k * 5 * wave(t, i / 6 + .25, n)) for i in range(NP)}
def idle(t):
    b = wave(t)
    return merge(swing(t, 1), {'hoop': rz(9 * b) * move(0, 0, .03 * b), 'piece': rz(120 * t) * move(0, 0, .06 * b), 'arm_l': ry(3 * b), 'arm_r': ry(3 * b)})
def work(t):
    """The hoop goes round like a merry-go-round, the arms strike the tube in turn and it spits light."""
    l, r = max(0, wave(t, 0, 2)) ** 2, max(0, -wave(t, 0, 2)) ** 2; h = max(l, r)
    p = merge(swing(t, 1.4, 2), {'hoop': rz(360 * t), 'piece': rz(360 * t) * move(0, 0, .12 * sin(pi * t * 2) ** 2) * size(1 + .07 * h), 'arm_l': ry(-20 * l) * rz(8 * wave(t)), 'arm_r': ry(20 * r) * rz(8 * wave(t))})
    o = {f'p{i}': rx(-16 * sin(PA[i])) * ry(16 * cos(PA[i])) for i in range(NP)}          # thrown outwards by the turning
    out = {b: rz(-360 * t) * q for b, q in blend({}, o, sin(pi * t) ** 2).items()}      # they keep their faces to the front
    if h > .02: p['spark'] = rz(200 * t) * size(.5 + 1.0 * h)
    return merge(p, out)
ORDER = [('floor', 0, .18, (0, 0, -.35), 0), ('shed', .10, .36, (0, 5, 2), 70), ('rack', .22, .46, (-5, -1, 2), -90), ('table', .26, .48, (3, -4, 2), 180), ('roof', .34, .60, (1, 3, 4), -120), ('crook', .44, .68, (4, 2, 2), 120), ('arm_l', .48, .62, (2, 0, 2), 90), ('arm_r', .52, .66, (-2, 0, 2), -90), ('hoop', .60, .78, (0, 0, 2.5), -240), ('piece', .82, 1.0, (0, 0, 3), 360)] + [(f'p{i}', .66 + .035 * i, .82 + .036 * i, (2.6 * cos(PA[i]), 2.6 * sin(PA[i]), 1.5), 200) for i in range(NP)]
def build(t):
    p = {}
    for b, a, e, o, turn in ORDER:
        k = ramp(t, a, e); u = 1 - k; s = max(.001, lerp(.12, 1, k) * ramp(t, a, a + .05))
        p[b] = size(max(k, .001)) if b == 'floor' else move(o[0] * u, o[1] * u, o[2] * u + .6 * sin(pi * k)) * rz(turn * u) * ry(24 * u) * size(s)
    return merge(p, swing(0, 1))          # ends exactly as idle begins
def fall(t, a, d): k = clamp((t - a) / d); return k * k
def death(t):
    """The crook bends, the hoop with all its glass crashes on the table, the great window caves in."""
    f = fall(t, .05, .42); p = {'crook': rx(-10 * bump(t, 0, .1, .3)) * move(0, .1 * f, 0) * size(1, 1, 1 - .80 * fall(t, .10, .50)), 'hoop': ry(20 * bump(t, .05, .3, .6)) * rz(40 * f)}
    c = fall(t, .10, .50); p['hoop'] = p['hoop'] * move(0, -.3 * c, 0)
    for i in range(NP):
        a = PA[i]; g = fall(t, .12 + .04 * (i * 5 % 6), .30); p[f'p{i}'] = move(.7 * cos(a) * g, .35 * sin(a) * g, (-2.9, -2.2, -.6, -2.2, -.6, -2.9)[i] * g) * rx(-70 * sin(a) * g) * ry(70 * cos(a) * g) * rz(50 * g)
    g = fall(t, .22, .4); p['roof'] = move(-.55 * g, -.35 * g, -1.75 * g) * rx(58 * g) * ry(-17 * g) * rz(16 * g); s = 1 - .86 * g; p['shed'] = size(1, 1, s)
    g = fall(t, .16, .46); p['roof_b'] = move(1.35 * g, -1.42 * g, -1.63 * g) * ry(9 * g) * Pose(Quaternion((0, -.774, .633), math.radians(-52 * g)))
    g = fall(t, .30, .4); p['table'] = size(1, 1, 1 - .5 * g) * ry(-6 * g); p['piece'] = move(.5 * g, -.6 * g, -.7 * g) * rx(-80 * -g) * rz(30 * g); p['arm_l'] = ry(50 * g); p['arm_r'] = ry(-60 * g)
    p['rack'] = size(1, 1, 1 - .6 * fall(t, .35, .4)) * rx(-5 * g)
    return merge(swing(0, 1 - g), p)
m.clip('idle', 4.0, idle); m.clip('work', 3.0, work); m.clip('build', 3.0, build); m.clip('death', 1.5, death)
m.done()
