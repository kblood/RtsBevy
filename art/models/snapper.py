"""Snapper: a pistol shrimp and gunslinger. Limpet shell for a hat, whiskers for a moustache, one claw for a revolver."""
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


CORAL, TEAL, VIOLET, SAND, SPOT, AQUA = '#ff7d6b', '#1f9e9a', '#4b2f7a', '#f0d9ae', '#7dfff0', '#3cc4b8'
m = Lean('snapper', 'Snapper', height=1.5, side='brine', about='Pistol shrimp that stands upright and shoots pressure bubbles by snapping.')

# ---- bones
HIP = dict(a=(.13, -.03, .56), b=(.13, .13, .52)); KNEE = dict(a=(.33, -.18, .40), b=(.36, .32, .38)); FOOT = dict(a=(.27, -.20, 0), b=(.32, .30, 0))
SH, EL, WR = Vector((-.17, -.10, .92)), Vector((-.45, .02, .78)), Vector((-.45, -.18, .78))
L = Vector((.06, -1, .06)).normalized(); W = Vector((0, 0, 1)); W = (W - L * W.dot(L)).normalized(); NN = L.cross(W)     # W up: the hammer is above
BIG = 1.38      # the pistol is the unit: half as large as the shrimp
def cl(s, w=0, n=0): return WR + (L * s + W * w + NN * n) * BIG
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('hips', (0, .10, .54), (0, .06, .74), 'root')
m.bone('abd', (0, .20, .44), (0, .52, .18), 'hips'); m.bone('fan', (0, .56, .15), (0, .86, .10), 'abd')
m.bone('chest', (0, .06, .74), (0, -.04, 1.02), 'hips'); m.bone('head', (0, -.04, 1.02), (0, -.10, 1.28), 'chest')
m.bone('hat', (0, -.05, 1.27), (0, -.02, 1.5), 'head'); m.bone('eyes', (0, -.18, 1.14), (0, -.34, 1.18), 'head'); m.bone('ant', (0, -.27, 1.02), (0, -.40, 1.02), 'head')
for k in 'ab': m.bones_lr(k + 'up', HIP[k], KNEE[k], 'hips'); m.bones_lr(k + 'lo', KNEE[k], FOOT[k], k + 'up')
m.bone('arm', SH, EL, 'chest'); m.bone('fore', EL, WR, 'arm'); m.bone('claw', WR, cl(.4), 'fore'); m.bone('ham', cl(.28, .13), cl(.68, .26), 'claw')
m.bone('arm2', (.17, -.12, .90), (.36, -.10, .74), 'chest'); m.bone('fore2', (.36, -.10, .74), (.24, -.30, .70), 'arm2')
m.bone('flash', cl(.66), cl(.8), 'claw', hidden=True)

# ---- body: tail fan, ringed abdomen, waist, breast; painted by rows
B = [((0, .64, .13), .06, .045), ((0, .50, .17), .11, .085), ((0, .36, .27), .145, .115), ((0, .24, .40), .165, .135), ((0, .14, .55), .165, .145), ((0, .06, .72), .19, .165), ((0, 0, .88), .225, .20), ((0, -.05, 1.04), .19, .18)]
def bw(i): return ({'fan': .6, 'abd': .4}, {'abd': 1}, {'abd': 1}, {'abd': .5, 'hips': .5}, {'hips': 1}, {'hips': .35, 'chest': .65}, {'chest': 1}, {'chest': .5, 'head': .5})[i]
rows = []
for i, (p, a, b) in enumerate(B):
    d = (Vector(B[min(i + 1, 7)][0]) - Vector(B[max(i - 1, 0)][0])).normalized(); s = Vector((1, 0, 0)); u = d.cross(s)
    rows.append([Vector(p) + s * a * cos(2 * pi * j / 8) + u * b * sin(2 * pi * j / 8) for j in range(8)])
m.coat(rows, bw, lambda i, j: (SAND if j in (5, 6) else TEAL if i % 2 == 0 else AQUA), shade=.14)      # j 5 6: the belly side
for a, l in ((-58, .40), (-20, .50), (20, .50), (58, .40)):
    d = Vector((sin(math.radians(a)), cos(math.radians(a)), .10)); s = Vector((d.y, -d.x, 0)); o = Vector((0, .58, .12)); z = Vector((0, 0, .025))
    pts = [o - s * .04, o + d * l * .7 - s * .14, o + d * l, o + d * l * .7 + s * .14, o + s * .04]
    m.raw([p + z for p in pts] + [p - z for p in pts], [[4, 3, 2, 1, 0], [5, 6, 7, 8, 9]] + [[i, i + 1, i + 6, i + 5] for i in range(4)], 'fan', TEAM, shade=.05)
# ---- head, eyes, moustache, hat
m.ball('head', (0, -.10, 1.13), (.20, .22, .18), TEAL, seg=9, rings=6, color2=AQUA)
for s in (1, -1): m.tube([(s * .08, -.22, 1.14), (s * .13, -.33, 1.17)], [.05, .05], TEAL, 'eyes', seg=5, cap=False)
m.ball('eyes', (.135, -.37, 1.18), (.095, .09, .10), '#fff6e6', seg=7, rings=4, mirror=True, shade=.05)
m.ball('eyes', (.128, -.440, 1.19), (.054, .034, .062), '#24123f', seg=6, rings=3, mirror=True)
m.tube([(.0, -.33, 1.05), (.16, -.42, .99), (.36, -.40, 1.02), (.52, -.28, 1.16), (.54, -.16, 1.30)], [.05, .055, .045, .034, .006], CORAL, 'ant', seg=4, mirror=True, cap=False)
HR = rx(6); H = (0, -.06, 1.25)
def hr(r, z, wavy=0): return [Vector(H) + HR.q @ Vector((r * cos(2 * pi * j / 10), r * 1.05 * sin(2 * pi * j / 10), z + wavy * (abs(cos(2 * pi * j / 10)) - .4))) for j in range(10)]
m.coat([hr(.17, .0), hr(.33, .015, .10), hr(.31, .05, .10), hr(.20, .055), hr(.165, .165), hr(.05, .29)], 'hat', lambda i, j: (VIOLET, SAND, SAND, TEAM, SAND)[i] if i != 4 or j % 2 else '#e3b98a', (None, SAND), shade=.12)
# ---- legs
for k in 'ab':
    h, n, f = Vector(HIP[k]), Vector(KNEE[k]), Vector(FOOT[k])
    m.tube([h, n], [.05, .062], TEAL, k + 'up_l', seg=5, mirror=True, cap=False); m.spike(k + 'lo_l', n + (n - f) * .10, f, .065, VIOLET, seg=5, mirror=True)
# ---- the revolver claw
m.tube([SH, EL], [.06, .075], TEAL, 'arm', seg=6, cap=False); m.tube([EL + (EL - WR) * .15, WR], [.075, .065], TEAL, 'fore', seg=6)
m.loft('claw', WR, L, W, [tuple(x * BIG for x in s) for s in ((-.05, .08, .08), (.05, .17, .16), (.21, .23, .215), (.36, .19, .185, -.02), (.46, .11, .12, -.07), (.66, .085, .10, -.065))], lambda i, j: CORAL if i != 2 else VIOLET, 8, (CORAL, None), shade=.12)
m.raw([cl(.66, -.065) + W * .083 * BIG * cos(2 * pi * j / 8) + NN * .098 * BIG * sin(2 * pi * j / 8) for j in range(8)] + [cl(.60, -.065)], [[j, (j + 1) % 8, 8] for j in range(8)], 'claw', SPOT, glow=2.5)
rows = [[cl(s, w) + (W * a * cos(2 * pi * j / 5) + NN * b * sin(2 * pi * j / 5)) * BIG for j in range(5)] for s, w, a, b in ((.24, .15, .08, .11), (.46, .29, .085, .095), (.70, .23, .02, .03))]
m.coat(rows, 'ham', lambda i, j: CORAL if i == 0 else SAND, (None, SAND))
# ---- the little hand
m.tube([(.17, -.10, .90), (.36, -.10, .74)], [.05, .055], TEAL, 'arm2', seg=5, cap=False); m.tube([(.37, -.08, .74), (.24, -.30, .70)], [.055, .045], TEAL, 'fore2', seg=5, cap=False)
for dx in (-.03, .04): m.spike('fore2', (.24 + dx, -.27, .70), (.21 + dx * 1.3, -.44, .70), .045, CORAL)
# ---- the bubble as it leaves
m.ball('flash', cl(.82, -.06), .24, SPOT, seg=6, rings=4, glow=3)

# ---------- motion
LEGS = [dict(u=k + 'up' + s, l=k + 'lo' + s, f=None, phase=ph, bend=(.9 * (1 if s == '_l' else -1), -.6 if k == 'a' else .6, .5)) for k, s, ph in (('a', '_l', 0), ('a', '_r', .5), ('b', '_l', .55), ('b', '_r', .05))]
def cock(a): return Pose(Quaternion(NN, math.radians(a)))
def life(t, n=1, a=1): return {'ant': rx(5 * a * wave(t, .1, n)) * rz(4 * a * wave(t, .3, n)), 'fan': rx(8 * a * wave(t, .2, n)), 'abd': rz(5 * a * wave(t, 0, n))}
def idle(t):
    """Hangs loose, then tips the hat to a lady."""
    b = wave(t); h = track(t, (0, 0), (.48, 0), (.60, 1), (.78, 1), (.90, 0), (1, 0)); n = bump(t, .58, .68, .80)
    p = merge({'hips': move(.012 * b, 0, .010 * wave(t, 0, 2)) * ry(1.5 * b), 'chest': ry(-2 * b) * rz(8 * h), 'head': rz(track(t, (0, 0), (.12, 16), (.36, 16), (.52, -10), (.85, -10), (1, 0))) * rx(-12 * n), 'hat': rx(10 * n),
               'arm': rx(3 * wave(t, .1)), 'claw': rx(4 * wave(t, .2)), 'ham': cock(8 * bump(t, .1, .16, .24)), 'eyes': size(1, 1, 1 - .85 * bump(t, .38, .41, .45) - .4 * n)}, life(t))
    m.plant(p, LEGS)
    if h > .01: q = {}; m.reach(dict(p), 'arm2', 'fore2', (0, 0, 0)); g = dict(p); m.reach(g, 'arm2', 'fore2', (.30, -.36, 1.27 - .04 * n), (1, 0, -.4)); p['arm2'], p['fore2'] = Pose(Quaternion().slerp(g['arm2'].q, h)), Pose(Quaternion().slerp(g['fore2'].q, h))
    return p
ST, WT = .46, .62
def walk(t):
    w = wave(t); w2 = wave(t, .1, 2)
    p = merge({'hips': move(.03 * w, 0, .02 + .025 * w2) * ry(6 * w) * rz(7 * wave(t, .25)), 'chest': ry(-9 * w) * rz(-10 * wave(t, .25)) * rx(-7), 'head': ry(4 * w) * rx(5 + 3 * w2), 'hat': move(0, 0, .012 + .012 * wave(t, -.05, 2)), 'arm': rx(-8 * wave(t, .25)), 'claw': rx(6 + 6 * wave(t, .0, 2)), 'arm2': rx(16 * wave(t, .25))}, life(t, 2, 1.6), {'abd': rz(12 * wave(t, .1))})
    return m.step(p, t, LEGS, ST, .15, .6)
def shoot(t):
    a = track(t, (0, 0), (.24, 1), (.62, 1), (1, 0)); c = track(t, (0, 0), (.24, 34), (.355, 38), (.40, -30), (.62, -30), (.85, 0), (1, 0)); r = track(t, (.41, 0), (.50, 1), (.66, .35), (1, 0)); bl = bump(t, .60, .72, .90)
    p = merge({'hips': move(0, -.05 * a + .10 * r, -.05 * a + .02 * r) * rz(16 * a) * rx(6 * r), 'chest': rx(-5 * a + 14 * r) * rz(10 * a), 'head': rz(-24 * a) * rx(4 * r), 'hat': move(0, 0, .09 * r) * rx(10 * r), 'arm': rx(24 * a + 12 * r) * rz(0), 'fore': rx(3 * a + 8 * r), 'claw': rz(-24 * a) * rx(-22 * a + 46 * r), 'ham': cock(c),
               'eyes': size(1, 1, 1 - .45 * bump(t, .1, .3, .42) + .15 * r), 'ant': rx(-10 * a + 30 * r), 'fan': rx(20 * r), 'abd': rx(-8 * r), 'arm2': rx(-20 * a)})
    k = bump(t, .37, .42, .60)
    if k > .02: p['flash'] = size(1.3 * k)
    return m.plant(p, LEGS)
def death(t):
    """Clutches itself, turns, falls on its back as stiff as a board; the hat comes down after it."""
    s = bump(t, 0, .10, .32); f = track(t, (.24, 0), (.52, 1), (.60, .92), (.68, 1), (1, 1)); lg = ramp(t, .30, .55); tw = wave(t, 0, 5) * bump(t, .55, .66, .9)
    p = {'root': rz(track(t, (0, 0), (.3, 30), (1, 30))), 'hips': move(.04 * s, .10 * s + .10 * f, -.30 * f + .03 * s + .46 * bump(t, .13, .32, .56)) * rx(12 * s + 96 * f), 'chest': rx(-16 * s + 12 * f), 'head': rx(16 * s + 2 * f) * ry(14 * f), 'abd': rx(78 * ramp(t, .20, .42) + 6 * tw), 'fan': rx(46 * ramp(t, .20, .45) + 14 * tw), 'arm': rx(40 * s + 20 * f) * ry(30 * f), 'claw': rx(-30 * s - 150 * f), 'ham': cock(30 * s + 26 * f),
         'arm2': rz(-50 * s) * ry(-40 * f), 'fore2': rx(40 * s), 'ant': rx(26 * s - 14 * f), 'eyes': size(1, 1, 1 + .2 * s - .75 * ramp(t, .55, .7))}
    for g in LEGS: sg = 1 if g['u'].endswith('_l') else -1; p[g['u']] = ry(-sg * 24 * lg) * rx(14 * tw); p[g['l']] = ry(sg * 70 * lg)
    if t < .24: m.plant(p, LEGS)
    # the hat flies on its own and lands on the ground beside
    up = track(t, (0, 0), (.16, 0), (.42, .55), (.78, 0), (1, 0)); k = ramp(t, .16, .78)
    if k > 0:
        d = m.deltas(p, 'head')['head']; hp = m.bones['hat'][0]; a = d @ hp if k < .01 else Vector((0, -.05, 1.27)); goal = a.lerp(Vector((.58, .38, .04)), k) + Vector((0, 0, up)); q = d.to_quaternion().inverted() @ (rz(300 * k) * ry(16 * bump(t, .3, .6, .8) + 4 * k)).q
        p['hat'] = Pose(q, d.inverted() @ goal - hp)
    return p
def spawn(t):
    z = track(t, (0, -1.5), (.32, .18), (.44, 0), (1, 0)); q = bump(t, .40, .48, .60); tw = track(t, (.48, 0), (.86, 720), (1, 720)); r = bump(t, .44, .58, .98); hat = track(t, (0, 0), (.24, 0), (.42, .55), (.62, 0), (1, 0))
    p = merge({'hips': move(0, 0, z - .07 * q) * rz(track(t, (0, 200), (.36, 0), (1, 0))), 'chest': rx(-6 * q), 'head': rx(8 * bump(t, .3, .42, .6)), 'hat': move(0, 0, hat) * rz(360 * ramp(t, .24, .62)) * rx(0), 'arm': rx(30 * r), 'claw': rx(tw), 'ham': cock(10 * r), 'fan': rx(20 * q), 'eyes': size(1, 1, max(.15, ramp(t, .25, .4)))}, {'ant': rx(-30 * (1 - ramp(t, .3, .45)) + 14 * bump(t, .4, .5, .7))})
    if t < .40:
        g = {}
        for l in LEGS: h = m.bones[l['l']][1]; m.reach(p, l['u'], l['l'], h * .8 + Vector((0, 0, z)) if z > -.9 else h * .6 + Vector((0, 0, z)), l['bend'])
        return p
    return m.plant(p, LEGS)

m.clip('idle', 3.0, idle); m.clip('walk', WT, walk, speed=ST / (.6 * WT)); m.clip('attack_a', .9, shoot); m.clip('death', 1.4, death); m.clip('spawn', 1.1, spawn)
m.attack('attack_a', 'Bubble shot', 'projectile', .36, 6.0, SPOT, effect='push', bone='claw', at=tuple(round(x, 3) for x in cl(.74, -.06)), about='Snaps its claw shut so fast that a pressure bubble flies out.')
m.done()
