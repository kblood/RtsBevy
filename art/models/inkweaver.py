"""Inkweaver: a sly old octopus with a great bald bag of a head, half-shut eyes and two arms always raised like a conductor."""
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

VIO, VIO2, CORAL, CORAL2, SAND, SPOT, INK, EYE, PUP = '#4b2f7a', '#8a5fd0', '#ff7d6b', '#ffa58f', '#f0d9ae', '#7dfff0', '#1d1236', '#ffe9b8', '#160d26'
m = Lean('inkweaver', 'Inkweaver', height=2.2, side='brine', about='A sly old octopus. Hides its friends in ink and does not let go of what it has caught.')

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('hips', (0, 0, .78), (0, 0, .98), 'root')
m.bone('head', (0, -.02, .98), (0, -.05, 1.3), 'hips')
m.bone('mantle', (0, .08, 1.34), (0, .30, 1.70), 'head')
m.bone('crown', (0, .40, 1.80), (0, .60, 2.10), 'mantle')
m.bones_lr('eye', (.35, -.33, 1.27), (.35, -.48, 1.27), 'head')
m.bones_lr('lid', (.35, -.33, 1.27), (.35, -.33, 1.45), 'head')
m.bones_lr('ear', (.44, .30, 1.80), (.75, .42, 1.98), 'mantle')
m.bone('siphon', (-.26, -.24, .98), (-.42, -.44, .98), 'head')
ANG = {1: 56, 2: 100, 3: 146}
for s, k in (('_l', 1), ('_r', -1)):
    for i, a in ANG.items():
        a *= k
        m.bone(f'u{i}{s}', polar(a, .24, .82), polar(a, .66, .95), 'hips'); m.bone(f'l{i}{s}', polar(a, .66, .95), polar(a, 1.02, .08), f'u{i}{s}')
        m.bone(f't{i}{s}', polar(a, 1.02, .08), polar(a, 1.35, .08), f'l{i}{s}')
F = [(.16, -.24, .84), (.46, -.44, .84), (.82, -.50, .98), (1.09, -.50, 1.24), (1.19, -.50, 1.56), (1.13, -.56, 1.84), (.93, -.62, 1.97), (.76, -.64, 1.87), (.81, -.62, 1.72)]
for i, (a, b) in enumerate(((0, 2), (2, 3), (3, 5), (5, 7))): m.bones_lr(f'f{i + 1}', F[a], F[b], f'f{i}' if i else 'hips')
for i in (1, 2): m.bone(f'ink{i}', (0, 0, .5), (0, 0, .8), 'root', hidden=True)

# ---- body: a head that leans back into a great bald bag
n = len(m.v)
B = [((0, .02, .62), .20), ((0, .0, .80), .38), ((0, -.03, 1.02), .40), ((0, .0, 1.24), .40), ((0, .12, 1.46), .50), ((0, .27, 1.72), .56), ((0, .42, 1.96), .46), ((0, .54, 2.12), .24)]
m.limb([p for p, r in B], [r for p, r in B], ['hips', 'head', 'mantle', 'crown'], [1.6, 3.6, 5.6], [VIO, VIO, '#5a3a94', '#6f48b0', VIO2, '#a47be0'], seg=10)
def topspot(v, c):
    h = clamp((v.y * -.3 + v.z - .9) / 1.1); return tuple(x * lerp(.75, 1.12, h) for x in c)
paint(m, n, topspot)
# freckles that shine, on the bag
def onbag(i, ang, k=.98):
    p, r = Vector(B[i][0]), B[i][1]; d = (Vector(B[i + 1][0]) - Vector(B[i - 1][0])).normalized(); s = Vector((1, 0, 0)); u = d.cross(s); return p + (s * cos(ang) + u * sin(ang)) * r * k
for i, a, r in ((5, -.75, .11), (5, pi + .75, .11), (6, -.45, .085), (6, pi + .45, .085), (5, pi / 2, .11)): m.ball('mantle' if i < 6 else 'crown', onbag(i, a), (r, r, r), SPOT, seg=5, rings=2, glow=2.0)
# eyes: big, half shut, bar pupils
m.ball('eye_l', (.37, -.37, 1.29), .285, EYE, seg=9, rings=5, mirror=True, shade=.05)
m.ball('eye_l', (.405, -.585, 1.405), (.165, .075, .085), PUP, seg=6, rings=3, rot=rz(8) * rx(25), mirror=True)
m.lathe('lid_l', (.35, -.33, 1.27), [(.375, .10), (.25, .36)], '#6f48b0', seg=9, rot=rx(44) * ry(10), mirror=True, color2='#9a74dc')
m.plate('ear_l', [(-.06, -.12), (.24, -.16), (.50, .04), (.60, .32), (.36, .28), (.12, .22), (-.06, .16)], .07, TEAM, at=(.46, .30, 1.80), rot=rx(38) * ry(-6), mirror=True)
m.tube([(-.22, -.20, 1.0), (-.36, -.40, .98), (-.44, -.52, 1.00)], [.10, .085, .115], CORAL, 'siphon', seg=6); m.ball('siphon', (-.445, -.53, 1.0), (.08, .05, .08), INK, seg=4, rings=3)
# ---- arms
for s, k in (('_l', 1), ('_r', -1)):
    for i, a in ANG.items():
        a *= k; P = [(.20, .80), (.44, .98), (.68, .94), (.85, .60), (.97, .22), (1.08, .07), (1.26, .06), (1.41, .16), (1.33, .30)]
        m.limb([polar(a + (6 * k if j > 6 else 0), r, z) for j, (r, z) in enumerate(P)], [.18, .175, .16, .14, .12, .105, .09, .07, .035], [f'u{i}{s}', f'l{i}{s}', f't{i}{s}'], [2, 5], [VIO, '#6f48b0', '#c0648a', CORAL, CORAL2], seg=5, under=(5, SAND))
    m.limb([(x * k, y, z) for x, y, z in F], [.17, .16, .15, .14, .14, .16, .185, .17, .06], [f'f{i}{s}' for i in (1, 2, 3, 4)], [2, 3, 5], ['#6f48b0', '#c0648a', CORAL, CORAL, CORAL2], seg=5, under=(1, SAND))
# ---- web between the arms, in the player's colour
al = [(a * k, f'u{i}{s}') for s, k in (('_l', 1), ('_r', -1)) for i, a in ANG.items()] + [(24, 'f1_l'), (-24, 'f1_r')]; al.sort(); q = len(al)
V, W = [], []
for j, (a, b) in enumerate(al):
    a2, b2 = al[(j + 1) % q]; a2 += 360 if a2 < a else 0; mid = (a + a2) / 2
    V += [polar(a, .36, .99), polar(a, .84 if b[0] == 'u' else .62, .84 if b[0] == 'u' else 1.0), polar(mid, .36, .95), polar(mid, .60, .62)]
    lb = lambda z: z.replace('u', 'l') if z[0] == 'u' else z
    W += [{'hips': 1}, {b: .7, lb(b): .31}, {'hips': 1}, {b: .5, b2: .5}]
m.sheet(V, [f for j in range(q) for f in ([4 * j, 4 * j + 1, 4 * j + 3, 4 * j + 2], [4 * j + 2, 4 * j + 3, (4 * j + 5) % (4 * q), (4 * j + 4) % (4 * q)])], W, TEAM)
# ---- ink
for i, bl in ((1, ((0, -.5, .35, .62), (.75, -.05, .3, .55))), (2, ((-.7, -.1, .4, .6), (.1, .7, .35, .62)))):
    for x, y, z, r in bl: m.ball(f'ink{i}', (x, y, z), (r, r, r * .8), INK, seg=8, rings=3, color2='#3f2872', jitter=.04)

# ---- motion
LEGS = [dict(u=f'u{i}{s}', l=f'l{i}{s}', f=f't{i}{s}', phase=ph, bend=tuple(polar(ANG[i] * k, .5, 1))) for s, k, phs in (('_l', 1, (0, .5, 0)), ('_r', -1, (.5, 0, .5))) for i, ph in zip((1, 2, 3), phs)]
def feet(p, off=(0, 0), tip=None, wob=0, t=0):
    """All six feet moved outwards and up by `off`; tip(j) turns the end of an arm upwards."""
    for j, g in enumerate(LEGS):
        k = 1 if j < 3 else -1; a = ANG[j % 3 + 1] * k; h = m.bones[g['l']][1]
        m.reach(p, g['u'], g['l'], h + polar(a, off[0], off[1]), g['bend'], last=g['f'], last_pose=out(a, tip(j) if tip else 5 + 6 * wave(t, j * .29)))
    return p
def lids(k, sly=0): e = size(1 - .14 * ramp(k, .3, 1)); return {'lid_l': rx(-104 * k + sly), 'lid_r': rx(-104 * k - sly), 'eye_l': e, 'eye_r': e}
def ears(a, b=None): return {'ear_l': ry(-a), 'ear_r': ry(a if b is None else b)}
def look(y, p=0): return {'eye_l': rz(y) * rx(p), 'eye_r': rz(y) * rx(p)}
def fronts(l, r=None):
    """l, r: four (forward, sideways) angles, one for each bone of a raised arm; plus is forward and inwards."""
    r = r or l; q = {}
    for i in range(4): q[f'f{i + 1}_l'] = rx(-l[i][0]) * ry(-l[i][1]); q[f'f{i + 1}_r'] = rx(-r[i][0]) * ry(r[i][1])
    return q
def sway(t, a=1): return fronts([(4 * a * wave(t, .1 - .12 * i), 7 * a * wave(t, -.12 * i)) for i in range(4)], [(4 * a * wave(t, .5 - .12 * i), 7 * a * wave(t, .4 - .12 * i)) for i in range(4)])

def idle(t):
    b = wave(t); bl = bump(t, .60, .64, .69)
    return feet(merge({'hips': move(0, 0, .02 * b), 'head': rx(1.5 * b) * rz(track(t, (0, 0), (.2, 9), (.45, 9), (.6, -7), (.85, -7), (1, 0))), 'mantle': size(1 + .025 * wave(t, -.1)) * rx(2 * wave(t, -.15)), 'crown': rx(4 * wave(t, -.25)) * ry(3 * wave(t, .1)),
                       'siphon': size(1 + .06 * wave(t, 0, 2))}, ears(9 * wave(t, .1, 2)), lids(bl), sway(t)), t=t)
def walk(t):
    w = wave(t); p = merge({'hips': move(.05 * w, 0, .03 + .04 * wave(t, .1, 2)) * ry(4 * w) * rx(-5), 'head': rz(-5 * wave(t, .2)) * rx(-3 + 2 * wave(t, .3, 2)), 'mantle': rx(5 + 5 * wave(t, -.05, 2)) * ry(-5 * wave(t, -.1)), 'crown': rx(8 * wave(t, -.17, 2)) * ry(-7 * wave(t, -.2))},
                         lids(0), ears(22 * wave(t, -.1, 2)), sway(t, 1.6))
    m.step(p, t, LEGS, .85, .32, .6)
    for j, g in enumerate(LEGS):
        k = 1 if j < 3 else -1; q = (t + g['phase']) % 1; u = 0 if q < .6 else sin(pi * (q - .6) / .4)
        p[g['f']] = p[g['f']] * out(ANG[j % 3 + 1] * k, 5 - 45 * u)
    return p
def lash(t):
    c = track(t, (0, 0), (.32, 1), (.38, 1), (.50, 0), (1, 0)); f = track(t, (.36, 0), (.50, 1), (.62, 1), (.92, 0)); w = lambda i: bump(t, .38 + .03 * i, .50 + .03 * i, .75 + .05 * i)
    arm = [(-26 * c + 48 * w(0), -10 * c + 4 * f), (-30 * c + 38 * w(1), -14 * c + 8 * f), (-26 * c + 22 * w(2), 0), (30 * c + 30 * w(3) - 10 * f, 20 * c - 60 * f)]
    return feet(merge({'hips': move(0, .14 * c - .26 * f, -.05 * c + .02 * f) * rx(9 * c - 13 * f), 'head': rx(4 * c - 5 * f), 'mantle': rx(-6 * c + 12 * f) * size(1 + .05 * c), 'crown': rx(-10 * c + 18 * f)}, ears(26 * c - 30 * f), lids(-.25 * f + .3 * c), {'f1_l': rz(12 * c - 34 * f), 'f1_r': rz(-12 * c + 34 * f)}, fronts(arm)))
def embrace(t):
    o = track(t, (0, 0), (.22, 1), (.30, 1), (.42, 0), (1, 0)); g = track(t, (.28, 0), (.42, 1), (.80, 1), (.96, 0)); s = wave(t, 0, 5) * bump(t, .42, .6, .82)
    arm = [(30 * g, -34 * o + 6 * g), (22 * g, -30 * o + 26 * g + 3 * s), (20 * g, -16 * o + 44 * g + 4 * s), (0, 30 * g)]
    return feet(merge({'hips': move(0, .10 * o - .20 * g, .10 * o - .04 * g) * rx(8 * o - 10 * g + 2 * s), 'head': rx(4 * o) * ry(4 * s), 'mantle': size(1 + .07 * o + .04 * s) * rx(4 * g), 'crown': rx(10 * g + 6 * s)}, ears(24 * o - 14 * g + 8 * s), lids(-.3 * o + .25 * g), {'f1_l': rz(-36 * g), 'f1_r': rz(36 * g)}, fronts(arm)))
def cloud(t):
    c = track(t, (0, 0), (.28, 1), (.36, 1), (.44, 0), (1, 0)); f = track(t, (.34, 0), (.44, 1), (.70, .8), (.92, 0)); arm = [(-14 * c + 6 * f, -22 * f), (-10 * c, -30 * f), (0, -20 * f), (0, 20 * c - 30 * f)]
    p = merge({'hips': move(0, 0, -.16 * c + .20 * f) * rx(3 * c), 'head': rz(-18 * c + 10 * f), 'mantle': size(1 + .20 * c - .13 * f), 'crown': size(1 + .10 * c - .10 * f) * rx(14 * f), 'siphon': size(1 + .5 * c + .3 * f)}, ears(34 * c - 24 * f), lids(.9 * c - .2 * f), fronts(arm))
    for i in (1, 2):
        k = track(t, (.36 + .03 * i, 0), (.62 + .03 * i, 1), (1, 1.15)) * (1 - ramp(t, .80, 1))
        if k > .01: p[f'ink{i}'] = size(1.25 * k) * move(0, 0, .25 * k) * rz(50 * t)
    return feet(p, (.05 * f, 0), lambda j: 5 - 25 * f)
def death(t):
    s = bump(t, 0, .16, .34); d = track(t, (.14, 0), (.52, 1), (.60, .93), (.68, 1), (1, 1)); e = ramp(t, .25, .75); arm = [(66 * d - 14 * s, -30 * d), (26 * e, -22 * e), (30 * e, -10 * e), (10 * e, -40 * e)]
    p = merge({'hips': move(.06 * d, 0, .10 * s - .55 * d) * ry(10 * d), 'head': ry(34 * d) * rx(6 * d), 'mantle': ry(38 * e) * size(1 + .12 * s, 1 + .12 * s, 1 - .14 * e) * rx(-8 * e), 'crown': ry(30 * e) * size(1 - .15 * e)}, ears(30 * s + 62 * e, 30 * s + 78 * e), lids(1.0 * d - .4 * s), look(0, -20 * d), fronts(arm))
    p['ink1'] = size(*track(t, (.30, (.01, .01, .01)), (.52, (1.15, 1.15, .75)), (.80, (1.7, 1.6, .10)), (1, (1.75, 1.65, .07)))) * move(.1, .15, lerp(-.25, -.47, ramp(t, .52, .80)))
    p['ink2'] = size(*track(t, (.40, (.01, .01, .01)), (.80, (1.45, 1.3, .08)), (1, (1.5, 1.35, .055)))) * move(.05, 0, -.47) * rz(20)
    return feet(p, (.16 * d, 0), lambda j: 5 - 60 * bump(t, .1, .35, .6) * (1 + .3 * (j % 2)))
def spawn(t):
    g = track(t, (0, .02), (.35, .35), (.62, 1.1), (.78, .96), (1, 1)); a = track(t, (0, .1), (.30, .9), (.5, 1.05), (.7, 1)); h = track(t, (0, 1), (.30, .85), (.62, -.10), (.80, .03), (1, 0))
    p = merge({'hips': move(0, 0, -.62 * h), 'head': size(max(g, .02)), 'mantle': size(1 + .12 * bump(t, .5, .66, .85)) * rx(-10 * bump(t, .4, .62, .9)), 'crown': rx(-20 * bump(t, .45, .68, .95))}, ears(40 * bump(t, .4, .66, .95)), lids(1 - ramp(t, .62, .8)), fronts([(50 * h, -10 * h), (30 * h, 0), (10 * h, 0), (0, 0)]))
    p['root'] = size(max(a, .05)); p['ink1'] = size((1.1 * (1 - ramp(t, .5, .95))), None, .5 * (1 - ramp(t, .5, .95))) ; p['ink2'] = p['ink1']
    return feet(p, (0, 0), lambda j: 5 - 40 * bump(t, .1, .4, .8))

m.clip('idle', 2.8, idle); m.clip('walk', 1.0, walk, speed=.85 / .6)
m.clip('attack_a', .95, lash); m.attack('attack_a', 'Twin lash', 'melee', .48, 2.8, CORAL, about='Both raised arms crack like whips.')
m.clip('attack_b', 1.4, embrace); m.attack('attack_b', 'Embrace', 'melee', .58, 3.2, CORAL2, effect='root', bone='f4_l', about='Holds one enemy tight.')
m.clip('special', 1.6, cloud); m.attack('special', 'Ink cloud', 'area', .70, 6.0, VIO, radius=4.5, effect='blind', bone='siphon', at=(-.44, -.52, 1.0), about='A cloud in which enemies cannot see far.')
m.clip('death', 1.5, death); m.clip('spawn', 1.1, spawn)
m.done()
