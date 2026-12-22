"""Nautilus: a great striped spiral on eight arms. One long arm is a sling: it hurls a pearl right over the shell and the front line."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

CORAL, CORAL2, TEAL, TEAL2, VIOLET, VIOLET2, SAND, SAND2, SPOT = '#f0624f', '#ff9a82', '#1f9e9a', '#4fcfc4', '#4b2f7a', '#7a55b8', '#dcbf8c', '#f7e6c2', '#7dfff0'
DARK, MOUTH = '#1d1430', '#b8304e'


class Lean(Model):       # thrifty shapes: flat ends are one polygon, spikes are plain cones, sides follow the size
    def raw(self, verts, faces, weights, color, **kw):
        n = getattr(self, 'ends', 0); self.ends = 0
        if n:
            b = len(verts) - 1 - n; faces = [list(range(n, 0, -1))] + faces[n:-n] + [list(range(b, b + n))]
            faces = [[i - 1 for i in f] for f in faces]; verts = verts[1:-1]; weights = weights if isinstance(weights, str) else weights[1:-1]
        super().raw(verts, faces, weights, color, **kw)
    def lathe(self, bone, at, profile, color, seg=12, **kw):
        self.ends = seg; super().lathe(bone, at, profile, color, seg=seg, **kw)
    def tube(self, path, radii, color, bones, seg=6, **kw):
        self.ends = seg if kw.get('cap', True) else 0
        super().tube(path, radii, color, bones, seg=seg, **kw)
    def spike(self, bone, base, tip, r, color, seg=4, flat=1.0, **kw):
        a, b = Vector(base), Vector(tip); d = (b - a).normalized(); s = (Vector((1, 0, 0)) if abs(d.x) < .9 else Vector((0, 1, 0)))
        s = (s - d * s.dot(d)).normalized(); u = d.cross(s); n = seg
        self.raw([a + s * r * cos(2 * pi * i / n) + u * r * flat * sin(2 * pi * i / n) for i in range(n)] + [b],
                 [[i, (i + 1) % n, n] for i in range(n)], bone, color, **kw)          # open below: always stuck into something

m = Lean('nautilus', 'Nautilus', height=2.8, side='brine', about='Walking siege shell. Slings pearls very far; they burst.')
# ---- the spiral: centre line and thickness by angle; 0 is the mouth (below, a little forward), backwards and up from there
CC = Vector((0, .27, 1.80)); GROW = 2.9
def spiral(a):          # a in turns, 0 at the mouth, 1.7 at the core
    k = GROW ** -a; w = math.radians(-62) - 2 * pi * a        # -90 is straight down, 0 is forward (-Y)
    return CC + Vector((0, -cos(w), sin(w))) * .87 * k, .67 * k, w
# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('body', (0, -.25, .95), (0, -.8, 1.0), 'root')
m.bone('shell', (0, -.05, 1.05), (0, .3, 1.9), 'body')
m.bone('hood', (0, -.42, 1.42), (0, -.95, 1.50), 'body')
m.bones_lr('eye', (.42, -.62, 1.12), (.62, -.80, 1.20), 'body')
m.bones_lr('lid', (.52, -.74, 1.16), (.52, -.74, 1.4), 'eye', hidden=True)
LEGS = []; FEET = ((.62, -1.30, .30, -.72), (1.12, -.62, .40, -.50), (1.12, .34, .36, -.24), (.56, 1.02, .22, -.10))     # foot x, y and root x, y
for i, (fx, fy, hx, hy) in enumerate(FEET):
    h, f = Vector((hx, hy, .80)), Vector((fx, fy, .06)); k = h.lerp(f, .48) + Vector((.10, 0, .40)); d = Vector((fx, fy, 0)).normalized()
    m.bones_lr(f'leg{i}', h, k, 'body'); m.bones_lr(f'shin{i}', k, f, f'leg{i}'); m.bones_lr(f'tip{i}', f, f + d * .3, f'shin{i}')
    for s, q in (('_l', 0), ('_r', .5)): LEGS.append(dict(u=f'leg{i}{s}', l=f'shin{i}{s}', f=f'tip{i}{s}', phase=(q + (0, .5, .0, .5)[i]) % 1, bend=(d.x * (1 if s == '_l' else -1), d.y, 1.6)))
A = [Vector(p) for p in ((0, -.98, 1.00), (0, -1.36, 1.22), (0, -1.50, 1.66), (0, -1.36, 2.08), (0, -1.02, 2.30))]          # the sling
for i in range(4): m.bone(f'arm{i}', A[i], A[i + 1], f'arm{i - 1}' if i else 'body')
PB = Vector((0, -.98, 2.52)); m.bone('pearl', PB, PB + Vector((0, 0, .2)), 'arm3')
# ---- shell
SEG = 9
def ring(a, puff=0.0):
    c, r, w = spiral(a); out = Vector((0, -cos(w), sin(w))); r += puff
    return [c + out * r * cos(2 * pi * j / SEG) * 1.0 + Vector((1, 0, 0)) * r * 1.12 * sin(2 * pi * j / SEG) for j in range(SEG)]
def band(a0, a1, n, color, puff=0.0, **kw):
    v = [p for i in range(n + 1) for p in ring(lerp(a0, a1, i / n), puff)]
    f = [[i * SEG + j, (i + 1) * SEG + j, (i + 1) * SEG + (j + 1) % SEG, i * SEG + (j + 1) % SEG] for i in range(n) for j in range(SEG)]
    m.raw(v, f, 'shell', color, **kw)
band(-.04, .05, 1, TEAM, .035, shade=.05); band(.05, .12, 1, SAND, color2=SAND2)
cuts = [.12, .19, .27, .345, .42, .495, .57, .65, .73, .83, .95]
for i, (a, b) in enumerate(zip(cuts, cuts[1:])): band(a, b, 1, (CORAL, SAND)[i % 2], 0, color2=(CORAL2, SAND2)[i % 2])
band(.95, 1.35, 3, VIOLET2, color2=VIOLET2)
c, r, w = spiral(1.32); m.ball('shell', c, (r * 1.7, r * 1.4, r * 1.4), SPOT, seg=5, rings=3, glow=2)
v = ring(.0, -.03); m.raw(v, [list(range(SEG))], 'shell', DARK)
# crest of the shell in the player's colour, on the back where it is seen from above
def crest(a0, a1, n, h, wd):
    v = []
    for i in range(n + 1):
        c, r, w = spiral(lerp(a0, a1, i / n)); o = Vector((0, -cos(w), sin(w))); k = (.35, 1)[i % 2] * h * (r / .5)
        v += [c + o * (r * .97) + Vector((-wd * r, 0, 0)), c + o * (r + k), c + o * (r * .97) + Vector((wd * r, 0, 0))]
    f = []
    for i in range(n): a, b = i * 3, i * 3 + 3; f += [[a, b, b + 1, a + 1], [a + 1, b + 1, b + 2, a + 2]]
    m.raw(v, f + [[0, 1, 2], [n * 3 + 2, n * 3 + 1, n * 3]], 'shell', TEAM, shade=.05)
crest(.14, .74, 8, .20, .34)
# ---- head: a hood like a visor, big sleepy eyes, a beard of short feelers
m.ball('body', (0, -.50, 1.02), (.56, .52, .46), VIOLET, seg=9, rings=5, color2=VIOLET2)
m.tube([(0, -.24, 1.54), (0, -.62, 1.56), (0, -.98, 1.36), (0, -1.12, 1.20)], [(.42, .12), (.56, .15), (.44, .12), (.20, .05)], VIOLET2, 'hood', seg=8, color2='#a27be0')
for x, y, z in ((.24, -.62, 1.70), (-.10, -.44, 1.72), (-.28, -.82, 1.58)): m.ball('hood', (x, y, z), (.07, .07, .035), SPOT, seg=5, rings=3, glow=1.6)
m.ball('eye_l', (.54, -.74, 1.16), (.21, .23, .23), '#fff0c8', seg=8, rings=5, mirror=True); m.ball('eye_l', (.66, -.89, 1.17), (.10, .10, .135), DARK, seg=6, rings=3, mirror=True)
m.ball('eye_l', (.68, -.97, 1.25), .04, SPOT, seg=4, rings=2, glow=3, mirror=True); m.ball('lid_l', (.54, -.74, 1.16), (.335, .36, .32), '#6a48a8', seg=7, rings=4, mirror=True)
for i, (fx, fy, hx, hy) in enumerate(FEET):
    h, f = m.bones[f'leg{i}_l'][0], m.bones[f'shin{i}_l'][1]; k = m.bones[f'leg{i}_l'][1]; d = Vector((fx, fy, 0)).normalized()
    m.tube([h - d * .1, h.lerp(k, .55) + Vector((0, 0, .06)), k, f + Vector((0, 0, .03)), f + d * .26 + Vector((0, 0, .03)), f + d * .40 + Vector((0, 0, .18)), f + d * .27 + Vector((0, 0, .32))], [.21, .20, .165, .115, .085, .06, .015],
           TEAL, [f'leg{i}_l', f'shin{i}_l'], seg=5, color2=TEAL2, mirror=True)
    n = len(m.v)
    for q in range(n - 70, n):
        s = '_l' if m.v[q].x > 0 else '_r'; r = Vector((abs(m.v[q].x), m.v[q].y, 0)).dot(d) - Vector((f.x, f.y, 0)).dot(d); 
        if r > .02 and m.v[q].z < .4: m.w[q] = {f'tip{i}{s}': 1.0}
# the sling and its pearl
m.tube([A[0] + Vector((0, .15, 0)), A[0], A[1], A[2], A[3], A[4]], [.17, .17, .15, .125, .10, .10], TEAL, ['arm0', 'arm1', 'arm2', 'arm3'], seg=6, color2=TEAL2, blendness=1.0)
m.lathe('arm3', PB + Vector((0, 0, -.30)), [(.08, 0), (.25, .08), (.30, .20)], CORAL, seg=7, color2=CORAL2)
m.ball('pearl', PB, .31, '#e8fffb', seg=7, rings=5, glow=1.8)

# ---- poses
def blend(a, b, k):      # a hidden bone that a pose does not name stays hidden
    out = {}
    for n in set(a) | set(b):
        z = size(.001) if n in m.hidden else Pose(); p, q = a.get(n, z), b.get(n, z); out[n] = Pose(p.q.slerp(q.q, k), p.loc.lerp(q.loc, k), p.s.lerp(q.s, k))
    return out
def body(x=0, y=0, z=0, pitch=0, roll=0, turn=0, lag=0): return {'body': move(x, y, z) * rz(turn) * ry(roll) * rx(pitch), 'shell': rx(lag)}
def sling(p, *a, side=0):
    for i, q in enumerate(a): p[f'arm{i}'] = rx(q) * ry(side * .4)
    return p
def curl(p, t, k=1.0):
    for i, g in enumerate(LEGS): p[g['f']] = p[g['f']] * rz(9 * k * wave(t, i * .21)) if g['f'] in p else rz(9 * k * wave(t, i * .21))
    return p
def lids(k): return {'lid_l': size(k), 'lid_r': size(k)} if k > .03 else {}
def idle(t):
    p = body(z=.03 * wave(t), roll=1.4 * wave(t, .2), lag=2 * wave(t, -.15)); m.plant(p, LEGS); curl(p, t)
    sling(p, 3 * wave(t), 4 * wave(t, -.1), 5 * wave(t, -.2), 6 * wave(t, -.3), side=9 * wave(t, .1)); p['hood'] = rx(4 * wave(t, .1)); p['eye_l'] = rz(8 * wave(t, .4)); p['eye_r'] = rz(8 * wave(t, .4))
    p.update(lids(max(bump(t, .5, .54, .6), .0))); return p
def walk(t):
    p = body(x=.04 * wave(t), z=.06 * wave(t, .1, 2), roll=3 * wave(t, .05), pitch=2 * wave(t, .3, 2), lag=3.5 * wave(t, -.1, 2)); m.step(p, t, LEGS, .60, .30, duty=.6)
    sling(p, 4 * wave(t, .1, 2), 6 * wave(t, 0, 2), 8 * wave(t, -.1, 2), 8 * wave(t, -.2, 2), side=12 * wave(t, -.1)); p['hood'] = rx(5 * wave(t, .2, 2)); return p
I0 = idle(0)
def attack(t):          # leans back, arm reaches down in front of the mouth, whips up and over; a new pearl grows
    w, s = track(t, (0, 0), (.36, 1), (.50, 0), (1, 0)), track(t, (0, 0), (.36, 0), (.50, 1), (.64, .8), (1, 0))
    p = body(y=.24 * w - .30 * s, z=-.14 * w + .04 * s, pitch=19 * w - 15 * s, lag=9 * w - 14 * s); m.plant(p, LEGS)
    sling(p, 2 * w - 18 * s, 14 * w - 34 * s, 26 * w - 44 * s, 30 * w - 40 * s); g = 0 if .435 < t < .66 else ramp(t, .66, .92) * (1 + .15 * bump(t, .84, .9, .98)) if t >= .66 else 1 + .45 * bump(t, .05, .34, .50)
    p['pearl'] = size(g); p['hood'] = rx(12 * w - 6 * s); p.update(lids(.98 * bump(t, .42, .52, .7))); e = 1 - ramp(t, 0, .12) + ramp(t, .88, 1); return blend(p, I0, clamp(e))
def death(t):           # the arms give way, the shell topples on its side and rocks
    a, b = ramp(t, 0, .35), ramp(t, .22, .68); k = b + .07 * bump(t, .66, .78, .92)
    p = body(x=.25 * b, z=-.30 * a - .22 * b, roll=0); p['body'] = p['body'] * ry(16 * k)
    p['shell'] = move(-1.05 * b, .42 * b, .28 * b + .25 * bump(t, .2, .36, .55)) * rz(-35 * b) * ry(-112 * k)
    for i, (g) in enumerate(LEGS):
        h = m.bones[g['l']][1]; s = 1 if h.x > 0 else -1; f = (1.2, .8, 1.15, .75, .85, 1.2, .8, 1.1)[LEGS.index(g)]; q = Vector((h.x * f * .72 + .55, h.y * f * .8 - .45, .05))      # all swept to one side, as the tide leaves them; m.reach(p, g['u'], g['l'], h.lerp(q, b), (g['bend'][0], g['bend'][1], lerp(1.6, .3, b)), last=g['f'])
    sling(p, -30 * b, -40 * b, -45 * b, -30 * b); p['pearl'] = size(1 - ramp(t, .3, .6)); p['arm0'] = rz(38 * b) * p['arm0']; p['hood'] = rx(-14 * b); p.update(lids(ramp(t, .45, .7))); return blend(I0, p, ramp(t, 0, .12))
def spawn(t):           # the shell rolls in like a coin, then the arms unfold
    r = 1 - ramp(t, 0, .5); g = track(t, (0, .05), (.4, 1), (1, 1)); u = ramp(t, .42, .85); p = body(z=-.45 * (1 - u) + .06 * bump(t, .6, .8, 1), pitch=0)
    p['root'] = size(g); p['shell'] = rx(-330 * r) if r > 0 else rx(6 * bump(t, .5, .65, .85))
    for g_ in LEGS:
        h = m.bones[g_['l']][1]; q = Vector((h.x * lerp(.35, 1, u), h.y * lerp(.35, 1, u), .06 + .25 * bump(t, .45, .62, .8))); m.reach(p, g_['u'], g_['l'], q, g_['bend'], last=g_['f'])
    sling(p, *[q * (1 - u) for q in (6, 34, 60, 70)]); p['pearl'] = size(max(.001, ramp(t, .7, .95))); p.update(lids(1 - ramp(t, .38, .5))); return blend(p, I0, ramp(t, .85, 1)) if t > .85 else p
m.clip('idle', 3.0, idle); L = 1.3; m.clip('walk', L, walk, speed=.60 / (.6 * L))
m.clip('attack_a', 1.2, attack); m.attack('attack_a', 'Pearl sling', 'projectile', .52, 13, SPOT, damage='siege', radius=1.6, bone='pearl', at=tuple(PB), about='Lobbed high, bursts where it lands')
m.clip('death', 1.5, death); m.clip('spawn', 1.2, spawn)
m.done()
