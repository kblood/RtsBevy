"""Basilica: a cathedral of light. Cross of stained-glass roofs, two towers with floating points, a turning rose between them, white light over the crossing."""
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

RAIN = [RED, ORANGE, YELLOW, GREEN, BLUE, VIOLET]
TIP = {RED: '#ff7a5c', ORANGE: '#ffb04a', YELLOW: '#ffe97a', GREEN: '#7dffa8', BLUE: '#6fb4ff', VIOLET: '#cf8cff'}      # the roofs are paler towards the ridge
G = 1.1        # light of the large panes
m = Lean('basilica', 'Basilica', height=8.6, side='vit', about='A cathedral of light. Here the Rose Window is made, and here all colours become white.')
YC = 1.15; W = 1.15; EAVE, RIDGE = 2.55, 4.15; FRONT, BACK, SIDE = -2.55, 3.35, 3.2

m.bone('root', (0, 0, 0), (0, 0, .3))
m.bone('plinth', (0, 0, 0), (0, 0, .4), 'root')
m.bone('nave', (0, -1, .4), (0, -1, 1.4), 'root')
m.bone('choir', (0, 2.3, .4), (0, 2.3, 1.4), 'root')
m.bones_lr('arm', (2.2, YC, .4), (2.2, YC, 1.4), 'root')
for i, y in enumerate((-2.0, -.9, .3)): m.bone(f'roof{i}', (0, y, 3.5), (0, y, 4.1), 'root')
m.bones_lr('tower', (2.35, -2.6, .4), (2.35, -2.6, 2.4), 'root')
m.bones_lr('spire', (2.35, -2.6, 5.1), (2.35, -2.6, 6.1), 'root')
TILT = 22; RC = Vector((0, -2.98, 4.42)); AX = rx(TILT).q @ Vector((0, -1, 0))
m.bone('rose', RC, RC + AX * .6, 'root')
m.bone('star', (0, YC, 5.6), (0, YC, 6.6), 'root')
m.bone('halo', (0, YC, 5.6), (0, YC, 6.0), 'root')
m.bones_lr('butt', (3.1, -.7, .4), (3.1, -.7, 1.4), 'root')
m.bone('exit', (0, -4.2, 0), (0, -4.2, .3), 'root')
m.bone('lamp', (0, -3.3, 2.2), (0, -3.3, 2.5), 'root')

# ---- plinth: a cross with steps, and the ribbon that runs out of the door
def cross(z0, z1, g, color, **kw):
    o = [(-3.1 - g * .5, -3.35 - g), (3.1 + g * .5, -3.35 - g), (3.1 + g * .5, -1.9), (3.3 + g, -1.5), (3.3 + g, 2.5), (2.4, 3.4 + g), (-2.4, 3.4 + g), (-3.3 - g, 2.5), (-3.3 - g, -1.5), (-3.1 - g * .5, -1.9)]; n = len(o)
    m.raw([(x, y, z0) for x, y in o] + [(x, y, z1) for x, y in o], [list(range(n, 2 * n))] + [[i, (i + 1) % n, n + (i + 1) % n, n + i] for i in range(n)], 'plinth', color, **kw)
cross(0, .20, .30, CREAM); cross(.20, .28, .22, GOLD, metal=True); cross(.28, .42, .08, WHITE)
m.box('plinth', (0, -3.05, .36), (1.5, 1.2, .2), TEAM); m.box('plinth', (0, -3.52, .14), (1.5, .34, .29), TEAM)

# ---- walls: porcelain with pointed windows
def P(a, o, u, z): return Vector((o[0] + a[0] * u, o[1] + a[1] * u, z))
def window(bone, o, a, w, z0, z1, color, glow=G, frame=GOLD, edge=.09, thick=.16):
    """Pointed window; o its middle, a the way to the right seen from outside."""
    s = z1 - w * .85
    m.pane(bone, [P(a, o, -w / 2, z0), P(a, o, w / 2, z0), P(a, o, w / 2, s), P(a, o, w * .3, s + w * .5), P(a, o, 0, z1), P(a, o, -w * .3, s + w * .5), P(a, o, -w / 2, s)], color, edge, thick, frame, glow=glow)
m.box('nave', (0, -1.25, 1.5), (2 * W, 2.6, 2.2), WHITE)
m.box('choir', (0, 1.95, 1.5), (2 * W, 2.7, 2.2), WHITE)
m.box('arm_l', (2.12, YC, 1.5), (2.0, 2 * W, 2.2), WHITE, mirror=True)
def gable(bone, o, a, n):
    q = [P(a, o, -W, EAVE), P(a, o, W, EAVE), P(a, o, 0, RIDGE + .02)]; m.slab(bone, q, .24, WHITE)
gable('arm_l', (3.0, YC), (0, 1), 0); gable('arm_r', (-3.0, YC), (0, -1), 0); gable('choir', (0, 3.18), (-1, 0), 0)
window('arm_l', (3.13, YC), (0, 1), 1.35, .75, 3.35, BLUE); window('arm_r', (-3.13, YC), (0, -1), 1.35, .75, 3.35, RED); window('choir', (0, 3.31), (-1, 0), 1.35, .75, 3.35, VIOLET)
for k in (1, -1):
    for y, c in ((-1.35, YELLOW), (-.45, ORANGE if k < 0 else GREEN)): window('nave', (k * (W + .01), y), (0, k), .62, .8, 2.35, c)
    window('arm_l' if k > 0 else 'arm_r', (k * 2.15, YC - W - .01), (1, 0), .8, .8, 2.35, VIOLET if k > 0 else ORANGE)

# ---- glass roofs, cut along the valleys of the crossing
H = RIDGE - EAVE; OV = .16
def sl(k): return W * (1 - k) + (OV if k == 0 else 0), EAVE + H * k - (OV * H / W if k == 0 else 0)     # height share -> distance from the ridge, z
def slope(bone, along, k, a0, a1, valley, color, team=.30):
    """One bay on one side. along: 'f' front, 'b' back, 'l', 'r' arms; a0, a1 distances from the crossing (a0 = 0: ends in the valley)."""
    def pt(a, r, s):
        d, z = sl(r); a = max(a, d) if valley and a == a0 else a; d *= s
        return {'f': (d, YC - a, z), 'b': (-d, YC + a, z), 'l': (a, YC + d, z), 'r': (-a, YC - d, z)}[along]
    for r0, r1, c in ((0, team, TEAM), (team, 1, color)):
        q = [pt(a1, r0, k), pt(a0, r0, k), pt(a0, r1, k), pt(a1, r1, k)]
        if Vector(q[2]) == Vector(q[3]): q.pop()
        if (Vector(q[1]) - Vector(q[0])).cross(Vector(q[2]) - Vector(q[0])).z < 0: q.reverse()
        m.pane(bone, q, c, .065, .12, LEAD, .035, **({} if c == TEAM else dict(color2=TIP[c], shade=.06)))
L = YC - FRONT
for k in (1, -1):
    slope('roof0', 'f', k, 2.55, L, False, RED if k < 0 else VIOLET)
    slope('roof1', 'f', k, 1.45, 2.55, False, ORANGE if k < 0 else BLUE)
    slope('roof2', 'f', k, 0, 1.45, True, YELLOW if k < 0 else GREEN)
    slope('choir', 'b', k, 0, BACK - YC, True, BLUE if k < 0 else RED)
    slope('arm_l', 'l', k, 0, 1.95, True, GREEN if k < 0 else BLUE); slope('arm_l', 'l', k, 1.95, SIDE + .1, False, BLUE if k < 0 else VIOLET)
    slope('arm_r', 'r', k, 0, 1.95, True, YELLOW if k > 0 else RED); slope('arm_r', 'r', k, 1.95, SIDE + .1, False, ORANGE if k > 0 else RED)
for b, p, q in (('roof0', (0, FRONT, 0), (0, YC - 2.55, 0)), ('roof1', (0, YC - 2.55, 0), (0, YC - 1.45, 0)), ('roof2', (0, YC - 1.45, 0), (0, YC, 0)), ('choir', (0, YC, 0), (0, BACK, 0)), ('arm_l', (0, YC, 0), (SIDE + .1, YC, 0)), ('arm_r', (0, YC, 0), (-SIDE - .1, YC, 0))):
    z = Vector((0, 0, RIDGE + .06)); m.tube([Vector(p) + z, Vector(q) + z], .09, GOLD, b, seg=4, metal=True)

# ---- the front: door, towers with floating points, the rose
window('nave', (0, -2.72), (1, 0), 1.5, .42, 2.75, '#fff6dc', 3, GOLD, .15, .34)
m.box('nave', (0, -2.78, 1.3), (.09, .5, 1.75), GOLD, metal=True)
for s, k in (('_l', 1), ('_r', -1)):
    x, y, b = k * 2.35, -2.6, 'tower' + s
    m.box(b, (x, y, .62), (1.42, 1.42, .4), CREAM); m.box(b, (x, y, 2.55), (1.14, 1.14, 3.5), WHITE, taper=.88)
    m.box(b, (x, y, 4.36), (1.3, 1.3, .2), GOLD, metal=True)
    for dx in (1, -1):
        for dy in (1, -1): m.octa(b, (x + .52 * dx, y + .52 * dy, 4.6), .16, .2, .7, WHITE, 4)
    m.octa(b, (x, y, 4.62), .3, .15, .35, '#fff6dc', 4, glow=3)
    m.slab(b, [(x - .33, y - .66, 1.9), (x, y - .68, 1.5), (x + .33, y - .66, 1.9), (x + .33, y - .60, 3.95), (x - .33, y - .60, 3.95)], .1, TEAM)
    window(b, (x + k * .565, y), (0, k), .5, 1.6, 3.7, [BLUE, RED][k < 0], G)
    b = 'spire' + s
    m.lathe(b, (x, y, 0), [(.60, 5.12), (.72, 5.22), (.66, 5.36)], GOLD, seg=4, rot=None, metal=True)
    for i in range(4):     # four panes that lean together
        a0, a1 = pi / 2 * i, pi / 2 * (i + 1); q = [(x + .62 * cos(a0), y + .62 * sin(a0), 5.36), (x + .62 * cos(a1), y + .62 * sin(a1), 5.36), (x, y, 8.1)]
        m.pane(b, q, ([BLUE, VIOLET] if k > 0 else [ORANGE, RED])[i % 2], .07, .08, LEAD, .03, glow=G)
    m.octa(b, (x, y, 8.15), .16, .22, .45, GOLD, 4, metal=True)
Q = AX.to_track_quat('Z', 'Y')
def R(r, a, h=0): return RC + Q @ Vector((r * cos(a), r * sin(a), h))
rot = Pose(Q)
m.lathe('rose', RC, [(1.40, -.10), (1.40, .06)], LEAD, seg=24, rot=rot)
m.lathe('rose', RC, [(.3, -.30), (.5, -.22), (.5, -.05)], GOLD, seg=8, rot=rot, metal=True)
for i in range(6):          # the back shows glass as well
    a = pi / 3 * i; m.slab('rose', [R(.55, a + .25, -.11), R(1.3, a + .42, -.11), R(1.36, a, -.11), R(1.3, a - .42, -.11), R(.55, a - .25, -.11)], .08, RAIN[i])
m.hoop('rose', RC, 1.50, .24, .36, GOLD, 24, rot, metal=True)
for i in range(12):
    a = pi / 6 * i; h = .085; c = RAIN[i % 6]
    m.slab('rose', [R(.56, a - .19, h), R(.92, a - .22, h), R(1.18, a - .19, h), R(1.34, a, h), R(1.18, a + .19, h), R(.92, a + .22, h), R(.56, a + .19, h)], .10, c, glow=G)
m.lathe('rose', RC, [(.46, 0), (.46, .16), (.28, .24)], GOLD, seg=12, rot=rot, metal=True)
m.lathe('rose', RC, [(.30, .1), (.30, .27), (.12, .36)], '#fff6dc', seg=12, rot=rot, glow=3)

# ---- above the crossing: white light in a halo
m.octa('star', (0, YC, 5.75), .52, 1.05, 2.3, '#fff6dc', 6, glow=3)
m.hoop('halo', (0, YC, 5.6), 1.08, .2, .16, GOLD, 18, metal=True); m.hoop('halo', (0, YC, 5.6), 1.27, .2, .22, TEAM, 18)
for i in range(6):
    a = pi / 3 * i; m.octa('halo', (1.42 * cos(a), YC + 1.42 * sin(a), 5.6), .17, .28, .5, RAIN[i], 4, glow=G)

# ---- pinnacles that hold the walls with arcs
for x, y, tx, ty in ((3.05, -.75, W, -.9), (2.5, 3.1, W, 2.6)):
    m.box('butt_l', (x, y, 1.35), (.5, .5, 1.9), WHITE, taper=.8, mirror=True); m.box('butt_l', (x, y, 2.38), (.56, .56, .14), GOLD, metal=True, mirror=True)
    for s in (1, -1): m.octa('butt_l' if s > 0 else 'butt_r', (s * x, y, 2.85), .24, .3, .95, WHITE, 4)
    m.tube([(x - .1, y, 1.95), (lerp(x, tx, .5), lerp(y, ty, .5), 2.38), (tx, ty, 2.5)], [.13, .12, .12], CREAM, 'butt_l', seg=4, mirror=True)

# ================= motion =================
def base(t, turn, n=1, k=1.0, lift=0.0):
    b = wave(t, 0, n)
    return {'rose': Pose(Quaternion(AX, math.radians(turn))) * move(0, 0, .04 * k * wave(t, .2, n) - .04 * k * wave(0, .2, n)), 'halo': rz(-turn / 3) * move(0, 0, .10 * k * b + lift * .5),
            'star': move(0, 0, .14 * k * wave(t, 0, n) + lift) * rz(turn / 3), 'spire_l': move(0, 0, .09 * k * b + lift * .4), 'spire_r': move(0, 0, -.09 * k * b + lift * .4)}
def idle(t): return base(t, 180 * t)
def work(t):
    """The rose turns fast, points and star rise on their light, the coloured roofs ripple as if an organ played."""
    p = base(t, 360 * t, 1, 1.4, .30 * sin(pi * t) ** 2 * 1.6)
    for i in range(3): p[f'roof{i}'] = move(0, 0, .16 * max(0, wave(t, -.12 * i, 2)) ** 2) if 0 < t < 1 else Pose()
    s = 1 + .16 * sin(pi * t * 3) ** 2; p['star'] = p['star'] * size(s, s, 1 + .22 * sin(pi * t * 3) ** 2)
    k = sin(pi * t) ** 2          # it leans out and shows its face to the sky, as if it would fly off
    p['rose'] = move(0, -.35 * k, .25 * k) * rx(24 * k) * p['rose'] * size(1 + .05 * sin(pi * t * 3) ** 2)
    return p
ORDER = [('plinth', 0, .16, (0, 0, -.4), 0), ('nave', .10, .34, (0, -5, 2), 50), ('choir', .14, .38, (0, 5, 3), -60), ('arm_l', .18, .44, (5, 1, 2), 80), ('arm_r', .22, .48, (-5, 1, 2), -80),
         ('butt_l', .30, .52, (4, -2, 1), 120), ('butt_r', .34, .56, (-4, -2, 1), -120), ('tower_l', .34, .62, (3, -4, 3), 160), ('tower_r', .39, .67, (-3, -4, 3), -160),
         ('roof2', .48, .68, (1, 0, 5), 90), ('roof1', .53, .73, (-2, -1, 5), -90), ('roof0', .58, .78, (2, -2, 5), 90),
         ('spire_l', .64, .85, (3, -1, 4), 270), ('spire_r', .69, .89, (-3, -1, 4), -270), ('rose', .72, .94, (0, -4, 3), 0), ('halo', .80, .96, (0, 0, 3), 240), ('star', .84, 1.0, (0, 0, 4), 180)]
def build(t):
    p = {}
    for b, a, e, o, turn in ORDER:
        k = ramp(t, a, e); u = 1 - k; s = lerp(.12, 1, k) * ramp(t, a, a + .05)
        if b == 'plinth': p[b] = size(max(k, .001), None, max(k, .001)); continue
        p[b] = move(o[0] * u, o[1] * u, o[2] * u + .9 * sin(pi * k) * (1 if o[2] < 4 else 0)) * rz(turn * u) * ry(30 * u * (1 if turn > 0 else -1)) * size(s)
        if b == 'rose': p[b] = move(o[0] * u, o[1] * u, o[2] * u) * Pose(Quaternion(AX, math.radians(360 * u))) * size(s)
    return p
def fall(t, a, d): k = clamp((t - a) / d); return k * k          # speeds up as it falls
def death(t):
    """The light goes out first; then points, rose and roofs drop, the walls break outwards."""
    p = {}; f = fall(t, .10, .32); g = 1 - ramp(t, 0, .16)
    p['star'] = move(0, 0, -5.0 * fall(t, .06, .30)) * ry(80 * f) * size(max(.001, .25 + .75 * g + .5 * bump(t, 0, .06, .12)))
    f = fall(t, .12, .34); p['halo'] = move(.8 * f, -1.0 * f, -3.6 * f - 1.35 * fall(t, .46, .25)) * ry(24 * f) * rx(18 * f)
    f = fall(t, .16, .36); h = ramp(t, .16, .52); p['spire_l'] = move(.5 * h, -.5 * h, -4.55 * f) * ry(82 * h) * rx(24 * h); f = fall(t, .24, .36); h = ramp(t, .24, .60); p['spire_r'] = move(-.4 * h, .6 * h, -4.6 * f) * ry(-84 * h) * rx(-28 * h)
    f = fall(t, .20, .40); p['rose'] = move(0, -.75 * f, -3.85 * f) * rx(62 * f) * rz(16 * f)
    for i, (x, y) in enumerate(((34, 1), (-42, -1), (26, 1))): f = fall(t, .26 + .06 * i, .34); p[f'roof{i}'] = move(1.0 * y * f, -.3 * f, -2.3 * f) * ry(x * f) * rz((28, -34, 20)[i] * f) * size(1, 1, 1 - .3 * f)
    for s, k, a in (('_l', 1, .40), ('_r', -1, .46)):
        f = fall(t, a, .46); p['tower' + s] = (move(-.5 * f, .3 * f, .4 * f) * ry(80 * f) * rz(-14 * f) * size(1, 1, 1 - .25 * f)) if k > 0 else (move(.1 * f, .2 * f, -.25 * f) * ry(-9 * f) * rx(10 * f) * size(1, 1, 1 - .66 * f))
        f = fall(t, a - .04, .44); p['arm' + s] = move((-.1, .3)[k < 0] * k * f, (.5, .1)[k < 0] * f, .15 * f) * ry((24, 62)[k < 0] * k * f) * rz((-22, 16)[k < 0] * f) * size(1, 1, 1 - (.66, .50)[k < 0] * f); p['butt' + s] = move(0, 0, -.2 * f) * ry(20 * k * f) * rz(20 * f) * size(1, 1, 1 - .6 * f)
    f = fall(t, .38, .46); p['nave'] = size(1, 1, 1 - .74 * f) * rx(3 * f); p['choir'] = move(.2 * f, .25 * f, 0) * rx(24 * f) * rz(12 * f) * size(1, 1, 1 - .62 * f)
    return p
m.clip('idle', 6.0, idle); m.clip('work', 3.0, work); m.clip('build', 3.0, build); m.clip('death', 1.5, death)
m.done()
