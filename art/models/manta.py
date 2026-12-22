"""Manta: a flying ray, four metres from tip to tip. Turns like a thrown plate and lets its tail do the talking."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

TEAL, TEAL2, VIOLET, VIOLET2, SAND, CORAL, SPOT, DARK, WHITE = '#1f9e9a', '#3cc4b8', '#4b2f7a', '#6b48a6', '#f0d9ae', '#ff7d6b', '#7dfff0', '#1c1030', '#fff6e2'
m = Model('manta', 'Manta', height=1.2, side='brine', about='A flying ray. Glides past, spins on the spot and whips with its tail.')

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('body', (0, 0, .62), (0, -.4, .62), 'root')
m.bones_lr('w1', (.42, 0, .66), (.95, 0, .70), 'body')
m.bones_lr('w2', (.95, 0, .70), (1.45, .1, .80), 'w1')
m.bones_lr('w3', (1.45, .1, .80), (2.0, .55, 1.02), 'w2')
m.bones_lr('lobe', (.30, -.92, .62), (.40, -1.25, .60), 'body')
m.bones_lr('curl', (.41, -1.25, .60), (.28, -1.52, .52), 'lobe')
m.bones_lr('lid', (.47, -.80, .84), (.47, -.80, 1.0), 'body', hidden=True)
TY = [.72, 1.10, 1.50, 1.90, 2.30, 2.66]
for i in range(5): m.bone(f'tail{i + 1}', (0, TY[i], .64), (0, TY[i + 1], .64), f'tail{i}' if i else 'body')
m.bone('barb', (0, 2.66, .64), (0, 3.05, .64), 'tail5')
m.bone('slash', (0, 0, .55), (0, -1, .55), 'root', hidden=True)

# ---- the wing: one skin from tip to tip, stations of (x, front, back, middle z, height above, below)
S = [(0, -1.04, .98, .62, .31, .20), (.28, -1.04, .98, .62, .28, .19), (.58, -.92, .92, .65, .18, .13), (.92, -.72, .78, .69, .11, .07),
     (1.02, -.65, .74, .70, .10, .06), (1.42, -.34, .66, .77, .075, .05), (1.52, -.24, .66, .79, .07, .04), (1.80, .14, .78, .90, .05, .03), (2.04, .72, 1.02, 1.05, .02, .02)]
FR = [(0, 0), (.14, .72), (.40, 1), (.72, .66), (1, 0), (.72, -.75), (.22, -.95)]
def ring(s): x, a, b, z, up, dn = s; return [Vector((x, lerp(a, b, f), z + (h * up if h > 0 else h * dn))) for f, h in FR]
def wingw(x):
    c = [.42, .95, 1.45]; k = [ramp(x, c[0] - .22, c[0] + .22), ramp(x, c[1] - .22, c[1] + .22), ramp(x, c[2] - .25, c[2] + .25)]
    w = {'body': 1 - k[0], 'w1_l': k[0] * (1 - k[1]), 'w2_l': k[1] * (1 - k[2]), 'w3_l': k[2]}
    return {b: v for b, v in w.items() if v > 1e-4}
def loft(rings, colour, weight, **kw):
    groups = {}
    for i in range(len(rings) - 1):
        for j in range(len(rings[0])): groups.setdefault(colour(i, j), []).append((i, j))
    for c, cells in groups.items():
        ix, v, w, f = {}, [], [], []
        def vert(i, j):
            j %= len(rings[0])
            if (i, j) not in ix: ix[i, j] = len(v); v.append(rings[i][j]); w.append(weight(rings[i][j]))
            return ix[i, j]
        for i, j in cells: f.append([vert(i, j), vert(i + 1, j), vert(i + 1, j + 1), vert(i, j + 1)])
        m.raw(v, f, w, c, **kw)
def paint(i, j):
    if j >= 4: return SAND if i < 6 and i != 4 else CORAL if i == 7 else VIOLET2      # belly up it still is a manta, not a heap of sand
    if i in (4,): return TEAM                             # one broad band across each wing
    if i in (3, 5): return SAND if j < 4 else VIOLET
    if i >= 6: return CORAL if i == 7 else VIOLET2
    if j == 0: return VIOLET2
    return TEAL2 if j in (1, 2) else TEAL
loft([ring(s) for s in S], paint, lambda p: wingw(p.x), mirror=True, shade=.07)

def top(x, f):
    """Point on the upper skin."""
    for a, b in zip(S, S[1:]):
        if x <= b[0]: k = (x - a[0]) / (b[0] - a[0]); s = [lerp(p, q, k) for p, q in zip(a, b)]; break
    for (f0, h0), (f1, h1) in zip(FR, FR[1:5]):
        if f <= f1: h = lerp(h0, h1, (f - f0) / (f1 - f0)); break
    return Vector((x, lerp(s[1], s[2], f), s[3] + h * s[4]))
def spot(x, f, r, color=SPOT, glow=2.5, mirror=True, n=6):
    pts = [top(max(x + r * cos(2 * pi * i / n), 0), clamp(f + r * sin(2 * pi * i / n) / 1.4, .01, .99)) + Vector((0, 0, .03)) for i in range(n)]
    c = top(x, f) + Vector((0, 0, .075)); m.raw(pts + [c], [[i, (i + 1) % n, n] for i in range(n)], [wingw(x)] * (n + 1), color, glow=glow, mirror=mirror)
for x, f, r in ((.30, .62, .10), (.66, .46, .13), (.66, .80, .07), (1.66, .50, .075)): spot(x, f, r)

# ---- back: a team keel, tail
m.tube([(0, -.30, .86), (0, .15, 1.02), (0, .62, .86)], [(.02, .03), (.07, .10), (.03, .03)], TEAM, 'body', seg=4)
def tailw(p):
    y = p.y; w = {}
    k = [ramp(y, h - .14, h + .14) for h in TY]; names = ['body'] + [f'tail{i}' for i in range(1, 6)] + ['barb']
    for i, n in enumerate(names):
        v = (k[i - 1] if i else 1) * (1 - k[i] if i < 6 else 1)
        if v > 1e-4: w[n] = v
    return w
n0 = len(m.v)
ys = [.70, .98, 1.22, 1.38, 1.62, 1.90, 2.06, 2.32, 2.72]; rs = [.20, .15, .12, .115, .105, .098, .095, .08, .07]
RT = [[Vector((cos(2 * pi * j / 4) * r, y, .65 + sin(2 * pi * j / 4) * r)) for j in range(4)] for y, r in zip(ys, rs)]
loft([list(reversed(r)) for r in RT], lambda i, j: SAND if i in (2, 5) else VIOLET2, tailw, shade=.10)
# barb: a fat glowing thorn between two coral hooks
m.plate('barb', [(0, -.10), (.10, .06), (.25, -.10), (.17, .22), (0, .52), (-.17, .22), (-.25, -.10), (-.10, .06)], .12, CORAL, at=(0, 2.78, .65), rot=rx(90))
m.tube([(0, 2.70, .66), (0, 2.90, .67), (0, 3.22, .66)], [.05, .09, .005], SPOT, 'barb', seg=5, glow=3)

# ---- face
m.ball('body', (.45, -.80, .82), (.20, .21, .18), VIOLET2, seg=6, rings=4, mirror=True)
m.ball('body', (.49, -.88, .85), (.16, .16, .16), WHITE, seg=6, rings=5, mirror=True)
m.ball('body', (.525, -.985, .885), (.105, .08, .115), DARK, seg=6, rings=3, mirror=True)
m.ball('body', (.50, -1.045, .935), .028, SPOT, seg=4, rings=3, glow=2, mirror=True)
m.ball('lid_l', (.48, -.87, .85), (.182, .185, .18), VIOLET2, seg=6, rings=5, mirror=True)
m.tube([(.27, -.96, .77), (.13, -1.04, .67), (-.13, -1.04, .67), (-.27, -.96, .77)], [.02, .06, .06, .02], WHITE, 'body', seg=3)   # the smile
m.tube([(.24, -.92, .60), (.36, -1.14, .60), (.40, -1.38, .56), (.33, -1.60, .46)], [(.14, .10), (.14, .15), (.13, .15), (.06, .06)], CORAL, ['lobe_l', 'curl_l'], seg=5, mirror=True, color2='#ff9c86')

# ---- the whip's trail
N = 7; arc = []
for i in range(N + 1):
    a = math.radians(-200 + 250 * i / N); w = .30 * i / N; arc += [(3.0 * cos(a), 3.0 * sin(a), .60), ((3.0 - w * 2) * cos(a), (3.0 - w * 2) * sin(a), .56)]
f = [[2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1] for i in range(N)]
m.raw(arc, f, 'slash', SPOT, glow=2); m.raw(arc, [list(reversed(q)) for q in f], 'slash', SPOT, glow=2)

# ---- motion
def wings(a1, a2, a3, bank=0):
    out = {}
    for s, k in (('l', -1), ('r', 1)):
        for b, a in (('w1', a1), ('w2', a2), ('w3', a3)): out[f'{b}_{s}'] = ry(k * a + (bank if b == 'w1' else 0))
    return out
def tail(yaw, up=lambda i: 0):
    return {(f'tail{i + 1}' if i < 5 else 'barb'): rz(yaw(i)) * rx(up(i)) for i in range(6)}
def lobes(a, b): return {'lobe_l': rz(a), 'lobe_r': rz(-a), 'curl_l': rz(b), 'curl_r': rz(-b)}

def idle(t):
    blink = bump(t, .60, .64, .69)
    p = merge({'body': move(0, 0, .10 + .06 * wave(t, .25)) * rx(2 * wave(t))}, wings(4 + 9 * wave(t), 4 + 13 * wave(t, -.12), 4 + 18 * wave(t, -.24)),
              tail(lambda i: 7 * wave(t, -.09 * i), lambda i: 3 - 3 * wave(t, -.1 * i)), lobes(5 * wave(t, .1), 9 * wave(t)))
    if blink > .02: p['lid_l'] = p['lid_r'] = size(blink)
    return p
m.clip('idle', 2.6, idle)
def walk(t):
    return merge({'body': move(0, 0, .16 - .13 * wave(t, .05)) * rx(-9 + 5 * wave(t, .3))}, wings(6 + 25 * wave(t), 2 + 25 * wave(t, -.14), 30 * wave(t, -.28)),
                 tail(lambda i: 4 * wave(t, -.12 * i), lambda i: 5 * wave(t, .25 - .11 * i)), lobes(-9, -8 + 6 * wave(t, .2)))
m.clip('walk', 1.1, walk, speed=5.0)

def attack(t):
    yaw = track(t, (0, 0), (.24, -48), (.52, 180), (.70, 318), (.84, 368), (1, 360))
    e = ramp(t, 0, .2) * (1 - ramp(t, .74, 1)); go = bump(t, .22, .50, .95)
    lag = track(t, (0, 0), (.24, 17), (.42, -16), (.56, 12), (.74, -9), (.88, 4), (1, 0))
    p = {'body': rz(yaw) * ry(20 * go) * rx(-7 * go) * move(0, -.5 * go, .22 * bump(t, 0, .24, .5) - .1 * go)}
    p = merge(p, wings(16 * bump(t, 0, .24, .5) - 8 * go, 14 * bump(t, .05, .28, .55) - 8 * go, 18 * bump(t, 0, .3, .6)), tail(lambda i: lag * (.6 + .16 * i), lambda i: -2 * go),
              lobes(14 * e, 18 * e))
    p = blend(idle(0), merge(idle(0), p), 1)
    if .40 < t < .74: p['slash'] = rz(track(t, (.40, -70), (.54, 0), (.74, 60))) * size(1, 1, 1) * size(track(t, (.40, .7), (.52, 1.05), (.74, 1.12)), track(t, (.40, .7), (.52, 1.05), (.74, 1.12)), 1 - .9 * ramp(t, .62, .74))
    return p
m.clip('attack_a', .95, attack)
m.attack('attack_a', 'Tail whip', 'melee', .50, 3.0, SPOT, radius=1.6, bone='barb', at=(0, 3.1, .66), about='One turn on the spot; the thorn at the end of the tail does the rest.')

def death(t):
    fall = track(t, (0, 0), (.18, .30), (.62, -.29), (.72, -.22), (.82, -.29), (1, -.29)); roll = track(t, (0, 0), (.15, -18), (.62, 180), (1, 180)); k = ramp(t, .1, .7); fl = sin(t * 34) * (1 - ramp(t, .3, .75))
    b = move(0, 0, fall) * rz(track(t, (0, 0), (.7, 55), (1, 60))) * ry(roll)
    slap = bump(t, .62, .70, .84)
    return merge(blend(idle(0), {}, k), {'body': b}, wings(-6 * k + 14 * fl - 8 * slap, -7 * k + 10 * fl - 12 * slap, -8 * k - 16 * slap), tail(lambda i: 13 * k, lambda i: -1.5 * k),
                 lobes(-16 * k, -22 * k), {'lid_l': size(max(ramp(t, .6, .75), .001)), 'lid_r': size(max(ramp(t, .5, .6), .001))})
m.clip('death', 1.3, death)

def spawn(t):
    o = track(t, (0, 0), (.30, .08), (.62, 1.22), (.80, .92), (1, 1)); s = track(t, (0, .25), (.35, .85), (.6, 1.06), (.8, 1), (1, 1))
    p = {'body': move(0, 0, track(t, (0, -.30), (.35, .15), (.62, .5), (1, 0))) * rz(track(t, (0, -300), (.7, 12), (1, 0))) * size(s)}
    return merge(blend({}, idle(0), ramp(t, .5, 1)), p, wings(-62 * (1 - o), -78 * (1 - o), -70 * (1 - o)), tail(lambda i: 42 * (1 - o)), lobes(20 * (1 - o), 40 * (1 - o)))
m.clip('spawn', 1.0, spawn)
m.done()
