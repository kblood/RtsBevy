"""Reef: a Siphon that has planted itself beside salt. Spiral shell grown over with coral, a long siphon drinking the salt."""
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

m = Lean('reef', 'Reef', height=1.7, side='brine', about='What a Siphon becomes beside salt: sucks salt out of the ground and brings income.')
m.joint('root', (0, 0, 0))
m.joint('foot', (0, 0, 0), 'root')
m.joint('shell', (0, .12, .18), 'root')
m.joint('top', (0, .14, .95), 'shell')
m.joint('band', (0, .12, .5), 'shell')
m.joint('neck', (0, -.10, .22), 'root')
m.bone('hose1', (.02, -.42, .42), (.02, -.42, .67), 'neck')
m.bone('hose2', (.16, -.62, .86), (.16, -.62, 1.1), 'hose1')
m.bone('mouth', (.40, -.72, .30), (.40, -.72, .5), 'hose2')
m.bones_lr('eye', (.20, -.42, .42), (.20, -.42, .67), 'neck')
m.bones_lr('coral', (.62, .42, 0), (.62, .42, .25), 'root')
m.bones_lr('fan', (.68, -.25, 0), (.68, -.25, .25), 'root')
m.joint('salt', (.46, -.66, 0), 'root')
m.joint('gulp', (0, 0, 0), 'root', hidden=True)
m.joint('puff', (0, .14, 1.45), 'root', hidden=True)
m.joint('exit', (0, -1.05, 0), 'root')
m.joint('lamp', (0, -.1, 1.2), 'root')

# foot: the snail's flesh, grown fast to the ground
for prof, col, col2, rad in (([(1.0, 0), (.98, .09), (.72, .20)], TEAL, TEAL2, .84),):
    m.rows([[(rad * k * (1 + .07 * (i % 2)) * cos(2 * pi * i / 18), .02 + rad * k * (1 + .07 * (i % 2)) * sin(2 * pi * i / 18), z) for i in range(18)] for k, z in prof], 'foot', col, color2=col2, shade=.2)
m.disc('foot', (0, .02, .20), .66, TEAL2, seg=12)

# shell: a turban of one winding tube; along its shoulder runs a band in the player's colour: from above a spiral
TURNS, STEP = 2.6, 11
def coil(k):
    a = -pi / 2 + .55 + 2 * pi * TURNS * k; f = (1 - k) ** 1.05
    return Vector((.37 * f * cos(a), .14 + .37 * f * sin(a), .46 + 1.02 * (1 - f) ** 1.12)), .05 + .335 * f
P = int(TURNS * STEP); rings = []
for i in range(P + 1):
    q, r = coil(i / P); d = Vector((q.x, q.y - .14, 0)).normalized() if i < P else d
    rings.append([q + d * cos(b) * r * 1.04 + Vector((0, 0, sin(b) * r * .92)) for b in [math.radians(x) for x in (-95, -45, 0, 34, 64, 100, 180)]])
for i in range(P):
    b = 'top' if i > P * .55 else 'shell'; stripe = False      # one calm colour: at the size of the game stripes are only noise
    m.rows([rings[i + 1][:4], rings[i][:4]], b, CORAL if stripe else SAND, color2=CORAL2 if stripe else SAND2, closed=False, shade=.10)
    m.rows([rings[i + 1][3:5], rings[i][3:5]], b, TEAM, closed=False, shade=.04)
    m.rows([rings[i + 1][4:], rings[i][4:]], b, CORAL if stripe else SAND2, closed=False, shade=.04)
q, r = coil(1); m.ball('top', q + Vector((0, 0, .02)), (.10, .10, .13), CORAL2, seg=7, rings=4)
q, r = coil(0); q2 = coil(.03)[0]; m.lathe('shell', q, [(r * 1.16, -.06), (r * 1.18, .06), (r * .8, .07), (r * .7, -.02)], PEARL, seg=10, rot=Pose(Vector((0, 0, 1)).rotation_difference(q - q2)))

# neck, eyes, and the long siphon with its trumpet in the salt
m.tube([(0, -.10, .34), (.02, -.36, .40), (.06, -.54, .70), (.16, -.66, .96), (.30, -.72, .92), (.38, -.74, .62), (.40, -.73, .34)], [.24, .20, .155, .14, .135, .13, .13], CORAL, ['neck', 'hose1', 'hose1', 'hose2', 'hose2', 'mouth'], seg=8, color2=CORAL2)
m.lathe('mouth', (.40, -.72, .10), [(.22, 0), (.19, .10), (.135, .25)], VIOLET2, seg=9)
for k, s in (('_l', 1), ('_r', -1)):
    x = .34 if s > 0 else -.26
    m.tube([(.06 * s, -.32, .40), (x, -.44, .84 if s > 0 else .72)], [.09, .07], CORAL, 'eye' + k, seg=6, color2=CORAL2); m.eye('eye' + k, (x, -.47, .98 if s > 0 else .84), .175, look=(.15 * s, -1, .45), seg=8)
# salt round the trumpet
for x, y, h, r, tl in ((.74, -.48, .80, .19, .12), (.10, -.86, .50, .16, -.10), (.68, -.84, .56, .17, .10), (.86, -.18, .52, .15, .10), (-.22, -.86, .32, .13, -.07), (.36, -.98, .34, .13, .02)):
    m.tube([(x, y, 0), (x + tl * .6, y, h * .7), (x + tl, y, h)], [r, r * .85, .012], '#ff8fb4', 'salt', seg=5, color2='#ffffff', shade=.05)
m.disc('salt', (.42, -.70, .035), .24, '#ffe4ea', seg=8, glow=2)
# coral that grew round it
def branch(bone, p, q, r, col, col2, tip=None, **kw):
    p, q = Vector(p), Vector(q); mid = p.lerp(q, .5) + Vector(((q.x - p.x) * .25, (q.y - p.y) * .25, 0))
    m.tube([p, mid, q], [r, r * .85, r * .8], col, bone, seg=6, color2=col2, **kw); m.ball(bone, q, r * 1.15, tip or col2, seg=6, rings=4, **kw)
for q, r in (((.52, .64, .98), .10), ((.76, .46, .66), .09), ((.34, .78, .56), .085)): branch('coral_l', (.56, .52, .05), q, r, VIOLET, VIOLET2, SPOT, mirror=True)
for q, r in (((-.78, -.04, .52), .10), ((-.82, -.28, .34), .09)): branch('fan_r', (-.66, -.18, .05), q, r, CORAL, CORAL2, '#ffd9cc')
for x, y, r, c, c2 in ((-.52, -.52, .20, '#c98a6a', SAND2), (-.30, -.70, .13, VIOLET, VIOLET2), (0, .80, .16, '#c98a6a', SAND2)): m.ball('foot', (x, y, .14), (r, r, r * .95), c, seg=8, rings=5, color2=c2)
m.ball('gulp', (0, 0, 0), .21, '#ff8f8a', color2='#ffc4d4', seg=8, rings=5)
for a in range(5): m.ball('puff', (.16 * cos(a * 1.26), .14 + .16 * sin(a * 1.26), 1.45 + .05 * (a % 2)), .06, SPOT, seg=5, rings=4, glow=3)


# ---- clips
HOSE = [(.40, -.72, .22), (.38, -.72, .60), (.30, -.70, .88), (.16, -.62, .92), (.06, -.52, .66), (0, -.30, .40), (0, 0, .42)]
def along(k):
    x = clamp(k) * (len(HOSE) - 1); i = min(int(x), len(HOSE) - 2); a, b = Vector(HOSE[i]), Vector(HOSE[i + 1]); return a.lerp(b, x - i)
def drink(t, amp=1.0, n=1):
    k = (t * n) % 1; q = along(clamp(k / .62)); land = bump(k, .55, .68, .98); suck = bump(k, 0, .12, .34)
    p = {'gulp': move(*q) * size(bump(k, .02, .12, .66) * (.75 + .25 * amp)), 'shell': size(1 + .05 * amp * land, None, 1 - .05 * amp * land) * ry(2 * amp * wave(t)), 'top': size(1 + .05 * amp * land, None, 1 + .10 * amp * land) * rz(5 * amp * land),
         'mouth': size(1 + .22 * amp * suck, None, 1 - .15 * amp * suck), 'hose1': rx(3 * amp * wave(t * n)), 'hose2': ry(-3 * amp * wave(t * n)), 'salt': size(1 + .05 * wave(t, 0, n), None, 1 - .12 * amp * suck), 'foot': size(1 + .02 * wave(t, .3))}
    for s, i in (('_l', 0), ('_r', .5)):
        p['eye' + s] = ry(7 * wave(t, i)) * rz(9 * wave(t, .3)); p['coral' + s] = rx(3 * wave(t, i)); p['fan' + s] = ry(4 * wave(t, i + .2))
    if amp > 1: p['puff'] = size(1.5 * ramp(k, .62, .72) * (1 - ramp(k, .84, .99)) + .001) * move(0, 0, .45 * clamp((k - .62) / .38))
    return p
def idle(t): return drink(t, .6)
def work(t): return drink(t, 1.3)
def build(t):
    e = lambda a, b: ramp(t, a, b) + .14 * sin(pi * clamp((t - a - (b - a) * .55) / (b - a)))      # grows a little too far and settles
    g = {'foot': size(ramp(t, 0, .22), None, ramp(t, 0, .22)), 'shell': size(e(.08, .50)) * rz(-200 * (1 - ramp(t, .08, .56))), 'top': size(ramp(t, .28, .66)), 'neck': size(e(.48, .72)), 'hose2': size(ramp(t, .56, .80)) , 'mouth': size(ramp(t, .66, .88)), 'salt': size(ramp(t, .74, .97))}
    for s, i in (('_l', 0), ('_r', .07)): g['coral' + s] = size(e(.20 + i, .55 + i)); g['fan' + s] = size(e(.34 + i, .66 + i)); g['eye' + s] = size(e(.62 + i, .84 + i))
    return merge(g, idle(0))
def death(t):
    c, s = ramp(t, .08, .55), ramp(t, .4, 1)
    p = {'shell': rx(18 * c) * ry(-34 * c) * move(-.08 * c, 0, -.10 * c - .10 * s) * size(1 - .06 * s, None, 1 - .22 * s), 'top': ry(-48 * ramp(t, .22, .6)) * move(-.22 * ramp(t, .22, .6), -.05 * c, -.20 * ramp(t, .22, .6)),
         'foot': size(1 + .06 * s, None, 1 - .5 * s), 'neck': size(1, None, 1 - .45 * s) * move(0, 0, -.10 * s), 'hose1': rx(-24 * c) * ry(20 * c), 'hose2': ry(36 * c), 'mouth': ry(34 * c), 'salt': size(1 + .1 * s, None, 1 - .8 * s)}
    for k, i in (('_l', 1), ('_r', -1)): p['eye' + k] = ry(62 * i * c) * rx(-30 * c); p['coral' + k] = ry(82 * i * ramp(t, .25, .75)) * size(1 - .25 * s) * move(-.12 * i * c, 0, 0); p['fan' + k] = ry(50 * i * ramp(t, .15, .6))
    return p

m.clip('idle', 3.2, idle); m.clip('work', 1.4, work); m.clip('build', 3.0, build); m.clip('death', 1.5, death)
m.done()
