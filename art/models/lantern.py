"""Lantern: a motherly jellyfish with sleepy eyes, a lamp under her skirt, four rings of light on top and four arms to carry friends in."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from forge import *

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
    def limb(self, path, radii, bones, joints, colors, seg=6, under=None, dark=.75, **kw):
        """A tentacle: every ring its own colour, a pale stripe below, each bone begins at a path index (joints)."""
        n = len(self.v); Model.tube(self, path, radii, '#ffffff', bones[0], seg=seg, **kw); k = len(path); full = len(self.v) - n - k * seg
        ring = lambda i: 0 if full and i == 0 else k - 1 if full and i == len(self.v) - n - 1 else (i - (1 if full else 0)) // seg
        low = None
        if under is not None:
            b = n + 1 + under[0] * seg; low = min(range(seg), key=lambda j: self.v[b + j].z)
        for i in range(len(self.v) - n):
            r = ring(i); w = {bones[0]: 1.0}
            for q, j in zip(bones[1:], joints):
                x = clamp((r - j) / 1.0 + .5)
                if x > 0: w = {a: b * (1 - x) for a, b in w.items() if x < 1}; w[q] = x
            self.w[n + i] = w; x = r / (k - 1) * (len(colors) - 1); a = min(int(x), len(colors) - 2); c = [lerp(p, q, x - a) for p, q in zip(rgb(colors[a]), rgb(colors[a + 1]))]
            j = (i - 1) % seg; up = 1.0 if low is None else lerp(1.12, dark, (1 - cos(2 * pi * ((j - low + seg / 2) % seg) / seg)) / 2)
            if low is not None and j == low and 0 < i < len(self.v) - n - 1: c = rgb(under[1]); up = 1
            self.c[n + i] = tuple(clamp(q * up) for q in c)
    def sheet(self, verts, faces, weights, color, thick=.03, **kw):       # a thin skin seen from both sides
        vs = [Vector(v) for v in verts]; n = len(vs)
        self.raw(vs + [v - Vector((0, 0, thick)) for v in vs], faces + [[n + i for i in reversed(f)] for f in faces], weights + weights if isinstance(weights, list) else weights, color, **kw)
def out(a, deg):       # swings a hanging arm outwards, towards the angle a (0 = front, 90 = its left)
    d = Vector((sin(math.radians(a)), -cos(math.radians(a)), 0)); return Pose(Quaternion(Vector((0, 0, -1)).cross(d), math.radians(deg)))
def polar(a, r, z): return Vector((r * sin(math.radians(a)), -r * cos(math.radians(a)), z))
def paint(m, n, fn):
    for i in range(n, len(m.v)):
        c = fn(m.v[i], m.c[i])
        if c: m.c[i] = c

PEARL, CORAL, CORAL2, PALE, TEAL, TEAL2, VIO, SAND, SPOT, PUP, EYE = '#ffe2da', '#ff7d6b', '#ffa592', '#ffd9c4', '#1f9e9a', '#5fd8cc', '#4b2f7a', '#f0d9ae', '#7dfff0', '#160d26', '#fff4d6'
m = Lean('lantern', 'Lantern', height=2.6, side='brine', about='A motherly jellyfish. Heals whoever is in her light, finds what hides, and carries four in her arms.')
PR = [(1.10, 1.46), (1.13, 1.60), (1.04, 1.90), (.80, 2.24), (.46, 2.46), (.16, 2.54)]
def topz(r):
    for (r1, z1), (r0, z0) in zip(PR[1:], PR[2:]):
        if r >= r0: return lerp(z0, z1, (r - r0) / (r1 - r0))
    return PR[-1][1]
ANG = {1: 45, 2: 135}
# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('hub', (0, 0, 1.45), (0, 0, 1.65), 'root')
m.bone('bell', (0, 0, 1.70), (0, 0, 2.2), 'hub')
m.bone('rim', (0, 0, 1.62), (0, 0, 1.40), 'bell')
m.bone('shine', (0, 0, 1.70), (0, 0, 2.0), 'bell')
m.bone('core', (0, 0, 1.45), (0, 0, 1.00), 'hub')
m.bones_lr('eye', (.38, -.88, 1.93), (.38, -1.1, 1.93), 'bell')
m.bones_lr('lid', (.38, -.88, 1.93), (.38, -.88, 2.1), 'bell')
A = [(.34, 1.44), (.50, 1.12), (.58, .80), (.70, .46), (.94, .19), (1.24, .10), (1.50, .22), (1.55, .48), (1.36, .56)]
for s, k in (('_l', 1), ('_r', -1)):
    for i, a in ANG.items():
        a *= k
        for j, (p, q) in enumerate(((0, 2), (2, 4), (4, 6), (6, 8))): m.bone(f'arm{i}{"abcd"[j]}{s}', polar(a, *A[p]), polar(a, *A[q]), f'arm{i}{"abcd"[j - 1]}{s}' if j else 'hub')
        m.bone(f'seat{i}{s}', polar(a, 1.22, .24), polar(a, 1.22, .4), f'arm{i}c{s}')
m.bone('halo', (0, 0, .10), (0, 0, .3), 'root', hidden=True)

# ---- the bell
def rimw(n):
    for i in range(n, len(m.v)):
        x = 1 - ramp(m.v[i].z, 1.44, 1.86); m.w[i] = {'bell': 1 - x + 1e-6, 'rim': x + 1e-6}
n = len(m.v); m.lathe('bell', (0, 0, 0), PR, PEARL, seg=16); rimw(n)
paint(m, n, lambda v, c: tuple(lerp(a, b, ramp(v.z, 1.5, 2.15)) * lerp(.85, 1.0, ramp(v.z, 1.45, 2.3)) for a, b in zip(rgb('#f58fa0'), rgb(PEARL))))
V = []; W = []; q = 16
for i in range(q):       # the skirt: scallops in the player's colour
    a = 360 * i / q; V += [polar(a, 1.13, 1.66), polar(a, 1.23, 1.50), polar(a, 1.36 if i % 2 else 1.26, 1.26 if i % 2 else 1.43)]; W += [{'rim': .5, 'bell': .5}, {'rim': 1}, {'rim': 1}]
m.sheet(V, [f for i in range(q) for f in ([3 * i + 1, 3 * ((i + 1) % q) + 1, 3 * ((i + 1) % q), 3 * i], [3 * i + 2, 3 * ((i + 1) % q) + 2, 3 * ((i + 1) % q) + 1, 3 * i + 1])], W, TEAM, thick=.05)
m.lathe('rim', (0, 0, 1.43), [(1.0, 0), (.5, .10)], VIO, seg=12)
# four rings of light on top, as a moon jelly has them
for c in (0, 90, 180, 270):
    P = []
    for e in (-150, -90, -30, 30, 90, 150):
        x = .50 - .25 * cos(math.radians(e)); y = .25 * sin(math.radians(e)); r = math.hypot(x, y); p = polar(c + math.degrees(math.atan2(y, x)), r, 0); P.append((p.x, p.y, topz(r) + .035))
    m.tube(P, .062, '#3fe0d6', 'shine', seg=4, glow=2)
for i in range(12):
    if i in (0, 1, 11): continue
    p = polar(30 * i, 1.05, 1.86); m.ball('shine', p, .08, SPOT, seg=4, rings=2, glow=2)
# ---- a sleepy, kind face
m.ball('eye_l', (.38, -.88, 1.93), .27, EYE, seg=8, rings=5, mirror=True, shade=.05)
m.ball('eye_l', (.385, -1.07, 2.01), (.13, .085, .14), PUP, seg=6, rings=3, mirror=True)
m.ball('eye_l', (.425, -1.12, 2.10), .046, '#ffffff', seg=4, rings=2, mirror=True)
m.lathe('lid_l', (.38, -.88, 1.93), [(.32, .08), (.21, .295)], '#e0788c', seg=8, rot=rx(52) * ry(12), mirror=True)
m.tube([(-.13, -1.13, 1.70), (-.07, -1.165, 1.645), (.07, -1.165, 1.645), (.13, -1.13, 1.70)], [.02, .034, .034, .02], '#8a2f4a', 'bell', seg=4)
# ---- the lamp below and the arms
m.tube([(0, 0, 1.45), (0, 0, 1.12)], [.12, .10], VIO, 'core', seg=5)
m.lathe('core', (0, 0, .94), [(.08, -.28), (.27, -.12), (.31, .05), (.14, .22)], SPOT, seg=8, glow=3)
for s, k in (('_l', 1), ('_r', -1)):
    for i, a in ANG.items():
        m.limb([polar(a * k, r, z) for r, z in A], [.16, .18, .175, .165, .155, .145, .125, .10, .05], [f'arm{i}{c}{s}' for c in 'abcd'], [2, 4, 6], [VIO, '#7a4fb4', '#c77fd0', '#ffa9c0', PEARL], seg=5, under=(5, PEARL), dark=.8)
m.tube([(1.0 * cos(2 * pi * i / 15), 1.0 * sin(2 * pi * i / 15), .08) for i in range(16)], .05, SPOT, 'halo', seg=3, glow=2.5)

# ---- motion
ARMS = [(f'arm{i}', s, a * k) for s, k in (('_l', 1), ('_r', -1)) for i, a in ANG.items()]
def arms(fn):
    """fn(number, part 0..3) -> degrees outwards for each bone of each arm."""
    return {f'{n}{"abcd"[j]}{s}': out(a, fn(i, j)) for i, (n, s, a) in enumerate(ARMS) for j in range(4)}
def pulse(k): return {'rim': size(1 - .20 * k, 1 - .20 * k, 1 + .22 * k), 'bell': size(1 - .05 * k, 1 - .05 * k, 1 + .07 * k)}
def lids(k): e = size(1 - .16 * ramp(k, .5, 1)); return {'lid_l': rx(-98 * k), 'lid_r': rx(-98 * k), 'eye_l': e, 'eye_r': e}
def idle(t):
    k = track(t, (0, 0), (.22, 1), (.62, -.25), (1, 0)); bl = bump(t, .66, .72, .80)
    return merge({'hub': move(0, 0, .07 * track(t, (0, 0), (.32, 1), (1, 0))) * ry(2 * wave(t))}, pulse(k), lids(.20 + .8 * bl), {'core': size(1 + .12 * wave(t, .1)) * ry(5 * wave(t, -.1))}, arms(lambda i, j: 5 * wave(t, .1 * i - .13 * j) + (3 if j == 0 else 0) * k))
def walk(t):
    k = track(t, (0, 0), (.24, 1), (.62, -.35), (1, 0)); g = track(t, (0, 0), (.34, 1), (1, 0))
    p = merge({'hub': move(0, -.10 * g, .14 * g) * rx(-15 - 5 * k), 'bell': rx(2 * k)}, pulse(1.25 * k), lids(.10), {'core': rx(18 + 8 * wave(t, -.1))}, arms(lambda i, j: 4 * wave(t, .5 * (i % 2) - .15 * j) - (4 if j else 0) * k))
    for i, (n, s, a) in enumerate(ARMS):
        for j in range(4): p[f'{n}{"abcd"[j]}{s}'] = rx(-(16, 10, 4, 0)[j] - 7 * wave(t, -.12 * j - .05)) * p[f'{n}{"abcd"[j]}{s}']
    return p
def light(t):
    c = track(t, (0, 0), (.32, 1), (.40, 1), (.50, 0), (1, 0)); f = track(t, (.38, 0), (.52, 1), (.72, .9), (1, 0)); hl = track(t, (.40, .001), (.86, 3.2), (1, 3.4))
    p = merge({'hub': move(0, 0, .04 * c + .16 * f)}, pulse(1.2 * c - 1.1 * f), lids(.2 + .8 * c - .25 * f), {'core': size(1 - .35 * c + .75 * f)}, arms(lambda i, j: -(8, 6, -4, 6)[j] * c + (20, 14, 6, -10)[j] * f))
    if .41 < t < .97: p['halo'] = size(hl, hl, 1.6 * (1 - ramp(t, .74, .97)))
    return p
def scoop(t):
    # reaches wide and down, gathers four, tucks them in
    o = track(t, (0, 0), (.30, 1), (.42, 1), (.62, 0), (1, 0)); g = track(t, (.42, 0), (.62, 1), (.82, 1), (1, 0)); w = wave(t, 0, 3) * bump(t, .6, .7, .85)
    return merge({'hub': move(0, 0, -.22 * o + .16 * g) * ry(2 * w)}, pulse(-.8 * o + .9 * g), lids(.1 + .6 * g), {'core': size(1 + .25 * g)}, arms(lambda i, j: (34, 12, -12, -30)[j] * o + (-10, 6, 24, 48)[j] * g + 2 * w))
def death(t):
    s = bump(t, 0, .14, .32); d = track(t, (.12, 0), (.55, 1), (.64, .92), (.74, 1), (1, 1)); e = ramp(t, .35, .8); fl = 1 - ramp(t, .1, .5) * .75 + .3 * wave(t, 0, 9) * bump(t, .05, .2, .5)
    return merge({'hub': move(0, 0, .12 * s - 1.22 * d) * ry(9 * d)}, {'bell': size(1 + .10 * d, 1 + .10 * d, 1 - .42 * e) * ry(158 * ramp(t, .16, .60) + 8 * bump(t, .58, .68, .82)) * rx(-12 * e) * move(0, 0, .10 * e), 'rim': size(1 - .2 * s + .16 * e, 1 - .2 * s + .16 * e, 1 - .3 * e)}, lids(.2 - .3 * s + .85 * e), {'core': size(max(fl, .2)) * ry(70 * e) * move(.25 * e, -.35 * e, .25 * e), 'shine': size(1 - .16 * ramp(t, .3, .7) + .06 * bump(t, .5, .55, .6))},
                 arms(lambda i, j: -8 * s + (80, 0, -70, -70)[j] * d + (6 * (-1) ** i if j else 0) * d))
def spawn(t):
    # a closed bud that opens like an umbrella
    o = track(t, (0, 0), (.42, .12), (.62, 1.16), (.78, .95), (1, 1)); g = track(t, (0, .03), (.35, .85), (.55, 1), (1, 1))
    return merge({'root': size(g), 'hub': move(0, 0, track(t, (0, -.7), (.4, -.35), (.68, .14), (1, 0))) * rz(120 * (1 - ramp(t, 0, .65))), 'bell': size(lerp(.50, 1, o), None, lerp(1.25, 1, o)), 'rim': size(lerp(.55, 1, o), None, lerp(1.2, 1, o))}, lids(track(t, (0, 1), (.6, 1), (.75, -.1), (1, .2))),
                 {'core': size(track(t, (0, .3), (.5, .5), (.66, 1.5), (1, 1)))}, arms(lambda i, j: (-12, -8, 10, 30)[j] * (1 - o)))
m.clip('idle', 2.8, idle); m.clip('walk', 1.2, walk, speed=2.2)
m.clip('attack_a', 1.2, light); m.attack('attack_a', 'Kind light', 'area', .60, 0.0, SPOT, damage='heal', radius=4.5, effect='heal', bone='core', at=(0, 0, 1.2), about='Heals whoever is in her light.')
m.clip('special', 1.5, scoop); m.attack('special', 'Gather', 'self', .90, 2.0, TEAL2, radius=2.0, bone='core', at=(0, 0, 1.0), about='Takes up to four friends into her arms (bones seat1_l, seat1_r, seat2_l, seat2_r).')
m.clip('death', 1.6, death); m.clip('spawn', 1.1, spawn)
m.done()
