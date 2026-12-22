"""Urchin: a ball of spines with a worried face. Rolls on a tread of spines in the player's colour, bursts, and stands there naked."""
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
m = Lean('urchin', 'Urchin', height=1.0, side='brine', about='A rolling ball of spines with a worried face. Rolls into the enemy and bursts.')
C = Vector((0, 0, .5)); R = .31
def fib(n, off=0.0):
    return [Vector((math.sqrt(1 - z * z) * cos(i * 2.39996 + off), math.sqrt(1 - z * z) * sin(i * 2.39996 + off), z)) for i in range(n) for z in [1 - 2 * (i + .5) / n]]

# ---- bones: the ball rolls, the shell only swells, ten tufts of spines fly off by themselves
m.bone('root', (0, 0, 0), (0, 0, .1))
m.bone('ball', C, C + Vector((0, 0, .3)), 'root')
m.bone('shell', C, C + Vector((0, -.2, 0)), 'ball')
EYE = Vector((.155, -.255, .665)); FW = Vector((0, -.86, .51))       # the face looks up a little: the player is above
m.bones_lr('eye', EYE, EYE + Vector((0, -.12, 0)), 'ball')
m.bones_lr('pupil', EYE + FW * .1, EYE + FW * .2, 'eye')
m.bones_lr('lid', EYE, EYE + Vector((0, 0, .15)), 'eye')
m.bone('mouth', (0, -.31, .47), (0, -.40, .47), 'shell')
TUFT = [d for d in fib(12, .5) if d.y > -.80]
for i, d in enumerate(TUFT): m.bone(f's{i}', C + d * .27, C + d * .5, 'ball')
m.bone('flash', C, C + Vector((0, 0, .3)), 'root', hidden=True)
m.bone('ring', (0, 0, .06), (0, 0, .3), 'root', hidden=True)

# ---- shell and face
m.ball('shell', C, R, VIOLET, seg=9, rings=6, color2='#7a4fb5')
m.ball('eye_l', EYE, (.145, .13, .155), WHITE, seg=7, rings=5, mirror=True, shade=.05)
m.ball('pupil_l', EYE + FW * .118 + Vector((-.02, 0, 0)), (.075, .04, .088), DARK, seg=6, rings=3, rot=rx(30), mirror=True)
m.ball('pupil_l', EYE + FW * .155 + Vector((.012, .02, .035)), (.028, .016, .03), WHITE, seg=4, rings=3, mirror=True)
m.lathe('lid_l', EYE, [(.184, .0), (.152, .112), (.055, .180)], '#9a6cd6', seg=7, rot=rx(74) * ry(-16), mirror=True)
m.ball('mouth', (0, -.30, .465), (.095, .05, .055), '#7c1f3a', seg=6, rings=3)
for x in (-.032, .032): m.box('mouth', (x, -.345, .488), (.056, .03, .06), WHITE)

# ---- spines: dark at the root, coral, light tips. The stripe over the top in the player's colour is the tread of a tyre
def spine(d, bone, r, ln, team):
    a = C + d * .26; s = d.orthogonal().normalized(); u = d.cross(s); k = 4; n = len(m.v); ring = []
    for h, q in ((0, 1.0), (.52, .74)): ring += [a + d * ln * h + (s * cos(2 * pi * j / k) + u * sin(2 * pi * j / k)) * r * q for j in range(k)]
    f = [[j, (j + 1) % k, k + (j + 1) % k, k + j] for j in range(k)] + [[k + j, k + (j + 1) % k, 2 * k] for j in range(k)]
    m.raw(ring + [a + d * ln], f, bone, TEAM if team else CORAL)
    for j in range(2 * k + 1):
        q = 0 if j < k else 1 if j < 2 * k else 2; lit = .86 + .2 * clamp((m.v[n + j].z - .1) / .8)
        c = rgb(('#9a9a9a', '#ffffff', '#ffffff')[q] if team else ('#4b2f7a', '#7d4cb8', '#ff8f78')[q]); m.c[n + j] = tuple(clamp(x * lit) for x in c)
face = Vector((0, -.94, .34)).normalized()
def nearest(d): return 's%d' % max(range(len(TUFT)), key=lambda i: TUFT[i].dot(d))
dirs = []
for i in range(8):          # the tread: a meridian from the forehead over the top, the back and under
    a = math.radians(74 + 29.5 * i); d = Vector((0, -cos(a), sin(a))); dirs.append(d); spine(d, nearest(d), .150, .30, True)
for d in fib(27, .9):          # few and thick: a star, not a fluff
    if face.dot(d) > .60 or abs(d.x) < .27: continue
    spine(d, nearest(d), .135, .31, False)
m.ball('flash', C, .42, LIGHT, seg=6, rings=4, glow=2)
m.tube([(.9 * cos(2 * pi * i / 10), .9 * sin(2 * pi * i / 10), .06) for i in range(11)], [(.08, .05)] * 11, LIGHT, 'ring', seg=3, glow=2, cap=False)

# ---- poses
def lids(k, kr=None): k = max(k, 0); return {'lid_l': rx(-125 * k), 'lid_r': rx(-125 * (k if kr is None else kr))}
def look(x, z): return {'pupil_l': move(x, 0, z), 'pupil_r': move(x, 0, z)}
def spines(fn):
    """fn(i, direction) -> (length, way out, drop)"""
    p = {}
    for i, d in enumerate(TUFT):
        s, out, drop = fn(i, d); v = d * out; p[f's{i}'] = move(v.x, v.y, v.z - drop) * size(s)
    return p
def idle(t):
    b = bump(t, .60, .63, .67) + bump(t, .70, .73, .77); hop = bump(t, .30, .37, .44)
    lx = track(t, (0, 0), (.10, .035), (.26, .035), (.34, -.04), (.55, -.04), (.62, 0), (1, 0))
    return merge({'root': move(0, 0, .07 * hop), 'ball': rz(-260 * lx) * ry(5 * wave(t)), 'shell': size(1 + .03 * wave(t, 0, 2))},
                 lids(.12 + .8 * b), look(lx, .01), spines(lambda i, d: (1 + .09 * wave(t, i * .31, 2) + .12 * hop, 0, 0)))
WALK = .85
def walk(t):
    return merge({'root': move(0, 0, .035 * abs(wave(t, 0, 1.5 * 2 / 1.5)) ), 'ball': rx(-360 * t) * move(0, 0, 0)}, lids(.05),
                 {'pupil_l': move(.03 * wave(t), 0, .03 * wave(t, .25)), 'pupil_r': move(-.03 * wave(t), 0, .03 * wave(t, .25))},
                 spines(lambda i, d: (1.04, 0, 0)))
def attack(t):
    k = track(t, (0, 1), (.20, .74), (.30, .72), (.40, 1.34), (.46, .80), (.60, .92), (1, 1)); fly = 1.7 * clamp((t - .40) / .22) ** .7
    grow = track(t, (0, 1), (.2, .62), (.32, .62), (.40, 1.35), (.55, 1.1), (.62, .01), (.68, .01), (.86, 1.15), (1, 1)); gone = t > .63
    sh = .025 * wave(t, 0, 16) * bump(t, .12, .3, .42)
    p = merge({'root': move(sh, 0, .22 * bump(t, .32, .42, .56)), 'ball': rx(track(t, (0, 0), (.25, 14), (.4, -18), (.6, 0))), 'shell': size(k),
               'eye_l': size(track(t, (0, 1), (.4, 1), (.46, 1.25), (.62, 1.2), (.9, 1))), 'eye_r': size(track(t, (0, 1), (.4, 1), (.46, 1.25), (.62, 1.2), (.9, 1)))},
              lids(track(t, (0, .12), (.2, .75), (.36, .85), (.43, 0), (.62, 0), (.68, .9), (.74, 0), (1, .12))),
              look(0, track(t, (0, .01), (.5, 0), (.62, -.05), (.8, -.05), (1, .01))),
              spines(lambda i, d: (grow, 0 if gone else fly + .30 * (k - 1), 0)))
    f = bump(t, .36, .43, .54)
    if f > .01: p['flash'] = size(1.25 * f)
    r = ramp(t, .40, .66)
    if 0 < r < 1: p['ring'] = size(.3 + 1.9 * r, .3 + 1.9 * r, 1.2 * (1 - r) + .01)
    return p
def death(t):
    pop = .24; k = track(t, (0, 1), (pop, 1.4), (pop + .05, .9), (.5, .7), (1, .75)); u = clamp((t - pop) / .42)
    def fl(i, d):
        if t < pop: return 1 + 1.2 * (k - 1), .28 * (k - 1), 0
        out = .15 + (.62 + .10 * (i % 3)) * (1 - (1 - u) ** 2); z = .5 + d.z * (.27 + out)          # where it is now; then it falls to the ground
        z1 = z + 1.1 * u * (1 - u); land = .13 + .02 * (i % 2)
        return 1.0 - .2 * u, out, z - lerp(z1, land, u ** 1.5)
    fall = track(t, (0, 0), (pop, .12), (.36, .2), (.55, -.40), (.62, -.33), (.70, -.42), (1, -.42))
    e = ramp(t, pop, .8); bo = abs(sin(9 * e)) * (1 - e) * .40
    p = merge({'shell': move(0, 0, fall) * size(k * (1 + .5 * e), k * (1 + .5 * e), max(k * (1 - .68 * e), .1)),
               'eye_l': move(.24 * e, -.30 * e, -.43 * e + bo) * rx(-300 * e), 'eye_r': move(-.12 * e, -.52 * e, -.43 * e + bo * .8) * rx(-345 * e),
               'mouth': size(1 - .9 * e)}, lids(0), spines(fl))
    f = bump(t, pop - .05, pop + .02, pop + .13)
    if f > .01: p['flash'] = size(1.2 * f)
    return p
def spawn(t):
    z = track(t, (0, -.42), (.30, .28), (.52, 0), (.62, .07), (.72, 0)); s = track(t, (0, .3), (.3, .85), (.52, 1), (1, 1))
    return merge({'root': move(0, 0, z), 'ball': rx(-360 * ramp(t, .0, .52)), 'shell': size(s * (1 + .12 * bump(t, .46, .53, .62)), s * (1 + .12 * bump(t, .46, .53, .62)), s * (1 - .2 * bump(t, .46, .53, .62))),
                  'eye_l': size(s), 'eye_r': size(s)}, lids(track(t, (0, 1), (.62, 1), (.76, 0), (1, .12))), look(0, .01),
                 spines(lambda i, d: (track(t, (0, .05), (.50 + .025 * i, .12), (.62 + .025 * i, 1.3), (.74 + .025 * i, 1), (1, 1)), 0, 0)))
m.clip('idle', 2.6, idle)
m.clip('walk', WALK, walk, speed=2 * pi * .5 / WALK)
m.clip('attack_a', 1.1, attack)
m.attack('attack_a', 'Burst', 'area', .47, 1.0, LIGHT, radius=2.0, bone='ball', at=tuple(C), about='Swells and throws all its spines around.')
m.clip('death', 1.4, death)
m.clip('spawn', 1.1, spawn)
m.done()
