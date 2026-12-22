"""Wellspring: main building of the Brine. A giant clam, open round a glowing spring, two eyes peeping out."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *


class Lean(Model):       # thrifty shapes: small things get few sides, spikes are plain cones
    def raw(self, verts, faces, weights, color, **kw):       # flat ends of tubes and lathes: one polygon and no middle point
        n = getattr(self, 'ends', 0); self.ends = 0
        if n:
            b = len(verts) - 1 - n; faces = [list(range(n, 0, -1))] + faces[n:-n] + [list(range(b, b + n))]
            faces = [[i - 1 for i in f] for f in faces]; verts = verts[1:-1]; weights = weights if isinstance(weights, str) else weights[1:-1]
        super().raw(verts, faces, weights, color, **kw)
    def lathe(self, bone, at, profile, color, seg=12, **kw):
        self.ends = seg; super().lathe(bone, at, profile, color, seg=seg, **kw)
    def tube(self, path, radii, color, bones, seg=8, **kw):
        self.ends = seg if kw.get('cap', True) else 0; super().tube(path, radii, color, bones, seg=seg, **kw)
    def spike(self, bone, base, tip, r, color, seg=5, **kw):
        a, b = Vector(base), Vector(tip); d = (b - a).normalized(); s = (Vector((1, 0, 0)) if abs(d.x) < .9 else Vector((0, 1, 0))); s = (s - d * s.dot(d)).normalized(); u = d.cross(s); n = seg
        self.raw([a + s * r * cos(2 * pi * i / n) + u * r * sin(2 * pi * i / n) for i in range(n)] + [b], [[i, (i + 1) % n, n] for i in range(n)], bone, color, **kw)
    def joint(self, name, at, parent=None, hidden=False):    # upright bone, so that a pose may squash it along the axes
        self.bone(name, at, (at[0], at[1], at[2] + .25), parent, hidden)
    def rows(self, rows, bone, color, closed=True, **kw):    # skin over rows of points; seen from outside the rows run counter-clockwise and upwards
        s = len(rows[0]); f = [[i * s + j, i * s + (j + 1) % s, (i + 1) * s + (j + 1) % s, (i + 1) * s + j] for i in range(len(rows) - 1) for j in range(s if closed else s - 1)]
        self.raw([p for r in rows for p in r], f, bone, color, **kw)
    def disc(self, bone, at, r, color, seg=12, squash=1.0, **kw):
        self.raw([at] + [(at[0] + r * cos(2 * pi * i / seg), at[1] + r * squash * sin(2 * pi * i / seg), at[2]) for i in range(seg)], [[0, i + 1, (i + 1) % seg + 1] for i in range(seg)], bone, color, **kw)
    def water(self, bone, at, bands, seg=14, sx=1.0, sy=1.0):    # flat rings one inside the other: (outer radius, colour, glow), from outside in
        p = lambda r, i: (at[0] + r * sx * cos(2 * pi * i / seg), at[1] + r * sy * sin(2 * pi * i / seg), at[2])
        for k, (r, col, gl) in enumerate(bands):
            r2 = bands[k + 1][0] if k + 1 < len(bands) else 0
            if r2: self.rows([[p(r, i) for i in range(seg)], [p(r2, i) for i in range(seg)]], bone, col, glow=gl, shade=0)
            else: self.disc(bone, at, r, col, seg=seg, squash=sy / sx, glow=gl, shade=0) if sx == 1 else self.raw([at] + [p(r, i) for i in range(seg)], [[0, i + 1, (i + 1) % seg + 1] for i in range(seg)], bone, col, glow=gl, shade=0)
    def eye(self, bone, at, r, look=(0, -1, .35), white='#fff6e0', pupil='#24123f', seg=10):
        d = Vector(look).normalized(); a = Vector(at); q = Vector((0, 0, 1)).rotation_difference(d); rot = Pose(q)
        self.ball(bone, at, r, white, seg=seg, rings=6)
        self.lathe(bone, a + d * r * .80, [(r * .64, 0), (r * .52, r * .20), (r * .2, r * .29)], pupil, seg=8, rot=rot, shade=0)
        up = (Vector((0, 0, 1)) - d * d.z).normalized(); side = up.cross(d)
        self.ball(bone, a + d * r * .98 + up * r * .28 - side * r * .2, r * .2, '#ffffff', seg=5, rings=3, glow=2)


SAND, SAND2, CORAL, CORAL2, TEAL, TEAL2, VIOLET, VIOLET2, SPOT, PEARL = '#e3bf88', '#fbeac6', '#e85a52', '#ff9a86', '#157a7c', '#2dc0b4', '#4b2f7a', '#7d55b5', '#7dfff0', '#ffe3dc'

m = Lean('wellspring', 'Wellspring', height=6.4, side='brine', about='A giant clam round a spring. Lays Siphons and makes the ground wet.')
RIBS = 11; N = RIBS * 2; CY, RX, RY = -.55, 3.25, 2.95; HINGE = Vector((0, 2.05, 1.0)); LEAN = math.radians(13)

m.joint('root', (0, 0, 0))
m.joint('foot', (0, 0, 0), 'root')
m.joint('bowl', (0, CY, 0), 'root')
m.joint('valve', HINGE, 'bowl')
m.joint('valve_l', HINGE, 'valve'); m.joint('valve_r', HINGE, 'valve')
m.joint('mantle', (0, CY, .9), 'bowl')
m.joint('water', (0, CY, .75), 'bowl')
m.joint('jet', (0, CY + .1, .75), 'water')
m.joint('spill', (0, -3.1, .85), 'root')
m.bones_lr('eye', (1.55, 1.25, 1.0), (1.55, 1.25, 1.3), 'bowl')
m.bones_lr('ball', (1.72, .95, 2.35), (1.72, .95, 2.6), 'eye')
m.bones_lr('coral', (2.85, 2.65, 0), (2.85, 2.65, .3), 'root')
m.joint('ripple', (0, CY, .80), 'water', hidden=True)
m.joint('exit', (0, -3.95, 0), 'root')
m.joint('lamp', (0, CY, 2.2), 'root')


def ring(k, z, kr=0.0, kz=0.0, notch=0.0, n=N, y=CY):
    """Points round the bowl; every second one is a rib, further out and higher; the front is cut lower, where the water runs out."""
    out = []
    for i in range(n):
        a = 2 * pi * i / n + pi / 2 + pi / n * 0; rib = i % 2; front = max(0, cos(a + pi / 2)) ** 14
        out.append((RX * (k + kr * rib) * cos(a), y + RY * (k + kr * rib) * sin(a), z + kz * rib - notch * front))
    return out


# foot: wet flesh the shell sits on, with coral at the corners
r = []
for k, z in ((1.10, 0), (1.07, .20), (.80, .42)):
    r.append([(RX * k * (1 + .035 * (-1) ** i) * cos(2 * pi * i / 20), -.15 + RY * 1.1 * k * (1 + .035 * (-1) ** i) * sin(2 * pi * i / 20), z) for i in range(20)])
m.rows(r, 'foot', TEAL, color2=TEAL2, shade=.2); m.raw(r[2], [list(range(20))], 'foot', '#0f5f66', shade=0)
# lower shell
m.rows([ring(.62, .15), ring(.95, .55, .05), ring(1.0, 1.05, .07, .42, .55)], 'bowl', '#c98a6a', color2=SAND2, shade=.16)
m.rows([ring(1.0, 1.05, .07, .42, .55), ring(.90, 1.02, .05, .36, .52), ring(.80, .60)], 'bowl', '#ffb7a8', color2=PEARL, shade=.05)
# mantle: the frill in the player's colour
fr = []
for j in range(6):
    a = 2 * pi * j / 6; k, dz = .850 + .080 * cos(a), .15 * sin(a); fr.append(ring(k, 1.05 + dz, .03, .34, .50))
m.rows(fr + [fr[0]], 'mantle', TEAM, shade=.1)
for i in range(1, N, 2):
    a = 2 * pi * i / N + pi / 2
    if abs(sin(a) + 1) > .15 and sin(a) < .75: m.ball('mantle', (RX * .87 * cos(a), CY + RY * .87 * sin(a), 1.42), .13, SPOT, seg=5, rings=4, glow=3)
# the spring
m.water('water', (0, CY, .74), [(2.72, '#0f6a75', 0), (2.25, '#17949a', 0), (1.6, '#25bfc0', 2), (.75, '#6fe6e0', 2)], seg=18, sy=.92)
m.tube([(0, CY + .1, .70), (0, CY + .1, 1.6), (0, CY + .1, 2.35)], [.46, .24, .16], '#7fdbe4', 'jet', seg=7, color2='#ffffff', shade=0)
for k in range(6):      # the water arches out and falls back
    a = 2 * pi * k / 6 + .26; c, s = cos(a), sin(a)
    m.tube([(q * c, CY + .1 + q * s, z) for q, z in ((.05, 2.10), (.38, 2.62), (.80, 2.30), (1.12, 1.55), (1.25, .80))], [.13, .15, .15, .13, .07], '#6fd3de', 'jet', seg=4, color2='#ffffff', shade=0)
rr = [[(q * cos(2 * pi * i / 16), CY + q * .92 * sin(2 * pi * i / 16), .83) for i in range(16)] for q in (1.0, .9)]
m.rows(rr, 'ripple', '#e6fffb', glow=3)
# where it runs over in front
w = .62
m.rows([[(-w, -3.05, .78), (w, -3.05, .78)][::1], [(-w, -3.35, .80), (w, -3.35, .80)], [(-w * 1.05, -3.58, .45), (w * 1.05, -3.58, .45)], [(-w * 1.4, -3.68, .03), (w * 1.4, -3.68, .03)]][::-1], 'spill', '#8fe6ea', color2='#dffcff', closed=False, shade=0)


# upper shell: a fan of ribs from the hinge, standing open; two halves that part when it dies
def fan(i, s, off=0.0):
    M = 8; th = math.radians(84) * i / M; rib = i % 2
    L = 5.55 * (.40 + .60 * cos(th) ** .75) * (1 + (.05 * rib if s > .9 else 0)); q = s * L
    depth = .95 * sin(pi * min(s, 1) ** .8) * (.55 + .45 * cos(th)) + (.26 * s) * (rib - .5) + off
    up, back = Vector((0, sin(LEAN), cos(LEAN))), Vector((0, cos(LEAN), -sin(LEAN)))
    return HINGE + Vector((sin(th) * q * .82, 0, 0)) + up * cos(th) * q + back * (depth + .05)


S = (.02, .36, .70, 1.0); I = range(9)
m.rows([[fan(i, s, .30) for i in I][::-1] for s in S][::1], 'valve_l', '#c98a6a', color2=SAND2, closed=False, mirror=True, shade=.12)
m.rows([[fan(i, s) for i in I] for s in S], 'valve_l', '#ff9d92', color2='#fff0e4', closed=False, mirror=True, shade=.05)
m.rows([[fan(i, 1.0) for i in I], [fan(i, 1.0, .30) for i in I]], 'valve_l', SAND2, closed=False, mirror=True)
m.rows([[fan(8, s) for s in S][::-1], [fan(8, s, .30) for s in S][::-1]], 'valve_l', SAND2, closed=False, mirror=True)
m.tube([fan(i, .86, -.30) for i in I], [.27 if i % 2 else .19 for i in I], TEAM, 'valve_l', seg=5, mirror=True)
for i in (1, 3, 5): m.ball('valve_l', fan(i, .70, -.05), .15, SPOT, seg=5, rings=4, glow=3, mirror=True)
m.ball('valve', HINGE + Vector((0, .10, .02)), (1.15, .40, .55), CORAL, seg=9, rings=5, color2=CORAL2)

# eyes that look out from under the shell
m.tube([(1.45, 1.35, .7), (1.55, 1.20, 1.5), (1.72, .95, 2.35)], [.30, .24, .26], CORAL, ['eye_l', 'eye_l', 'ball_l'], seg=7, color2=CORAL2, mirror=True)
for k in ('_l', '_r'):
    s = 1 if k == '_l' else -1; m.eye('ball' + k, (1.74 * s, .88, 2.62), .47, look=(.10 * s, -1, .55))
    m.lathe('ball' + k, (1.74 * s, .95, 2.62), [(.53, -.05), (.48, .24), (.26, .47)], CORAL, seg=9, color2=CORAL2, rot=rx(58))


# coral at the back corners, tufts at the front ones
def branch(bone, p, q, r, col, col2, tip=None, **kw):
    p, q = Vector(p), Vector(q); mid = p.lerp(q, .5) + Vector(((q.x - p.x) * .25, (q.y - p.y) * .25, 0))
    m.tube([p, mid, q], [r, r * .85, r * .8], col, bone, seg=6, color2=col2, **kw); m.ball(bone, q, r * 1.15, tip or col2, seg=6, rings=4, **kw)
for q, r in (((2.55, 2.75, 2.3), .23), ((3.25, 2.95, 1.75), .20), ((3.2, 2.2, 1.35), .19), ((2.35, 3.2, 1.2), .18)): branch('coral_l', (2.85, 2.7, .1), q, r, CORAL, CORAL2, '#ffd0c2', mirror=True)
for q, r in (((2.55, -2.85, .95), .19), ((3.15, -2.65, 1.15), .20), ((2.9, -3.2, .65), .16), ((3.25, -2.15, .65), .16)): branch('foot', (2.8, -2.65, .05), q, r, VIOLET, VIOLET2, SPOT if r > .195 else '#b48be0', mirror=True)


# ---- clips
def breathe(t, amp=1.0):
    b = wave(t); p = {'valve': rx(2.5 * amp * b), 'mantle': size(1 + .012 * amp * wave(t, .2), None, 1 + .10 * amp * wave(t, .2)), 'jet': size(1 + .06 * wave(t, .1, 2), None, 1 + .13 * wave(t, 0, 2)),
         'foot': size(1 + .008 * b), 'spill': size(1 + .06 * wave(t, 0, 3), 1, 1), 'ripple': size(.9 + 1.5 * t) * move(0, 0, -.10 * max(0, t * 5 - 4)) if .02 < t < .98 else size(.001)}
    for s, k in (('_l', 0), ('_r', .5)):
        p['eye' + s] = ry(3 * wave(t, k)) * rx(2 * wave(t, .3)); p['coral' + s] = rx(2 * wave(t, k))
        p['ball' + s] = rz(16 * track(t, (0, 0), (.2, 0), (.28, 1), (.5, 1), (.6, -1), (.82, -1), (.9, 0), (1, 0)))
    return p


def idle(t): return breathe(t)


def work(t):
    p = breathe(t, 1.6); k = bump(t, .05, .35, .62) - .35 * bump(t, .55, .72, .98)      # it gulps, then sends the fountain up
    p['valve'] = rx(-34 * k); p['jet'] = size(1 - .35 * k + .1 * wave(t, 0, 3), None, 1 - .75 * max(k, 0) + 2.0 * max(-k, 0) + .08 * wave(t, 0, 4))
    p['mantle'] = size(1 - .03 * k, None, 1 + .5 * k); p['bowl'] = size(1 + .02 * k, None, 1 - .06 * k)
    for s, i in (('_l', 1), ('_r', -1)): p['ball' + s] = rx(-14 * k) * rz(10 * i * k)
    return p


def build(t):
    """Closed clam pushes out of the ground, corals sprout, it opens, the water comes."""
    up = ramp(t, 0, .45); o = ramp(t, .48, .84); over = 7 * sin(pi * clamp((t - .80) / .20)); grow = {'foot': size(.15 + .85 * ramp(t, 0, .32), None, ramp(t, 0, .25)),
        'bowl': size(.12 + .88 * up + .02 * sin(pi * clamp((t - .4) / .2)), None, .05 + .95 * up), 'valve': rx(-101 * (1 - o) + over), 'mantle': size(.94 + .06 * o, None, ramp(t, .50, .75)),
        'water': size(ramp(t, .44, .66)), 'jet': size(ramp(t, .74, .95), None, ramp(t, .74, .92) * (1 + .5 * sin(pi * clamp((t - .84) / .16)))), 'spill': size(ramp(t, .74, .86), 1, ramp(t, .74, .9))}
    for s, k in (('_l', 0), ('_r', .06)):
        grow['coral' + s] = size(ramp(t, .22 + k, .60 + k)); grow['eye' + s] = size(ramp(t, .66 + k, .88 + k))
    return merge(grow, idle(0))


def death(t):
    fall = track(t, (0, 0), (.14, 12), (.40, -62), (.48, -56), (.58, -62), (1, -64)); c = ramp(t, .30, .72); s = ramp(t, .42, 1)
    p = {'valve': rx(fall), 'jet': size(1 - ramp(t, .02, .2)), 'water': size(1 - .25 * s, None, 1) * move(0, 0, -.55 * s), 'spill': size(1, 1, 1 - ramp(t, 0, .25)), 'mantle': size(1 - .05 * s, None, 1 - .75 * s) * move(0, 0, -.15 * s),
         'bowl': size(1 + .05 * s, None, 1 - .55 * s) * ry(4 * s), 'foot': size(1, None, 1 - .5 * s)}
    for k, i in (('_l', 1), ('_r', -1)):
        p['valve' + k] = rz(-24 * i * c) * ry(26 * i * c) * move(.25 * i * c, 0, -.2 * c); p['eye' + k] = rx(-65 * ramp(t, .1, .5)) * size(1 - .5 * s); p['ball' + k] = rx(-20 * s)
        p['coral' + k] = ry(52 * i * ramp(t, .3, .8)) * size(1 - .3 * s)
    return p


m.clip('idle', 4.0, idle); m.clip('work', 2.4, work); m.clip('build', 3.0, build); m.clip('death', 1.5, death)
m.done()
