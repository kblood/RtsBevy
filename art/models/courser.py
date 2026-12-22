"""Courser: a seahorse that bounds on the coil of its tail as on a spring, with two fins like the wings of Pegasus."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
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

CORAL, TEAL, VIOLET, SAND, LIGHT = '#ff7d6b', '#1f9e9a', '#4b2f7a', '#f0d9ae', '#7dfff0'
WHITE, DARK = '#fbf7ee', '#1c1030'
m = Lean('courser', 'Courser', height=2.2, side='brine', about='A proud seahorse on a spring of its own tail. Leaps over the front into the rear.')
# ---- the tail: a cone-shaped spring, thick above, wide below
TN = 10; TURN = 2.6; A0 = pi / 2
def helix(u):
    a = A0 + 2 * pi * TURN * u; r = lerp(.06, .42, smooth(u * 1.9)); z = lerp(.86, .125, clamp(u / .72) ** .85)
    if u > .93: z += (u - .93) * 2.2; r += (u - .93) * 1.4
    return Vector((r * cos(a), .02 + r * sin(a), z))
m.bone('root', (0, 0, 0), (0, 0, .1))
m.bone('hip', (0, .02, .84), (0, -.03, 1.12), 'root')
TH = [helix((i + .5) / TN) for i in range(TN)]
for i, h in enumerate(TH): m.bone(f't{i}', h, h + Vector((0, 0, .1)), 'root')
m.bone('chest', (0, -.03, 1.12), (0, .06, 1.45), 'hip')
m.bone('neck', (0, .06, 1.45), (0, .04, 1.72), 'chest')
HD = Vector((0, .02, 1.75))
m.bone('head', HD, HD + Vector((0, -.4, 0)), 'neck')
m.bone('snout', HD + Vector((0, -.18, .02)), HD + Vector((0, -.6, -.1)), 'head')
EY = HD + Vector((.165, -.10, .10))
m.bones_lr('lid', EY, EY + Vector((0, 0, .1)), 'head')
W0, W1 = Vector((.20, .12, 1.36)), Vector((.50, .24, 1.50))
m.bones_lr('wing', W0, W1, 'chest')
m.bones_lr('tipw', W1, Vector((.85, .36, 1.62)), 'wing')
m.bone('fin', (0, .24, 1.08), (0, .5, 1.1), 'hip')
m.bone('crest', HD + Vector((0, .06, .16)), HD + Vector((0, .16, .45)), 'head')

BODY, BELLY, RIDGE = '#ff7258', '#ffe2b0', '#6b3f9c'      # strong on pale sand: a violet back, a striped spring
def paint(n, fn):
    for i in range(n, len(m.v)):
        c = fn(m.v[i])
        if c: m.c[i] = tuple(clamp(x * (.9 + .16 * clamp((m.v[i].z - .1) / 1.8))) for x in rgb(c))
K = 27; pts = [helix(i / (K - 1)) for i in range(K)]
n = len(m.v)
m.tube(pts, [lerp(.185, .125, (i / (K - 1)) ** .7) * (1.06 if i % 2 else .94) * (1 if i < K - 1 else .35) for i in range(K)], BODY, [f't{i}' for i in range(TN)], seg=6, blendness=1)
for i in range(K):          # rings of coral and sand
    for j in range(6): m.c[n + i * 6 + j] = tuple(x * (.88 + .02 * i / K) for x in rgb(BODY if i % 6 < 3 else RIDGE))
# ---- body: ridged like armour, sand-coloured belly
ST = [(.04, .78, .19), (.0, .88, .28), (-.05, .98, .33), (-.08, 1.08, .40), (-.07, 1.18, .375), (-.03, 1.29, .40), (.04, 1.39, .32), (.10, 1.49, .28), (.12, 1.60, .20), (.07, 1.72, .19)]
n = len(m.v); m.tube([(0, y, z) for y, z, r in ST], [(r * .88, r) for y, z, r in ST], BODY, 'hip', seg=10)
for i in range(n, len(m.v)):
    z = m.v[i].z; a, b = ramp(z, 1.02, 1.24), ramp(z, 1.40, 1.60); m.w[i] = {k: v for k, v in {'hip': 1 - a, 'chest': a * (1 - b), 'neck': a * b}.items() if v > 0}
def mid(z):
    for a, b in zip(ST, ST[1:]):
        if z <= b[1]: return lerp(a[0], b[0], clamp((z - a[1]) / (b[1] - a[1])))
    return ST[-1][0]
paint(n, lambda v: BELLY if v.y - mid(v.z) < -.10 else BODY if v.y < mid(v.z) + .08 else RIDGE)
# ---- head: a horse with a trumpet
n = len(m.v)
m.ball('head', HD + Vector((0, -.04, .05)), (.185, .24, .20), BODY, seg=10, rings=6, rot=rx(-10))
m.tube([HD + Vector(p) for p in ((0, -.16, .03), (0, -.34, -.03), (0, -.54, -.085), (0, -.66, -.115))], [.145, .098, .092, .135], BODY, 'snout', seg=8)
paint(n, lambda v: BELLY if v.y < HD.y - .5 or v.z < HD.z - .10 else BODY)
m.ball('snout', HD + Vector((0, -.655, -.114)), (.09, .025, .09), '#7c1f3a', seg=7, rings=4, rot=rx(-15))
m.ball('head', EY, (.12, .13, .13), WHITE, seg=8, rings=6, mirror=True, shade=.05)
m.ball('head', EY + Vector((.060, -.068, .035)), (.062, .066, .076), DARK, seg=6, rings=4, mirror=True)
m.lathe('lid_l', EY, [(.16, .0), (.13, .096), (.045, .156)], RIDGE, seg=7, rot=rx(72) * ry(-14), mirror=True)
# coronet of sand spikes in front of the crest, crest and fins in the player's colour
for y, z, r, x in ((-.17, .20, .045, 0), (-.02, .20, .05, .11), (-.02, .20, .05, -.11)): m.spike('crest', HD + Vector((x, y, z)), HD + Vector((x * 1.9, y - .03, z + .20)), r, SAND)
def vane(bone, pts, thick, **kw):       # a fin in the plane x = 0; points (y, z)
    m.plate(bone, pts, thick, TEAM, rot=rz(90), **kw)
vane('crest', [(HD.y + y, HD.z + z) for y, z in ((-.14, .15), (.10, .02), (.24, -.12), (.36, .02), (.28, .10), (.36, .24), (.22, .26), (.20, .42), (.06, .32), (-.04, .44), (-.08, .28))], .12)
vane('fin', [(.20, .92), (.46, .84), (.44, .98), (.60, 1.06), (.48, 1.14), (.56, 1.30), (.36, 1.27), (.20, 1.28)], .11)
# wings
def ww(x, z): k = ramp(x, .30, .52); return {'wing_l': 1 - k, 'tipw_l': k} if 0 < k < 1 else {('tipw_l' if k else 'wing_l'): 1}
q = rz(18) * rx(66)       # leaning far back, so that they show from above on both sides
m.plate('wing_l', [(0, -.11), (.20, -.21), (.32, -.10), (.52, -.17), (.54, .02), (.80, .06), (.58, .22), (.30, .27), (0, .15)], .09, TEAM, at=(.22, .14, 1.36), rot=q, bones=lambda x, z: ww(x + .17, z), mirror=True)
for (y, z, r) in ((-.02, 1.20, .055), (.0, 1.02, .045), (.05, 1.42, .042)): m.ball('hip' if z < 1.1 else 'chest', (.325 if z > 1.1 and z < 1.3 else .275, y, z), (.03, r, r), LIGHT, glow=2.5, seg=6, rings=3, mirror=True)

# ---- poses. The spring hangs between the hip and its foot
REST = Vector((0, .02, .84))
def spring(p, foot=(0, 0, 0), follow=0.0, spin=0.0, wide=1.0):
    d = m.deltas(p, 'hip')['hip']; q = p.get('hip', Pose()).q; r0 = m.deltas({'root': p['root']} if 'root' in p else {}, 'root')['root'].inverted()
    d = r0 @ d; top = d @ REST - REST; foot = Vector(foot); tw = rz(spin).q
    for i, h in enumerate(TH):
        k = smooth(clamp(i / (TN - 4))); c = Vector((h.x * wide, .02 + (h.y - .02) * wide, h.z)); c = Vector((0, .02, 0)) + tw @ (c - Vector((0, .02, 0)))
        flat = c + top.lerp(foot, k); v = flat.lerp(d @ h, follow) - h
        p[f't{i}'] = Pose((Quaternion().slerp(q, follow) if follow < 1 else q) @ tw, v)
    return p
def lids(k): return {'lid_l': rx(-125 * k), 'lid_r': rx(-125 * k)}
def wings(up, tip=None, back=0): 
    tip = up * .8 if tip is None else tip
    return {'wing_l': rz(back) * ry(-up), 'wing_r': rz(-back) * ry(up), 'tipw_l': ry(-tip), 'tipw_r': ry(tip)}
def idle(t):
    w = wave(t); bl = bump(t, .50, .53, .57); b = -.045 + .045 * cos(4 * pi * t); turn = track(t, (0, 0), (.12, 24), (.34, 24), (.48, -26), (.72, -26), (.88, 0), (1, 0))
    p = {'hip': move(.02 * w, 0, b) * ry(2.5 * w), 'chest': rx(2 * wave(t, .1, 2)), 'neck': rz(turn * .35) * rx(3 * wave(t, .2, 2)), 'head': rz(turn * .65) * rx(3 * wave(t, .35, 2)), 'crest': rx(5 * wave(t, .5, 2)),
         'fin': rz(14 * wave(t, 0, 4))}
    p.update(wings(8 * wave(t, .1, 2), 12 * wave(t, .3, 2))); p.update(lids(.2 + .75 * bl)); return spring(p)
WALK, HOLD, REACH = .74, .36, .46
def walk(t):
    z = track(t, (0, .06), (.17, -.33), (HOLD, .16)) if t < HOLD else None
    if z is None: k = (t - HOLD) / (1 - HOLD); z = lerp(.16, .06, k) + 4 * .62 * k * (1 - k); foot = (0, lerp(REACH, -REACH, smooth(k)), max(0, 4 * .42 * k * (1 - k)))
    else: foot = (0, lerp(-REACH, REACH, t / HOLD), 0)
    lean = track(t, (0, 8), (.17, -4), (HOLD, -24), (.62, -12), (.85, 8), (1, 8)); hd = track(t, (0, -4), (.17, 8), (HOLD, 14), (.65, 6), (1, -4))
    p = {'hip': move(0, 0, z) * rx(lean), 'chest': rx(-lean * .3 - 4), 'neck': rx(hd * .5), 'head': rx(hd * .8 - lean * .3), 'crest': rx(track(t, (0, -14), (.2, 14), (.5, 22), (.8, -4), (1, -14))), 'fin': rz(10 * wave(t, 0, 2))}
    p.update(wings(track(t, (0, 34), (.17, 10), (HOLD, -34), (.62, 26), (1, 34)), track(t, (0, 20), (.2, 36), (HOLD, -10), (.6, 20), (1, 20)))); p.update(lids(.2)); return spring(p, foot)
def attack(t):
    z = track(t, (0, 0), (.24, -.34), (.44, .42), (.60, .36), (.80, -.12), (.90, .03), (1, 0)); lean = track(t, (0, 0), (.24, -14), (.44, 34), (.60, 30), (.80, -6), (1, 0))
    fy = track(t, (0, 0), (.27, 0), (.46, -1.05), (.56, -.95), (.76, 0), (1, 0)); fz = track(t, (0, 0), (.27, 0), (.46, .62), (.56, .55), (.76, 0), (1, 0))
    p = {'hip': move(0, track(t, (0, 0), (.24, .10), (.44, -.05), (.8, 0), (1, 0)), z) * rx(lean), 'chest': rx(-lean * .25), 'neck': rx(-lean * .4), 'head': rx(-lean * .45), 'crest': rx(-lean * .6), 'fin': rz(14 * wave(t, 0, 3))}
    p.update(wings(track(t, (0, 0), (.24, -22), (.44, 44), (.62, 34), (.8, -16), (1, 0)))); p.update(lids(track(t, (0, .2), (.24, .5), (.8, .5), (1, .2)))); return spring(p, (0, fy, fz))
def leap(t):
    z = track(t, (0, 0), (.20, -.42), (.30, .30)) if t < .30 else None
    if z is None:
        k = clamp((t - .30) / .48); z = lerp(.30, .0, k) + 4 * 1.45 * k * (1 - k)
        if t > .78: z = track(t, (.78, 0), (.86, -.36), (.94, .06), (1, 0))
    spin = -360 * ramp(t, .32, .74); f = ramp(t, .30, .40) * (1 - ramp(t, .66, .76))
    p = {'hip': move(0, 0, z) * rx(track(t, (0, 0), (.2, 10), (.3, 0)) + spin if t < .78 else 0), 'neck': rx(-14 * f), 'head': rx(10 * bump(t, .1, .2, .3) - 14 * f + 12 * bump(t, .78, .86, .96)), 'crest': rx(20 * f), 'fin': rz(12 * wave(t, 0, 4))}
    p.update(wings(track(t, (0, 0), (.20, -30), (.32, 46), (.5, 20), (.72, 50), (.86, -10), (1, 0)))); p.update(lids(track(t, (0, .2), (.2, .6), (.4, .1), (1, .2))))
    return spring(p, (0, 0, max(0, z) if .30 < t < .78 else 0), f)
def death(t):
    # a last boing, then it falls on its side and the spring runs out
    z = track(t, (0, 0), (.14, -.30), (.28, .22), (.58, -.48), (.68, -.40), (.76, -.49), (1, -.49)); k = ramp(t, .22, .58); f = ramp(t, .20, .42)
    p = {'hip': move(-.30 * k, 0, z) * ry(track(t, (0, 0), (.14, -8), (.58, 92), (.68, 84), (.76, 90), (1, 90))) * rz(20 * k), 'chest': ry(track(t, (.3, 0), (.62, 10), (1, 4))), 'neck': ry(track(t, (.3, 0), (.55, -30), (.72, 14), (1, 8))) * rx(-14 * k),
         'head': ry(track(t, (.3, 0), (.55, -24), (.74, 10), (1, 6))) * rx(-10 * k), 'crest': rx(24 * k), 'fin': rz(10 * wave(t, 0, 3) * (1 - k))}
    p.update(wings(track(t, (0, 0), (.14, -20), (.3, 50), (.6, 10), (1, -18)))); p.update(lids(track(t, (0, .2), (.1, 0), (.45, .1), (.62, .95), (1, .95)))); return spring(p, (0, 0, 0), f, wide=1)
def spawn(t):
    s = lerp(.3, 1, ramp(t, 0, .4)); z = track(t, (0, -.55), (.22, -.55), (.46, .45), (.66, -.22), (.80, .10), (.90, -.03), (1, 0)); fz = track(t, (.30, 0), (.46, .28), (.60, 0), (1, 0))
    c = track(t, (0, 1), (.2, 1), (.44, -.2), (.7, .1), (1, 0))
    p = {'root': size(s), 'hip': move(0, 0, z), 'chest': rx(-22 * c), 'neck': rx(-30 * c), 'head': rx(-26 * c), 'crest': rx(-30 * c), 'fin': rz(20 * wave(t, 0, 4) * (1 - t))}
    p.update(wings(track(t, (0, -50), (.22, -50), (.46, 52), (.68, 6), (.84, 20), (1, 0)))); p.update(lids(track(t, (0, 1), (.25, 1), (.42, 0), (1, .2)))); return spring(p, (0, 0, fz), spin=-200 * (1 - ramp(t, 0, .6)))
m.clip('idle', 2.8, idle)
m.clip('walk', WALK, walk, speed=2 * REACH / (HOLD * WALK))
m.clip('attack_a', .95, attack)
m.attack('attack_a', 'Spring kick', 'melee', .43, 1.6, SAND, bone='t9', at=tuple(TH[-1]), about='Leans back and kicks with the whole coil.')
m.clip('special', 1.25, leap)
m.attack('special', 'Leap', 'leap', 1.0, 8.0, LIGHT, radius=1.2, bone='root', about='Somersaults over the front line into the rear.')
m.clip('death', 1.5, death)
m.clip('spawn', 1.1, spawn)
m.done()
