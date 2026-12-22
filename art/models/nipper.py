"""Nipper: a small crab behind one claw that is as large as itself. Runs sideways, claw first."""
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


CORAL, TEAL, VIOLET, SAND, SPOT, RED, HULL = '#ff7d6b', '#1f9e9a', '#4b2f7a', '#f0d9ae', '#7dfff0', '#f0604f', '#6b469f'
m = Lean('nipper', 'Nipper', height=.8, side='brine', about='Small crab with one huge claw. Two in each egg.')

# ---- bones
HIP = dict(a=(.22, -.10, .24), b=(.27, .05, .24), c=(.21, .18, .24))
KNEE = dict(a=(.46, -.22, .36), b=(.54, .08, .38), c=(.42, .36, .36))
FOOT = dict(a=(.50, -.32, 0), b=(.64, .10, 0), c=(.48, .50, 0))
SH, EL, WR = Vector((.24, -.18, .32)), Vector((.46, -.20, .40)), Vector((.42, -.36, .42))
L = Vector((-.10, -.84, .62)).normalized(); W = Vector((-1, .35, -.1)); W = (W - L * W.dot(L)).normalized(); NN = L.cross(W)
BIG = 1.16
def cl(s, w=0, n=0): return WR + (L * s + W * w + NN * n) * BIG
m.bone('root', (0, 0, 0), (0, 0, .15))
m.bone('body', (0, .02, .28), (0, .02, .48), 'root')
m.bones_lr('eye', (.10, -.20, .42), (.13, -.25, .64), 'body')
for k in 'abc': m.bones_lr(k + 'up', HIP[k], KNEE[k], 'body'); m.bones_lr(k + 'lo', KNEE[k], FOOT[k], k + 'up')
m.bone('arm', SH, EL, 'body'); m.bone('claw', WR, cl(.4), 'arm'); m.bone('pinch', cl(.36, .14), cl(.82, .10), 'claw')
m.bone('nip', (-.20, -.20, .32), (-.24, -.40, .36), 'body'); m.bone('nip2', (-.22, -.38, .37), (-.14, -.50, .40), 'nip')
m.bone('snap', cl(.80, .02), cl(.95, .02), 'claw', hidden=True)

# ---- shell: a wide bun
def ring(r, z, k=.76, y=.02): return [Vector((r * cos(2 * pi * j / 12) * (1 + .04 * (j % 2)), y + r * k * sin(2 * pi * j / 12) * (1 + .04 * (j % 2)), z)) for j in range(12)]
m.coat([ring(.20, .16), ring(.37, .26), ring(.40, .32), ring(.33, .43), ring(.17, .50)], 'body', lambda i, j: (SAND, SAND, HULL, TEAM if j not in (7, 8, 9, 10) else HULL)[i], (SAND, TEAM), shade=.12)
for a in (.35, 1.1, 2.04, 2.79): m.spike('body', (.36 * cos(a), .02 + .28 * sin(a), .33), (.48 * cos(a), .02 + .38 * sin(a), .38), .055, SAND)
m.raw([(-.13, -.272, .385), (-.06, -.31, .335), (.06, -.31, .335), (.13, -.272, .385), (0, -.295, .37)], [[0, 1, 4], [1, 2, 4], [2, 3, 4]], 'body', '#fff6e6')       # a small smile
for s in (1, -1): m.tube([(s * .10, -.19, .40), (s * .13, -.25, .58)], [.05, .04], HULL, 'eye_l' if s > 0 else 'eye_r', seg=5, cap=False)
m.ball('eye_l', (.135, -.26, .63), (.10, .095, .11), '#fff6e6', seg=7, rings=5, mirror=True, shade=.05)
m.ball('eye_l', (.125, -.328, .665), (.056, .036, .068), '#24123f', seg=6, rings=4, mirror=True)
for x, y, r in ((.20, .16, .05), (-.24, .06, .042), (-.12, .25, .038)): m.ball('body', (x, y, .46), r, SPOT, seg=5, rings=3, glow=2)
# ---- legs
for k in 'abc':
    h, n, f = Vector(HIP[k]), Vector(KNEE[k]), Vector(FOOT[k])
    m.tube([h, n], [.045, .058], HULL, k + 'up_l', seg=5, mirror=True, cap=False); m.spike(k + 'lo_l', n + (n - f) * .12, f, .062, CORAL, seg=5, mirror=True)
# ---- the claw
m.tube([SH, EL, WR + L * .04], [.07, .085, .075], CORAL, 'arm', seg=6, cap=False)
m.loft('claw', WR, L, W, [tuple(x * BIG for x in s) for s in ((-.04, .07, .07), (.06, .18, .13, -.01), (.23, .285, .20, -.02), (.40, .275, .185, -.03), (.47, .18, .12, -.05))], lambda i, j: TEAM if i == 0 else CORAL if i < 3 else RED, 9, (None, RED), shade=.14)
def finger(bone, pts, c):      # pts: (s, w, half width, half thickness); the tip is dark, for the ground is pale
    rows = [[cl(s, w) + (W * a * cos(2 * pi * j / 5) + NN * b * sin(2 * pi * j / 5)) * BIG for j in range(5)] for s, w, a, b in pts]
    m.coat(rows, bone, lambda i, j: c if i == 0 else VIOLET, (None, VIOLET), shade=.1)
finger('claw', [(.40, -.16, .12, .13), (.63, -.21, .10, .10), (.90, -.04, .015, .02)], CORAL)
finger('pinch', [(.36, .16, .11, .13), (.60, .24, .09, .095), (.87, .07, .015, .02)], CORAL)
m.spike('claw', cl(.59, -.13), cl(.62, .01), .05, SAND); m.spike('pinch', cl(.52, .16), cl(.55, .05), .05, SAND)
# ---- the other one: tiny
m.tube([(-.20, -.18, .32), (-.27, -.30, .34), (-.22, -.38, .37)], [.045, .05, .035], CORAL, 'nip', seg=4, cap=False)
m.ball('nip2', (-.20, -.41, .385), (.06, .07, .05), CORAL, seg=6, rings=3)
for dx in (-.03, .035): m.spike('nip2', (-.20 + dx, -.45, .39), (-.17 + dx * .6, -.56, .41), .032, SAND)
# ---- snap: a star at the finger tips
for i in range(5): a = 2 * pi * i / 5 + .3; o = W * cos(a) + NN * sin(a); m.spike('snap', cl(.84, .03) + o * .05, cl(.90, .03) + o * .32, .05, SPOT, seg=3, glow=3)

# ---------- motion
def side(p, s): return Vector((p[0] * s, p[1], p[2]))
def legs(p, fn=None):
    """fn(k, s, foot) -> where the foot is, model space."""
    for k in 'abc':
        for s, n in ((1, '_l'), (-1, '_r')): f = side(FOOT[k], s); m.reach(p, k + 'up' + n, k + 'lo' + n, fn(k, s, f) if fn else f, (s * .3, 0, 1))
    return p
def eyes(yaw=0, k=1, up=0, lean=0): return {'eye_l': rz(yaw) * rx(up) * ry(lean) * size(1, 1, k), 'eye_r': rz(yaw) * rx(up) * ry(-lean) * size(1, 1, k)}
def claw(lift=0, turn=0, roll=0, open=0, arm=0): return {'arm': rx(arm) * rz(turn * .5), 'claw': rx(lift) * rz(turn * .5) * ry(roll), 'pinch': Pose(Quaternion(NN, math.radians(open)))}
def idle(t):
    """The claw sinks from its own weight and is hitched up again; the little one waves."""
    d = track(t, (0, 0), (.42, 1), (.50, -.45), (.58, .1), (.66, 0), (1, 0)); b = wave(t, 0, 2); c = bump(t, .66, .72, .78) + bump(t, .78, .84, .9)
    return legs(merge({'body': move(0, 0, .010 * b - .03 * d) * ry(6 * d) * rx(-2 * d), 'nip': rx(12 + 14 * bump(t, .55, .7, .98)), 'nip2': rz(26 * wave(t, 0, 5) * bump(t, .55, .75, .98))},
                      claw(-20 * d, 0, 0, 16 * c, -9 * d), eyes(track(t, (0, 0), (.1, 14), (.4, 14), (.55, -18), (.9, -18), (1, 0)), 1 - .85 * bump(t, .44, .47, .51))))
YAW, ST, DU, WT = -52, .40, .5, .36
def walk(t):
    w = wave(t); w2 = wave(t, .1, 2); R = rz(YAW).q; PH = dict(a=0, b=.5, c=.08)
    p = merge({'body': rz(YAW) * move(0, 0, .05 + .035 * w2) * ry(6 * w + 5), 'nip': rx(34 + 10 * w2), 'nip2': rz(20 * w)}, claw(26 + 7 * wave(t, .0, 2), 44, 0, 10 + 10 * w2, 8), eyes(-YAW * .9, 1, -4 * w2))
    def f(k, s, h):
        q = (t + PH[k] + (0 if s > 0 else .5)) % 1; h = R @ h
        y, z = (lerp(-ST / 2, ST / 2, q / DU), 0) if q < DU else (lerp(ST / 2, -ST / 2, smooth((q - DU) / (1 - DU))), .13 * sin(pi * (q - DU) / (1 - DU)))
        return h + Vector((0, y, z))
    return legs(p, f)
def punch(t):
    b = track(t, (0, 0), (.28, 1), (.36, 1.05), (.46, 0), (1, 0)); f = track(t, (.34, 0), (.46, 1), (.58, .92), (1, 0))
    p = merge({'body': move(-.02 * b, .13 * b - .24 * f, -.05 * b + .05 * f) * rz(22 * b - 26 * f) * rx(14 * b - 14 * f), 'nip': rx(20 * b - 20 * f)}, claw(52 * b - 24 * f, 10 * b - 12 * f, 0, track(t, (0, 0), (.28, 46), (.42, 50), (.47, -20), (.7, -16), (1, 0)), 22 * b + 4 * f), eyes(0, 1 - .4 * b + .15 * f, 0, 14 * f))
    k = bump(t, .44, .50, .66)
    if k > .02: p['snap'] = size(k)
    return legs(p)
def death(t):
    a = track(t, (0, 0), (.12, 8), (.45, -176), (.55, -190), (.66, -174), (.8, -182), (1, -180)); z = track(t, (0, 0), (.10, -.06), (.28, .34), (.46, -.02), (.54, .05), (.62, .02), (1, .02)); k = ramp(t, .14, .42); c = ramp(t, .5, .95); tw = wave(t, 0, 6) * bump(t, .5, .62, .92)
    p = merge({'body': move(0, 0, z) * ry(a), 'nip': rx(50 * k), 'nip2': rz(30 * tw)}, claw(track(t, (0, 0), (.14, 40), (.42, -70), (.55, -98), (.64, -78), (.72, -90), (.86, -74), (1, -80)), 0, 0, 26 * abs(tw) + 12 * k, -14 * k), eyes(0, 1 - .3 * c, 50 * c, 34 * c))
    if t < .14: return legs(p)
    for q in 'abc':
        for s, n in ((1, '_l'), (-1, '_r')): p[q + 'up' + n] = ry(s * (-16 * k - 34 * c + 10 * tw)); p[q + 'lo' + n] = ry(s * (10 * k + 62 * c + 14 * tw))
    return p
def spawn(t):
    z = track(t, (0, -1.05), (.30, .55), (.48, 0), (1, 0)); q = bump(t, .46, .54, .68); sh = wave(t, 0, 7) * bump(t, .62, .75, .92); tuck = 1 - ramp(t, .30, .46)
    p = merge({'body': move(0, 0, z - .08 * q) * rz(track(t, (0, 270), (.42, 0), (1, 0)) + 9 * sh) * size(1 + .1 * q, 1 + .1 * q, 1 - .2 * q), 'nip': rx(40 * bump(t, .3, .5, .8))}, claw(-20 * q + 34 * bump(t, .6, .78, .98), 0, 0, 40 * bump(t, .62, .7, .78) + 40 * bump(t, .78, .85, .93)), eyes(0, 1 + .25 * bump(t, .5, .6, .7), 0, 10 * q))
    up = max(z, -.3) if t < .47 else 0
    return legs(p, lambda k, s, h: Vector((h.x * (1 - .45 * tuck), h.y * (1 - .45 * tuck), h.z + up)))

m.clip('idle', 2.8, idle); m.clip('walk', WT, walk, speed=ST / (DU * WT)); m.clip('attack_a', .7, punch); m.clip('death', 1.1, death); m.clip('spawn', .9, spawn)
m.attack('attack_a', 'Big nip', 'melee', .33, .9, SPOT, bone='claw', at=tuple(round(x, 3) for x in cl(.84, .03)), about='Swings the claw and snaps it shut.')
m.done()
