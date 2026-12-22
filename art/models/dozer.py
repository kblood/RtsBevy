"""Dozer: an armoured bulldozer with the face of a bulldog. The striped shovel is its huge lower jaw with two tusks, two lamp eyes
with heavy lids look over the rim, and the ripper at the back wags like a tail."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

ORANGE, CREAM, DARK, STEEL, BRASS, YEL, BLACK, LAMP = '#f07a2a', '#f3e3c0', '#3f4756', '#9aa7b5', '#d9a441', '#ffc42e', '#262a33', '#ffd27a'
RUBBER, SMOKE, SOOT, RUST = '#2f3440', '#d8d4cc', '#8a8690', '#b9541f'

class Lean(Model):       # thrifty shapes: flat ends without a middle point, plain boxes, and profiles pulled along X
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
    def spike(self, bone, base, tip, r, color, seg=5, **kw):
        a, b = Vector(base), Vector(tip); d = (b - a).normalized(); s = Vector((1, 0, 0)) if abs(d.x) < .9 else Vector((0, 1, 0)); s = (s - d * s.dot(d)).normalized(); u = d.cross(s); n = seg
        self.raw([a + s * r * cos(2 * pi * i / n) + u * r * sin(2 * pi * i / n) for i in range(n)] + [b], [[i, (i + 1) % n, n] for i in range(n)] + [list(range(n))[::-1]], bone, color, **kw)
    def box(self, bone, at, size3, color, rot=None, taper=1.0, **kw):
        q = rot.q if rot else Quaternion(); x, y, z = (s / 2 for s in size3); k = taper
        self.raw([Vector(at) + q @ Vector(p) for p in ((-x, -y, -z), (x, -y, -z), (x, y, -z), (-x, y, -z), (-x * k, -y * k, z), (x * k, -y * k, z), (x * k, y * k, z), (-x * k, y * k, z))],
                 [[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], bone, color, **kw)
    def prism(self, bone, outline, x0, x1, color, **kw):
        """Side view (y, z[, inset]) pulled from x0 to x1; inset draws that point in from both sides."""
        o = [(*p, 0)[:3] for p in outline]; n = len(o)
        if sum(o[i][0] * o[(i + 1) % n][1] - o[(i + 1) % n][0] * o[i][1] for i in range(n)) < 0: o.reverse()
        v = [(x0 + i, y, z) for y, z, i in o] + [(x1 - i, y, z) for y, z, i in o]
        self.raw(v, [list(range(n))[::-1], list(range(n, 2 * n))] + [[i, (i + 1) % n, n + (i + 1) % n, n + i] for i in range(n)], bone, color, **kw)
    def wheel(self, bone, x, y, z, r, w, hub=CREAM, seg=10):
        self.lathe(bone, (x, y, z), [(r * .86, -w / 2), (r, -w * .28), (r, w * .28), (r * .86, w / 2)], RUBBER, seg=seg, rot=ry(90), mirror=True, shade=0)
        self.lathe(bone, (x + w / 2, y, z), [(r * .56, -.02), (r * .46, .05)], hub, seg=6, rot=ry(90), mirror=True, shade=0)
        self.box(bone, (x + w / 2 + .06, y, z), (.05, r * .22, r * .9), DARK, mirror=True, shade=0)
    def puffs(self, parent, spots, r, color):
        for i, p in enumerate(spots):
            self.bone(f'puff{i}', p, (p[0], p[1], p[2] + .1), parent, hidden=True); self.ball(f'puff{i}', p, r, color, seg=6, rings=4, shade=.25)

m = Lean('dozer', 'Dozer', height=2.4, side='rig', about='Armoured bulldozer. Its shovel stops shots from the front, and it rams.')
R, YF, YR, ZC = .46, -.80, 1.00, .525           # track: wheels front and back
N = 14; LEN = 2 * (YR - YF) + 2 * pi * R; PITCH = LEN / N

def path(s):
    """Where a tread shoe is after s metres, starting on top at the back: (y, z, degrees turned over the front)."""
    s %= LEN; a = YR - YF; h = pi * R
    if s < a: return YR - s, ZC + R, 0
    s -= a
    if s < h: k = s / R; return YF - R * sin(k), ZC + R * cos(k), math.degrees(k)
    s -= h
    if s < a: return YF + s, ZC - R, 180
    k = (s - a) / R; return YR + R * sin(k), ZC - R * cos(k), 180 + math.degrees(k)

m.bone('root', (0, 0, 0), (0, 0, .3))
m.bone('hull', (0, .1, .5), (0, .1, 1.0), 'root')
m.bone('cab', (0, .55, 1.15), (0, .55, 1.8), 'hull')
m.bone('roof', (0, .55, 1.98), (0, .55, 2.2), 'cab')
m.bone('lids', (0, -.56, 1.54), (0, -.9, 1.5), 'hull')
m.bone('stack', (.42, .02, 1.2), (.42, .02, 2.2), 'hull')
m.bone('arm', (0, .15, .62), (0, -1.2, .6), 'hull')
m.bone('blade', (0, -1.28, .55), (0, -1.28, 1.2), 'arm')
m.bone('tail', (0, 1.25, .85), (0, 1.8, 1.0), 'hull')
m.bone('claw', (0, 1.72, 1.05), (0, 1.9, .5), 'tail')
m.bone('wf', (0, YF, ZC), (0, YF, ZC + .2), 'root')
m.bone('wr', (0, YR, ZC), (0, YR, ZC + .2), 'root')
for i in range(N):
    y, z, a = path(i * PITCH); m.bone(f't{i}', (0, y, z), (0, y, z + .1), 'root')
m.puffs('hull', [(.42, .02, 2.35), (.42, .06, 2.35), (.42, .0, 2.35)], .2, SOOT)

# ---- tracks
r = R - .04
belt = [(YR + r * sin(a), ZC + r * cos(a)) for a in (0, pi / 4, pi / 2, 3 * pi / 4, pi)] + [(YF - r * sin(a), ZC - r * cos(a)) for a in (0, pi / 4, pi / 2, 3 * pi / 4, pi)]
m.prism('root', belt, .80, 1.24, BLACK, mirror=True, shade=0)
for i in range(N):
    y, z, a = path(i * PITCH)
    m.box(f't{i}', (1.02, y, z), (.60, PITCH * .66, .11), STEEL if i % 2 else '#7d8998', rot=rx(-a), mirror=True, shade=0)
for b, y in (('wf', YF), ('wr', YR)): m.lathe(b, (1.24, y, ZC), [(.30, 0), (.22, .07)], BRASS, seg=6, rot=ry(90), mirror=True, shade=0)
m.box('root', (1.27, .1, ZC), (.08, .95, .42), ORANGE, mirror=True)
m.box('root', (1.31, .28, ZC + .03), (.05, .38, .30), CREAM, rot=rx(-10), mirror=True)          # a patch
# ---- hull and hood
m.prism('hull', [(-.98, .34), (1.22, .34), (1.30, .85), (1.15, 1.16, .05), (-.15, 1.20, .05), (-.95, 1.05, .08), (-1.1, .7)], -.76, .76, ORANGE, shade=.2)
m.prism('hull', [(-1.0, 1.02), (-.12, 1.16), (-.12, 1.36, .12), (-.86, 1.24, .12)], -.40, .40, TEAM)         # tarp on the hood
m.box('hull', (0, 1.24, .80), (1.0, .16, .5), DARK)
# ---- lamp eyes
for k in (1, -1):
    m.lathe('hull', (.46 * k, -.58, 1.38), [(.30, 0), (.34, .32)], DARK, seg=8, rot=rx(-66))
    m.lathe('hull', (.46 * k, -.87, 1.51), [(.29, 0), (.20, .10)], LAMP, seg=8, rot=rx(-66), glow=2.5)
    m.raw([(.46 * k + x * .37 * k + a * k, y, z) for x, a in ((-1, 0), (1, 0)) for y, z in ((-1.03, 1.68 if x < 0 else 1.90), (-.78, 1.92 if x < 0 else 2.02), (-.46, 1.80), (-.50, 1.56), (-.88, 1.56 if x < 0 else 1.76))],
          [[0, 1, 2, 3, 4][::k], [9, 8, 7, 6, 5][::k]] + [[i, 5 + i, 5 + (i + 1) % 5, (i + 1) % 5][::k] for i in range(5)], 'lids', ORANGE, shade=.2)
# ---- cab
m.prism('cab', [(.02, 1.12), (1.10, 1.12), (1.06, 1.98, .06), (.16, 1.98, .06)], -.52, .52, CREAM, shade=.15)
m.box('cab', (0, .08, 1.62), (.78, .10, .36), BLACK, rot=rx(9))
m.box('cab', (.50, .60, 1.62), (.07, .55, .34), BLACK, mirror=True)
m.prism('roof', [(-.12, 1.94), (1.20, 1.94), (1.12, 2.10, .14), (.55, 2.20, .14), (-.04, 2.10, .14)], -.62, .62, TEAM)
m.lathe('roof', (0, .55, 2.16), [(.14, 0), (.14, .16), (.07, .24)], LAMP, seg=6, glow=2)
# ---- chimney
m.tube([(.42, .02, 1.15), (.42, .02, 2.02), (.42, .10, 2.34)], [.11, .10, .15], DARK, 'stack', seg=6)
m.lathe('stack', (.42, .02, 1.55), [(.16, 0), (.16, .2)], BRASS, seg=6)
# ---- shovel: a lower jaw
SEG = 7; W = 1.62
prof = [(-1.86, .05), (-1.52, .22), (-1.40, .62), (-1.46, 1.02), (-1.62, 1.34), (-1.50, 1.38), (-1.28, 1.0), (-1.22, .55), (-1.36, .06)]
def scoop(x, y, z): return (x, y - .34 * max(0, abs(x) - .75) / .87 * 1.0, z)
for i in range(SEG):
    v = []
    for j in (i, i + 1):
        for y, z in prof:
            x = -W + 2 * W * j / SEG + (0 if j in (0, SEG) else (z - .7) * .30); v.append(scoop(x, y, z))
    n = len(prof); f = [[a, (a + 1) % n, n + (a + 1) % n, n + a] for a in range(n)]
    if i == 0: f.append(list(range(n))[::-1])
    if i == SEG - 1: f.append(list(range(n, 2 * n)))
    m.raw(v, f, 'blade', YEL if i % 2 == 0 else '#39414f', shade=.1)
for x in (.24, .72, 1.2): m.spike('blade', scoop(x, -1.72, .13), scoop(x, -2.18, .10), .15, STEEL, seg=4, mirror=True)
m.tube([scoop(1.40, -1.50, 1.20), scoop(1.46, -1.68, 1.55), scoop(1.36, -1.72, 1.90)], [.17, .13, .02], CREAM, 'blade', seg=5, mirror=True)       # tusks
m.prism('arm', [(.30, .48), (.30, .76), (-1.30, .74), (-1.30, .46)], 1.33, 1.50, RUST, mirror=True)
m.box('arm', (1.0, -1.26, .60), (1.0, .14, .22), DARK, mirror=True)
# ---- ripper
m.tube([(0, 1.22, .85), (0, 1.55, 1.10), (0, 1.80, 1.02)], [.17, .15, .15], RUST, 'tail', seg=5)
m.tube([(0, 1.72, 1.08), (0, 1.98, .85), (0, 1.95, .52), (0, 1.76, .30)], [.15, .15, .11, .02], STEEL, 'claw', seg=5)

# ---- clips
def above(p, *bones):
    """Lifts parts that would dip into the ground."""
    for b in bones:
        vs = [v for v, w in zip(m.v, m.w) if b in w]; par = m.bones[b][2]; D = m.deltas(p, b)[b]; lo = min((D @ v).z for v in vs)
        if lo < 0: u = m.deltas(p, par)[par].to_3x3().inverted() @ Vector((0, 0, -lo)); p[b] = p.get(b, Pose()) * move(*u)
    return p
def roll(d):
    p = {'wf': rx(-math.degrees(d / R)), 'wr': rx(-math.degrees(d / R))}
    for i in range(N):
        y0, z0, a0 = path(i * PITCH); y, z, a = path(i * PITCH + d); p[f't{i}'] = rx(a0 - a) * move(0, y - y0, z - z0)
    return p
def smoke(t, n=1, big=1.0):
    p = {}
    for i in range(3):
        k = (t * n + i / 3) % 1; p[f'puff{i}'] = move(0, .5 * k, .9 * k) * size(max(.001, big * 1.3 * sin(pi * k ** .7)))
    return p

def idle(t):
    blink = 26 * (bump(t, .42, .46, .50) + bump(t, .52, .55, .59))
    return merge(smoke(t, 2, .7), {'hull': move(0, 0, .012 * wave(t, 0, 8)), 'lids': rx(-blink), 'arm': rx(2 + 2 * wave(t)), 'blade': rx(-2 * wave(t)),
                 'tail': rz(14 * wave(t, 0, 3)), 'claw': rz(10 * wave(t, -.1, 3)), 'stack': ry(2 * wave(t, 0, 8)), 'roof': move(0, 0, .012 * wave(t, .3, 8))})
m.clip('idle', 2.6, idle)
I0 = idle(0)

def walk(t):
    return merge(roll(5 * PITCH * t), smoke(t, 2), {'hull': rx(2.2 * wave(t, 0, 2)) * move(0, 0, .03 + .03 * wave(t, .2, 4)), 'arm': rx(9 + 3 * wave(t, .1, 2)), 'blade': rx(-5),
                 'lids': rx(-8), 'tail': rx(12 + 6 * wave(t, .2, 2)) * rz(8 * wave(t)), 'claw': rx(6 * wave(t, .1, 2)), 'stack': rx(6 + 3 * wave(t, 0, 4)), 'roof': move(0, 0, .02 * wave(t, .5, 4))})
m.clip('walk', 1.0, walk, speed=5 * PITCH)

def attack(t):     # rears its jaw up and brings it down on somebody
    go = track(t, (0, 0), (.30, .30), (.52, -.62), (.70, -.50), (1, 0)); up = track(t, (0, 2), (.36, 46), (.52, 3), (.62, 6), (1, 2))
    p = merge(roll(-go), blend(I0, {}, bump(t, 0, .2, 1)), {'root': move(0, go, 0), 'hull': rx(track(t, (0, 0), (.36, 9), (.54, -5), (.70, 3), (1, 0))), 'arm': rx(up),
              'blade': rx(track(t, (0, 0), (.36, 24), (.52, -10), (1, 0))), 'lids': rx(track(t, (0, 0), (.25, 14), (.5, -22), (.8, -10), (1, 0))),
              'tail': rx(track(t, (0, 0), (.36, -20), (.55, 30), (1, 0))), 'roof': move(0, 0, .16 * bump(t, .50, .58, .72)), 'stack': rx(-14 * bump(t, .3, .5, .8))})
    k = ramp(t, .34, .9)
    for i in range(3): p[f'puff{i}'] = move(.1 * (i - 1), .9 * k, (.5 + .35 * i) * k) * size(max(.001, 1.5 * sin(pi * clamp(k)))) if 0 < k < 1 else size(.001)
    return p
def fix(fn):       # attack clips start and end exactly as idle does
    def g(t):
        if t <= 0 or t >= 1: return I0
        return above(fn(t), 'blade')
    return g
m.clip('attack_a', 1.0, fix(attack))
m.attack('attack_a', 'Jaw slam', 'melee', .52, 2.6, '#ffc42e', effect='push', radius=1.4, bone='blade', at=(0, -1.9, .3))

def ram(t):
    go = track(t, (0, 0), (.26, .50), (.50, -1.7), (.62, -1.55), (1, 0)); shake = .03 * wave(t, 0, 14) * bump(t, .05, .2, .32)
    p = merge(roll(-go), {'root': move(shake, go, 0), 'hull': rx(track(t, (0, 0), (.24, -3), (.40, 7), (.52, -13), (.68, 4), (1, 0))), 'arm': rx(track(t, (0, 2), (.24, 5), (.5, 6), (.58, 14), (1, 2))),
              'blade': rx(track(t, (0, 0), (.24, -12), (.5, 8), (1, 0))), 'lids': rx(track(t, (0, 0), (.2, -24), (.7, -20), (1, 0))),
              'tail': rx(track(t, (0, 0), (.26, -12), (.42, 34), (.55, -24), (1, 0))), 'roof': move(0, -.10 * bump(t, .48, .54, .7), .22 * bump(t, .48, .56, .7)), 'stack': rx(track(t, (0, 0), (.3, -8), (.45, 20), (.55, -16), (1, 0)))})
    for i in range(3):
        k = clamp((t - .22 - .07 * i) / .42); p[f'puff{i}'] = move(0, 1.4 * k, .7 * k) * size(max(.001, 2 * sin(pi * k)))
    return p
m.clip('special', 1.5, fix(ram))
m.attack('special', 'Ram', 'leap', .75, 4.0, '#ffc42e', effect='push', radius=1.8, bone='blade', at=(0, -1.9, .5), about='Charges and shoves everybody before the shovel aside.')

def death(t):
    a = ramp(t, .25, .62)
    drop = track(t, (0, 0), (.18, .2), (.5, 1), (.58, .93), (.66, 1), (1, 1))
    p = merge(blend(I0, {}, ramp(t, 0, .15)), {'root': rx(track(t, (0, 0), (.14, 7), (.42, -3), (1, -2))) * move(0, 0, track(t, (0, 0), (.12, .16), (.3, 0), (1, 0))),
              'hull': ry(9 * drop) * rx(-5 * drop) * move(0, 0, -.18 * drop), 'cab': ry(-7 * drop), 'lids': rx(-30 * ramp(t, .4, .75)),
              'arm': rx(track(t, (0, 2), (.2, 20), (.5, -3), (1, -1))), 'blade': rx(track(t, (0, 0), (.25, 10), (.62, -84), (.70, -76), (.8, -82), (1, -82))) * move(0, -.34 * a, .10 * a),
              'roof': (rx(-28 * a) * ry(24 * a)) * move(-.95 * a, .25 * a, track(t, (0, 0), (.18, .55), (.6, -.42), (1, -.45))),
              'stack': ry(track(t, (0, 0), (.3, -10), (.62, 48), (.7, 40), (1, 44))), 'tail': rx(track(t, (0, 0), (.2, 25), (.6, -34), (1, -30))), 'claw': rx(-20 * a)})
    for i in range(3):
        k = clamp((t - .08 - .2 * i) / .5); p[f'puff{i}'] = move(.1 * i, .3 * k, -.5 + 1.5 * k) * size(max(.001, 2.2 * sin(pi * k)))
    return p
m.clip('death', 1.5, lambda t: above(death(t), 'blade', 'claw'))

def spawn(t):      # drops off the ramp, lands with a bounce and wags
    z = track(t, (0, 1.5), (.30, 0), (.44, .22), (.56, 0), (1, 0)); s = track(t, (0, .25), (.28, 1), (1, 1)); q = bump(t, .28, .34, .46)
    p = merge(blend({}, I0, ramp(t, .7, 1)), {'root': move(0, 0, z) * size(s), 'hull': rx(track(t, (0, 14), (.32, -5), (.5, 5), (.7, 0), (1, 0))) * move(0, 0, -.10 * q),
              'arm': rx(track(t, (0, 40), (.34, 7), (.5, 12), (.8, 0), (1, 0))), 'lids': rx(track(t, (0, -34), (.45, -34), (.62, 10), (1, 0))), 'tail': rz(26 * wave(t, 0, 4) * bump(t, .4, .6, 1)),
              'roof': move(0, 0, .25 * bump(t, .3, .42, .6))})
    if t >= 1: return I0
    return above(p, 'blade')
m.clip('spawn', 1.1, spawn)
m.done()
