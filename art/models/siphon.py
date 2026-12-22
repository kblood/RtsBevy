"""Siphon: the worker of the Brine. A sea snail with the trunk of an elephant and a turban shell; plants itself and becomes a Reef."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *


class Lean(Model):       # thrifty shapes: small things get few sides, flat ends are one polygon, `coat` paints a skin by rows and sides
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
    def spike(self, bone, base, tip, r, color, seg=4, flat=1.0, **kw):
        a, b = Vector(base), Vector(tip); d = (b - a).normalized(); s = (Vector((1, 0, 0)) if abs(d.x) < .9 else Vector((0, 1, 0))); s = (s - d * s.dot(d)).normalized(); u = d.cross(s)
        self.raw([a + s * r * cos(2 * pi * i / seg) + u * r * flat * sin(2 * pi * i / seg) for i in range(seg)] + [b], [[i, (i + 1) % seg, seg] for i in range(seg)], bone, color, **kw)
    def coat(self, rows, weights, paint, caps=(None, None), **kw):
        """rows of points; paint(row, side) -> colour or None for no face; weights: a bone or a function(row) -> {bone: weight}."""
        n = len(rows[0]); g = {}
        for i in range(len(rows) - 1):
            for j in range(n):
                c = paint(i, j)
                if c: g.setdefault(c, []).append([(i, j), (i, (j + 1) % n), (i + 1, (j + 1) % n), (i + 1, j)])
        if caps[0]: g.setdefault(caps[0], []).append([(0, j) for j in reversed(range(n))])
        if caps[1]: g.setdefault(caps[1], []).append([(len(rows) - 1, j) for j in range(n)])
        for c, fs in g.items():
            ix = {}
            for f in fs:
                for k in f: ix.setdefault(k, len(ix))
            w = weights if isinstance(weights, str) else [weights(i) for i, _ in ix]
            self.raw([rows[i][j] for i, j in ix], [[ix[k] for k in f] for f in fs], w, c, **kw)
    def loft(self, weights, at, L, W, stations, paint, seg=8, caps=(None, None), **kw):
        """Along L: stations (s, half width along W, half thickness, shift along W, shift along the thickness)."""
        at, L = Vector(at), Vector(L).normalized(); W = Vector(W); W = (W - L * W.dot(L)).normalized(); N = L.cross(W); rows = []
        for st in stations:
            s, hw, hn, ow, on = tuple(st) + (0,) * (5 - len(st)); c = at + L * s + W * ow + N * on
            rows.append([c + W * hw * cos(2 * pi * j / seg) + N * hn * sin(2 * pi * j / seg) for j in range(seg)])
        self.coat(rows, weights, paint if callable(paint) else (lambda i, j: paint), caps, **kw)


CORAL, TEAL, VIOLET, SAND, SPOT = '#ff7d6b', '#1f9e9a', '#4b2f7a', '#f0d9ae', '#7dfff0'
m = Lean('siphon', 'Siphon', height=1.1, side='brine', about='Sea snail that sucks up salt, carries building spawn and becomes a Reef.')

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('body', (0, .05, .10), (0, .05, .35), 'root')
m.bone('mid', (0, .05, .10), (0, .05, .25), 'body')
m.bone('front', (0, -.30, .08), (0, -.55, .08), 'body')
m.bone('tail', (0, .36, .08), (0, .75, .05), 'body')
m.bone('shell', (0, .16, .22), (0, .22, .70), 'body')
m.bone('head', (0, -.34, .22), (0, -.50, .48), 'front')
m.bones_lr('eye', (.15, -.50, .46), (.25, -.58, .72), 'head')
P = [Vector(p) for p in ((0, -.46, .44), (0, -.60, .68), (0, -.78, .88), (0, -1.00, .93), (0, -1.18, .80), (0, -1.26, .66))]
for i in range(4): m.bone(f's{i + 1}', P[i], P[i + 1], f's{i}' if i else 'head')
m.bone('gulp', P[0], P[0] + Vector((0, 0, .1)), 'root', hidden=True)
m.bone('jet', P[5], P[5] + Vector((0, -.1, -.1)), 's4', hidden=True)
m.bone('load', (0, .60, .16), (0, .60, .40), 'tail', hidden=True)
m.bone('coral', (0, .10, 0), (0, .10, .3), 'root', hidden=True)

# ---- foot: a broad slug with a wavy coral hem
F = [(-.70, .10, .08), (-.62, .27, .16), (-.44, .31, .24), (-.24, .37, .26), (-.02, .36, .34), (.20, .39, .36), (.42, .31, .27), (.62, .23, .15), (.86, .04, .05)]
def ring(y, w, h): return [Vector(p) for p in ((w, y, .055), (w * .72, y, 0), (-w * .72, y, 0), (-w, y, .055), (-w * .74, y, h * .62), (-w * .36, y, h), (w * .36, y, h), (w * .74, y, h * .62))]
def fw(i):
    y = F[i][0]
    if y < -.02: k = ramp(-y, .02, .45); return {'mid': 1 - k + 1e-6, 'front': k + 1e-6}
    k = ramp(y, .2, .6); return {'mid': 1 - k + 1e-6, 'tail': k + 1e-6}
m.coat([ring(*f) for f in F], fw, lambda i, j: (CORAL, None, CORAL, CORAL, TEAL, TEAL, TEAL, CORAL)[j], (CORAL, None), shade=.18)
# ---- head and eyes
m.tube([(0, -.30, .16), (0, -.44, .34), (0, -.52, .50), (0, -.53, .56)], [.20, .20, .165, .08], TEAL, 'head', seg=8, color2='#35bdb2', cap=True)
for s in (1, -1): m.tube([(s * .10, -.50, .44), (s * .21, -.56, .60)], [.055, .045], TEAL, 'eye_l' if s > 0 else 'eye_r', seg=5, color2='#35bdb2')
m.ball('eye_l', (.225, -.57, .67), (.118, .11, .13), '#fff6e6', seg=7, rings=4, mirror=True, shade=.05)
m.ball('eye_l', (.232, -.648, .715), (.068, .042, .078), '#24123f', seg=6, rings=3, mirror=True)
# ---- the trunk: coral hose, trumpet with light inside
rs = [.10, .085, .078, .075, .085, .15]; sg = 7
def tw(i): return {('head', 's1', 's2', 's3', 's4', 's4')[i]: .5, ('s1', 's2', 's3', 's4', 's4', 's4')[i]: .5} if 0 < i < 5 else {('s1', 's4')[i > 0]: 1}
rows = []
for i, p in enumerate(P):
    d = (P[min(i + 1, 5)] - P[max(i - 1, 0)]).normalized(); s = Vector((1, 0, 0)); u = d.cross(s)
    rows.append([p + s * cos(2 * pi * j / sg) * rs[i] + u * sin(2 * pi * j / sg) * rs[i] for j in range(sg)])
m.coat(rows, tw, lambda i, j: CORAL if i % 2 == 0 else '#ff9d88', shade=.1)
d = (P[5] - P[4]).normalized(); u = d.cross(Vector((1, 0, 0)))
m.raw([P[5] + Vector((1, 0, 0)) * cos(2 * pi * j / sg) * .147 + u * sin(2 * pi * j / sg) * .147 for j in range(sg)] + [P[5] - d * .07], [[j, (j + 1) % sg, sg] for j in range(sg)], 's4', SPOT, glow=2)

# ---- turban shell: one growing tube wound round a leaning axis; the shoulder band is the player's
A = Vector((.16, .40, .90)).normalized(); U = Vector((0, -1, 0)); U = (U - A * U.dot(A)).normalized(); V = A.cross(U)
C = Vector((0, .19, .33)); TURNS, PER, G = 2.4, 9, 2.0; N = int(TURNS * PER)
rows, tips = [], []
for i in range(N + 1):
    left = (N - i) / PER; s = G ** -left; th = -left * 2 * pi + .5; rad = U * cos(th) + V * sin(th); e = (1, 1, 1, .92, .74, .42)[max(0, i - N + 5)]      # the mouth dives into the neck
    c = C + A * (.52 * (1 - s) - .16 * (1 - e)) + rad * .30 * s * (.6 + .4 * e); r = .28 * s * (1.05 if i % 2 else .96) * e
    rows.append([c + rad * r * cos(math.radians(j)) - A * r * sin(math.radians(j)) for j in (12, 50, 90, 135, 180, 225, 266, 303)])      # the last side, the band, is the widest
    if i in (N - 2, N - 4, N - 6, N - 8, N - 10): tips.append((c + (rad * .75 + A * .66) * r * .9, rad * .8 + A * .6, s))
m.coat(rows, 'shell', lambda i, j: None if (j == 3 or j == 4 and i > 3 or j == 2 and i < N - 9) else (SAND, '#e9b98a', '#e9b98a', SAND, SAND, SAND, '#fbeccb', TEAM)[j], (SAND, SAND), shade=.14)
for p, d, s in tips: m.spike('shell', p, p + d * .20 * s, .075 * s, CORAL)
top = C + A * .52; m.spike('shell', top - A * .03, top + A * .13, .05, CORAL)

# ---- extras: salt on the tail, a gulp, the squirt, corals when it takes root
for x, y, h, r, rot in ((0, .66, .62, .13, (0, .14)), (.16, .60, .42, .11, (.24, .08)), (-.15, .64, .46, .11, (-.22, .14))):
    a = Vector((x, y, .12)); b = a + Vector((rot[0], rot[1], h)); m.tube([a, a.lerp(b, .7), b], [r, r, r * .25], '#ffe3ea', 'load', seg=4, shade=.08)
m.ball('gulp', P[0], .125, '#ffb3a0', seg=6, rings=3)
m.ball('jet', P[5] + d * 0 + Vector((0, -.05, -.10)), (.09, .09, .13), SPOT, seg=5, rings=3, glow=2)
for a, h, r, c in ((.5, .50, .07, CORAL), (1.5, .36, .08, VIOLET), (2.7, .56, .07, CORAL), (3.9, .34, .08, TEAL), (5.4, .40, .075, VIOLET)):
    b = Vector((.46 * cos(a), .10 + .46 * sin(a), 0)); t = b + Vector((.16 * cos(a), .16 * sin(a), h)); m.tube([b, t], [r, r * 1.2], c, 'coral', seg=5)

# ---------- motion
def trunk(a, b, c, d, yaw=0): return {'s1': rx(a) * rz(yaw), 's2': rx(b) * rz(yaw * .6), 's3': rx(c) * rz(yaw * .6), 's4': rx(d)}
def eyes(k=1, yaw=0, up=0): return {'eye_l': rz(yaw) * rx(up) * size(1, 1, k), 'eye_r': rz(yaw) * rx(up) * size(1, 1, k)}
def gulp(p, k, r=1.0):
    k = clamp(k, 0, 4.99); i = int(k); q = P[i].lerp(P[i + 1], k - i); b = ('s1', 's2', 's3', 's4', 's4')[i]
    p['gulp'] = Pose(loc=m.point(p, b, q) - P[0]) * size(r); return p
def idle(t):
    y = track(t, (0, 0), (.15, 24), (.38, 24), (.58, -24), (.82, -24), (1, 0)); b = wave(t); blink = 1 - .85 * (bump(t, .46, .49, .52) + bump(t, .90, .93, .96))
    return merge({'shell': size(1 + .015 * b) * ry(1.5 * wave(t, .1)), 'head': rz(y * .3) * rx(2 * b), 'tail': rz(5 * wave(t, .2))}, trunk(6 * wave(t, .1), 6 * wave(t, 0, 2), 10 * wave(t, -.1, 2), 14 * wave(t, -.2, 2), y * .6), eyes(blink, y * .4, 3 * b))
WS, WD = .30, .85
def walk(t):
    def f(ph):
        q = (t + ph) % 1
        return (lerp(-WS / 2, WS / 2, q / .6), 0) if q < .6 else (lerp(WS / 2, -WS / 2, smooth((q - .6) / .4)), .07 * sin(pi * (q - .6) / .4))
    (yf, zf), (yb, zb), (yt, zt) = f(.0), f(.30), f(.55); w = wave(t)
    return merge({'body': move(0, yb, zb), 'front': move(0, yf - yb, zf - zb), 'tail': move(0, yt - yb, max(zt, zb * .5) - zb), 'shell': rx(6 * wave(t, .1)) * ry(5 * wave(t, .3)), 'head': rx(7 * wave(t, .25))},
                 trunk(8 * wave(t, .15), 9 * wave(t, 0), 10 * wave(t, -.15), 12 * wave(t, -.3)), eyes(1, 0, 8 * wave(t, .15)))
def work(t):
    s = bump(t, .72, .84, 1.0) if t > .5 else 0; w = wave(t, 0, 3)
    p = merge({'head': rx(-5 + 2 * w), 'shell': size(1 + .07 * s) * rx(4 * s), 'tail': rz(6 * wave(t)), 'body': move(0, 0, .01 * w)}, trunk(-20 + 2 * w, -26, -10, 14 + 5 * w, 7 * wave(t)), eyes(1 - .5 * s, 0, -10))
    return gulp(p, 4.7 - 4.7 * ramp(t, .05, .75), .02 + 1.25 * bump(t, .0, .3, .9))
def spit(t):
    b = track(t, (0, 0), (.32, 1), (.40, 1), (.50, 0), (1, 0)); f = track(t, (.38, 0), (.48, 1), (.62, .8), (1, 0))
    p = merge({'head': rx(16 * b - 16 * f), 'front': move(0, .06 * b - .06 * f, 0), 'shell': rx(5 * b - 5 * f) * size(1 + .08 * b - .04 * f)}, trunk(30 * b - 16 * f, 18 * b - 4 * f, -26 * b + 18 * f, -40 * b + 34 * f), eyes(1 - .55 * b + .15 * f))
    if .04 < t < .46: gulp(p, 4.8 * ramp(t, .04, .46), 1.15)
    if .44 < t < .72: k = ramp(t, .44, .70); p['jet'] = size(1.4 * (1 - k) + .05)
    return p
def plant(t):
    d = ramp(t, .10, .50); s = track(t, (0, 0), (.12, .06), (.45, -.15), (.52, -.11), (.60, -.15), (1, -.15)); up = ramp(t, .35, .80); sh = wave(t, 0, 7) * bump(t, .12, .3, .55)
    p = merge({'body': move(.012 * sh, 0, s) * size(1 + .10 * d, 1 - .16 * d, 1), 'front': move(0, .22 * d, -.03 * d), 'tail': move(0, -.26 * d, 0) * size(1, 1 - .5 * d, 1), 'shell': rz(track(t, (.1, 0), (.55, 60), (1, 60))) * move(0, -.05 * d, 0) * ry(5 * sh),
               'head': rx(14 * up)}, trunk(track(t, (0, 0), (.3, -20), (.8, 14), (1, 14)), track(t, (0, 0), (.3, -26), (.8, 24), (1, 24)), track(t, (0, 0), (.3, -30), (.85, 44), (1, 44)), track(t, (0, 0), (.3, -20), (.9, 46), (1, 40))), eyes(1 - .5 * bump(t, .1, .3, .6)))
    if t > .4: p['coral'] = size(track(t, (.4, .01), (.75, 1.12), (.88, .96), (1, 1)))
    return p
def death(t):
    o = bump(t, 0, .12, .3); i = ramp(t, .15, .42); r = track(t, (.30, 0), (.58, 1), (.68, .82), (.80, 1), (.88, .95), (1, 1)); k = max(1 - i, .002)
    p = merge({'body': rx(6 * o), 'front': move(0, .42 * i, .04 * i) * size(k), 'tail': move(0, -.32 * i, .04 * i) * size(k), 'mid': size(k), 'head': rx(20 * o), 'shell': ry(66 * r) * move(.02 * r, 0, .02 * r) * size(1 + .10 * bump(t, .3, .4, .5))}, trunk(26 * o, 30 * o, 34 * o, 40 * o), eyes(1 + .3 * o))
    return p
def spawn(t):
    z = track(t, (0, .9), (.22, 0), (1, 0)); q = bump(t, .20, .27, .38); o = track(t, (.40, 0), (.62, 1.12), (.74, .97), (.84, 1), (1, 1)); tr = 1 - track(t, (.52, 0), (.80, 1.12), (.92, 1), (1, 1)); rock = wave(t, 0, 5) * bump(t, .24, .34, .52); k = max(o, .04)
    return merge({'body': move(0, 0, z), 'shell': rx(6 * rock) * ry(12 * rock) * move(0, 0, -.12 * (1 - min(o, 1))) * size(1 + .08 * q, 1 + .08 * q, 1 - .12 * q), 'front': move(0, .38 * (1 - o), 0) * size(k), 'tail': move(0, -.30 * (1 - o), 0) * size(k), 'mid': size(k)},
                 trunk(-10 * tr, 40 * tr, 90 * tr, 100 * tr), eyes(max(.1, track(t, (.62, .1), (.74, 1.3), (.84, 1), (1, 1)))))

m.clip('idle', 3.0, idle); m.clip('walk', WD, walk, speed=WS / (.6 * WD)); m.clip('work', 1.2, work)
m.clip('attack_a', .9, spit); m.clip('special', 1.6, plant); m.clip('death', 1.3, death); m.clip('spawn', 1.1, spawn)
m.attack('attack_a', 'Squirt', 'projectile', .43, 3.0, SPOT, bone='s4', at=tuple(round(x, 3) for x in P[5]), about='Fills its trunk and squirts.')
m.done()
