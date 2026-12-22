"""Mule: the worker. A six-wheeled loader that looks like its name: lamp eyes, buck teeth, two long ears on the cab, a rope tail.
A crane arm on its right side puts salt on its back."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from forge import *

ORANGE, CREAM, DARK, STEEL, BRASS, YELLOW, BLACK, LAMP = '#f07a2a', '#f3e3c0', '#3f4756', '#9aa7b5', '#d9a441', '#ffc72e', '#23262e', '#ffd27a'
SMOKE = '#8d8a90'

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
    def box(self, bone, at, size3, color, rot=None, bevel=0, taper=1.0, no='', **kw):     # no: faces nobody sees: b t f l k r (bottom top front left back right)
        q = rot.q if rot else Quaternion(); x, y, z = (s / 2 for s in size3); k = taper
        self.raw([Vector(at) + q @ Vector(p) for p in ((-x, -y, -z), (x, -y, -z), (x, y, -z), (-x, y, -z), (-x * k, -y * k, z), (x * k, -y * k, z), (x * k, y * k, z), (-x * k, y * k, z))],
                 [f for f, c in zip([[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], 'btflkr') if c not in no], bone, color, **kw)
    def turn(self, bone, at, profile, colors, seg=8, rot=None, squash=1.0, low=None, top=None, glow=0, metal=False):
        """Like lathe, but every step of the profile has its own colour (None: left out), and ends only where low or top give one."""
        q = rot.q if rot else Quaternion(); at = Vector(at)
        ring = lambda r, h: [at + q @ Vector((r * cos(2 * pi * (j + .5) / seg), r * sin(2 * pi * (j + .5) / seg) * squash, h)) for j in range(seg)]
        for a, b, c in zip(profile, profile[1:], colors):
            if c: self.raw(ring(*a) + ring(*b), [[j, (j + 1) % seg, seg + (j + 1) % seg, seg + j] for j in range(seg)], bone, c, glow=glow, metal=metal and c != TEAM, shade=.05)
        if low: self.raw(ring(*profile[0]), [list(range(seg))[::-1]], bone, low, glow=glow, metal=metal and low != TEAM)
        if top: self.raw(ring(*profile[-1]), [list(range(seg))], bone, top, glow=glow, metal=metal and top != TEAM)
    def cone(self, bone, base, tip, r, color, seg=5, **kw):     # a spike without its bottom
        a, b = Vector(base), Vector(tip); d = (b - a).normalized(); s = (Vector((1, 0, 0)) if abs(d.x) < .9 else Vector((0, 1, 0))); s = (s - d * s.dot(d)).normalized(); u = d.cross(s)
        self.raw([a + s * r * cos(2 * pi * i / seg) + u * r * sin(2 * pi * i / seg) for i in range(seg)] + [b], [[i, (i + 1) % seg, seg] for i in range(seg)], bone, color, **kw)


m = Lean('mule', 'Mule', height=1.5, side='rig', about='Hauls salt home. Kicks if it must.')
CX = .13                                                    # cab and face sit left of the crane
WY = (-.74, .04, .80); R = .29
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('hull', (0, .1, .42), (0, .1, .7), 'root')
m.bone('nose', (CX, -.60, .66), (CX, -1.2, .66), 'hull')
m.bone('ear_l', (CX + .25, -.58, 1.24), (CX + .42, -.52, 1.66), 'hull'); m.bone('ear_r', (CX - .25, -.58, 1.24), (CX - .42, -.52, 1.66), 'hull')
m.bone('driver', (CX, -.32, .80), (CX, -.32, 1.1), 'hull')
m.bone('tail', (0, 1.16, .74), (0, 1.40, .62), 'hull')
for i, y in enumerate(WY): m.bones_lr(f'wheel{i}', (.56, y, R), (.72, y, R), 'root')
A, B, C = Vector((-.43, -.12, .92)), Vector((-.43, .32, 1.50)), Vector((-.43, -.52, 1.36))
m.bone('boom', A, B, 'hull'); m.bone('stick', B, C, 'boom'); m.bone('claw', C, C + Vector((0, 0, -.2)), 'stick')
m.bone('jaw_a', C + Vector((0, -.06, -.16)), C + Vector((0, -.16, -.38)), 'claw'); m.bone('jaw_b', C + Vector((0, .06, -.16)), C + Vector((0, .16, -.38)), 'claw')
m.bone('bit', C + Vector((0, 0, -.34)), C + Vector((0, 0, -.2)), 'claw', hidden=True)
m.bone('load', (0, .62, .72), (0, .62, 1.0), 'hull', hidden=True)
m.bone('smoke', (.46, .10, 1.36), (.46, .10, 1.5), 'hull', hidden=True); m.bone('smoke2', (.46, .10, 1.36), (.46, .10, 1.5), 'hull', hidden=True)

# ---- frame and bed
m.box('hull', (0, .08, .50), (.80, 2.06, .22), DARK, taper=1.1, no='t')
m.box('hull', (0, .66, .66), (1.04, .98, .08), STEEL)
for s in (1, -1): m.box('hull', (s * .57, .66, .78), (.10, 1.06, .26), ORANGE)
for i in range(5): m.box('hull', ((i - 2) * .248, 1.20, .78), (.248, .10, .28), (YELLOW, BLACK)[i % 2], no='lr' if 0 < i < 4 else 'r' if i > 3 else 'l')
# ---- cab: open, with the driver in it, roof in the player's colour
m.box('hull', (CX, -.36, .77), (.78, .60, .34), ORANGE, no='b')
m.box('hull', (CX, -.09, 1.06), (.74, .07, .36), CREAM, no='bt')
for s in (1, -1): m.box('hull', (CX + s * .34, -.60, 1.06), (.09, .09, .40), CREAM, no='bt')
m.box('hull', (CX, -.36, 1.28), (.96, .84, .15), TEAM, taper=.82)
m.box('driver', (CX, -.34, .94), (.32, .22, .18), '#5b7d8c', taper=.7, no='bk'); m.ball('driver', (CX, -.36, 1.10), (.125, .125, .12), '#c98d62', seg=6, rings=4)
m.box('driver', (CX, -.475, 1.11), (.20, .05, .075), BLACK, no='k')
# ---- the face
m.box('nose', (CX, -.84, .74), (.70, .52, .40), ORANGE, taper=.88, no='b')
m.turn('nose', (CX, -1.02, .69), [(.385, 0), (.445, .16), (.405, .30), (.30, .36)], [CREAM] * 3, seg=8, rot=rx(-90), squash=.54, top=CREAM)
for s in (1, -1):
    m.ball('nose', (CX + s * .17, -1.365, .755), (.07, .05, .055), BLACK, seg=4, rings=2)
    m.box('nose', (CX + s * .095, -1.28, .43), (.175, .10, .20), '#ffffff', no='t')
    m.turn('nose', (CX + s * .235, -.82, 1.0), [(.09, -.10), (.185, .10)], [BRASS], seg=8, rot=rx(-74), low=BRASS, metal=True)
    m.cone('nose', (CX + s * .235, -.90, 1.022), (CX + s * .235, -.98, 1.046), .172, '#ffe08a', seg=8, glow=2.5)
    m.cone('nose', (CX + s * .215, -.955, 1.02), (CX + s * .212, -1.02, 1.03), .062, BLACK, seg=4)
    b = 'ear_l' if s > 0 else 'ear_r'; q = lambda x, y, z: Vector((CX + s * x, y, z))
    m.tube([q(.25, -.60, 1.28), q(.40, -.58, 1.52), q(.47, -.54, 1.72), q(.46, -.48, 1.92)], [(.08, .06), (.165, .07), (.13, .055), (.012, .012)], ORANGE, b, seg=4, up=(1, 0, 0))
    m.raw([q(*p) for p in ((.27, -.665, 1.34), (.30, -.67, 1.51), (.43, -.625, 1.74), (.49, -.67, 1.53))], [[0, 3, 2, 1] if s > 0 else [0, 1, 2, 3]], b, '#ffb9a0')
m.box('hull', (0, -1.0, .42), (1.0, .14, .16), STEEL, metal=True)
# ---- tail, exhaust
m.tube([(0, 1.20, .78), (0, 1.36, .78), (0, 1.46, .62)], .045, BRASS, 'tail', seg=4, cap=False); m.ball('tail', (0, 1.49, .50), (.11, .11, .17), CREAM, seg=5, rings=3)
m.turn('hull', (.46, .06, 0), [(.065, .60), (.065, 1.28), (.095, 1.40)], [STEEL, BRASS], seg=5, top=BLACK, metal=True)
m.ball('smoke', (.46, .06, 1.42), .13, SMOKE, seg=5, rings=3); m.ball('smoke2', (.46, .06, 1.42), .11, SMOKE, seg=5, rings=3)
# ---- wheels
for i, y in enumerate(WY):
    for s, b in ((1, '_l'), (-1, '_r')):
        m.turn(f'wheel{i}{b}', (s * .46, y, R), [(R, 0), (R, .27)], [BLACK], seg=8, rot=ry(s * 90), top='#343945')
        m.cone(f'wheel{i}{b}', (s * .728, y, R), (s * .80, y, R), .165, BRASS, seg=4, metal=True)
# ---- crane
m.turn('hull', (A.x, A.y, 0), [(.18, .60), (.13, .90)], [DARK], seg=6)
m.tube([A, B], [(.09, .105), (.075, .085)], YELLOW, 'boom', seg=4, cap=False); m.tube([A.lerp(B, .35), A.lerp(B, .55)], [(.105, .12), (.10, .115)], BLACK, 'boom', seg=4)
m.tube([B, C], [(.08, .09), (.06, .065)], YELLOW, 'stick', seg=4, cap=False)
for p, b in ((A, 'boom'), (B, 'stick')): m.tube([p - Vector((.14, 0, 0)), p + Vector((.14, 0, 0))], .10, STEEL, b, seg=5, metal=True)
m.turn('claw', C, [(.14, -.20), (.13, -.10), (.05, .06)], [STEEL, STEEL], seg=6, low=BLACK, metal=True)
for s, b in ((-1, 'jaw_a'), (1, 'jaw_b')):
    q = lambda y, z: C + Vector((0, s * y, z))
    m.tube([q(.05, -.16), q(.25, -.29), q(.16, -.49)], [(.12, .055), (.14, .055), (.08, .025)], BRASS, b, seg=4, up=(1, 0, 0), metal=True)
def salt(b, at, h, r, c, lean=(0, 0)): m.cone(b, at, (at[0] + lean[0], at[1] + lean[1], at[2] + h), r, c, seg=5)
m.ball('bit', C + Vector((0, 0, -.36)), (.14, .12, .15), '#ffe6ee', seg=5, rings=3)
# ---- the load of salt
m.box('load', (0, .64, .86), (.90, .84, .32), CREAM, taper=1.08, no='b')
for x in (-.25, .25): m.box('load', (x, .64, .865), (.12, .88, .30), BRASS, taper=1.08, no='b', metal=True)
for x, y, h, r, lx, ly, c in ((0, .64, .56, .26, .02, -.02, '#fff4f6'), (-.24, .44, .40, .20, -.10, -.06, '#ffc9d8'), (.24, .48, .44, .20, .10, -.08, '#ffe6ee'), (.18, .84, .38, .20, .08, .1, '#ffc9d8'), (-.2, .82, .42, .20, -.08, .08, '#fff4f6')):
    salt('load', (x, y, .96), h, r, c, (lx, ly))

# ---- moving
REST = Vector(C)
def arm(p, x=0, y=0, z=0, open=0, swing=0):
    m.reach(p, 'boom', 'stick', REST + Vector((x, y, z)), bend=(0, .5, 1), last='claw', last_pose=rx(swing))
    p['jaw_a'] = rx(open); p['jaw_b'] = rx(-open); return p
def rolling(p, turns, hop=lambda i, s: 0):
    for i in range(3):
        for s in 'lr': p[f'wheel{i}_{s}'] = move(0, 0, hop(i, s)) * rx(-360 * turns)
    return p
def puffs(p, t, k=1.0):
    for b, o in (('smoke', 0), ('smoke2', .5)):
        u = (t + o) % 1; p[b] = move(0, .35 * u, .45 * u) * size(k * (.3 + 1.1 * u) * smooth((1 - u) * 4) * smooth(u * 8))
    return p

def idle(t):
    h = wave(t, 0, 2)
    p = {'hull': move(0, 0, .008 * wave(t, 0, 8) + .012 * h), 'nose': rx(3 * wave(t, .2)) * rz(3 * wave(t, .1)), 'driver': rz(16 * wave(t)) * ry(3 * wave(t, .3)),
         'ear_l': ry(9 * wave(t, .1)) * rx(45 * bump(t, .55, .62, .70)), 'ear_r': ry(-9 * wave(t, .25)) * rx(45 * bump(t, .72, .79, .88)), 'tail': rz(32 * wave(t, 0, 2))}
    return puffs(arm(p, 0, 0, .03 * wave(t, .1), open=6 + 5 * wave(t), swing=5 * wave(t, .3)), (2 * t) % 1, .6)
m.clip('idle', 2.4, idle)

def walk(t):
    p = {'hull': move(0, 0, .02 * wave(t, 0, 2)) * rx(1.6 * wave(t, .1)) * ry(1.6 * wave(t, .3)), 'nose': rx(4.5 * wave(t, .3)), 'driver': move(0, 0, .03 * wave(t, .2, 2)) * rx(-4),
         'ear_l': rx(34 + 14 * wave(t, .1, 2)) * ry(8), 'ear_r': rx(34 + 14 * wave(t, .35, 2)) * ry(-8), 'tail': rx(28 + 12 * wave(t, .5, 2)) * rz(12 * wave(t))}
    rolling(p, t, lambda i, s: .022 * max(0, wave(t, i * .33 + (.5 if s == 'l' else 0))))
    return puffs(arm(p, 0, .06, .05 + .03 * wave(t, .3), open=0, swing=-12 + 8 * wave(t, .4)), t)
m.clip('walk', .64, walk, speed=2 * pi * R / .64)

def attack(t):        # rears up like a mule and rams the claw down in front
    up, hit = bump(t, 0, .26, .46), bump(t, .36, .46, .9)
    x, y, z = track(t, (0, (0, 0, 0)), (.27, (.1, .18, .30)), (.44, (.38, -.92, -.62)), (.56, (.38, -.92, -.60)), (1, (0, 0, 0)))
    p = {'hull': move(0, .10 * up - .14 * hit, .13 * up - .05 * hit) * rx(17 * up - 8 * hit), 'nose': rx(14 * up - 12 * hit), 'driver': rx(-14 * up + 12 * hit),
         'ear_l': rx(55 * up - 30 * hit), 'ear_r': rx(55 * up - 30 * hit), 'tail': rx(40 * up)}
    p = arm(p, x, y, z, open=track(t, (0, 6), (.27, 38), (.42, 34), (.48, -6), (1, 6)), swing=26 * hit)
    for s in 'lr': p[f'wheel0_{s}'] = move(0, .06 * up, .26 * up) * rx(60 * up); p[f'wheel1_{s}'] = move(0, 0, .09 * up)
    return puffs(p, clamp(t * 1.2) % 1, 1.2 * bump(t, .0, .5, 1))
m.clip('attack_a', .9, attack)
m.attack('attack_a', 'Claw', 'melee', .40, 1.2, BRASS, bone='claw', at=tuple(C + Vector((0, 0, -.4))))

def work(t):          # reach down, bite, over the shoulder on to the bed
    x, y, z = track(t, (0, (.15, -.70, .02)), (.20, (.33, -.94, -.72)), (.32, (.33, -.94, -.74)), (.50, (.05, .05, .40)), (.62, (.42, 1.02, .14)), (.74, (.42, 1.02, .10)), (.88, (.1, .0, .40)), (1, (.15, -.70, .02)))
    dip = bump(t, .08, .26, .45); back = bump(t, .5, .68, .9)
    p = {'hull': rx(-4 * dip + 3 * back) * move(0, 0, -.03 * dip + .006 * wave(t, 0, 6)), 'nose': rx(-9 * dip + 4 * back), 'driver': rz(-14 * dip + 60 * back) * rx(-8 * dip),
         'ear_l': rx(-20 * dip + 30 * back), 'ear_r': rx(-20 * dip + 30 * back), 'tail': rz(26 * wave(t, 0, 2))}
    arm(p, x, y, z, open=track(t, (0, 34), (.22, 36), (.30, -4), (.64, -4), (.72, 36), (1, 34)), swing=10 * dip - 16 * bump(t, .30, .45, .6))
    p['bit'] = size(ramp(t, .26, .32) * (1 - ramp(t, .72, .80))) * move(0, 0, -.22 * bump(t, .68, .78, .95))
    return puffs(p, (2 * t) % 1, .9)
m.clip('work', 1.8, work)

def death(t):
    fall, k = ramp(t, .22, .42), ramp(t, 0, .2); b = bump(t, .42, .52, .66)
    over = track(t, (.12, 0), (.46, 92), (.55, 80), (.64, 86), (1, 86))         # falls over on its side like the animal it is named after
    p = {'hull': move(-.42 * fall, 0, .10 * k * (1 - fall) + .13 * fall + .22 * bump(t, .1, .28, .46)) * ry(over), 'nose': rx(10 * k - 26 * fall + 5 * b), 'driver': move(0, 0, -.28 * fall) * rx(-22 * fall) * size(1 - ramp(t, .34, .44)),
         'ear_l': rx(20 * k - 75 * ramp(t, .3, .7)) * ry(20 * fall), 'ear_r': rx(20 * k - 60 * ramp(t, .4, .85)) * ry(-34 * fall), 'tail': rx(40 * k - 60 * fall)}
    x, y, z = track(t, (0, (0, 0, 0)), (.2, (-.05, .1, .2)), (.55, (-.25, -.35, .15)), (1, (-.25, -.35, .10)))
    arm(p, x, y, z, open=30 * fall, swing=30 * fall)
    for i, (dx, dy) in enumerate(((.46, -.34), (.30, .05), (.52, .40))):
        for s, g in (('l', 1), ('r', -1)):
            f = ramp(t, .24 + .05 * i, .46 + .07 * i); a = (74, 28, 80)[i] if g > 0 else (30, 82, 38)[i]
            p[f'wheel{i}_{s}'] = move(g * dx * f, dy * f, (-R + .13 + (R - .13) * cos(math.radians(a)) ** .6) * f + .16 * sin(pi * f) * (1 - f)) * ry(-g * a * f)
    for b_, o in (('smoke', 0), ('smoke2', .22)):
        u = ramp(t, .3 + o, .98); p[b_] = move(-.3 * o, .1, .75 * u) * size(3.0 * smooth(u * 3) * (1 - ramp(u, .55, 1)))
    return p
m.clip('death', 1.4, death)

def spawn(t):         # rolls out with a hop, ears spring up
    d = ramp(t, 0, .42); sq = bump(t, .36, .48, .68); re = bump(t, .56, .72, .92)
    z = .75 * (1 - (t / .42) ** 2) if t < .42 else 0
    p = {'root': move(0, .5 * (1 - d), z) * size(.35 + .65 * ramp(t, 0, .25)), 'hull': move(0, 0, -.11 * sq + .05 * re) * rx(-5 * sq + 4 * re), 'nose': rx(-10 * sq + 10 * re), 'driver': move(0, 0, -.06 * sq + .05 * re),
         'ear_l': rx(track(t, (0, 95), (.45, 95), (.62, -28), (.76, 14), (.88, 0), (1, 0))), 'ear_r': rx(track(t, (0, 95), (.5, 95), (.68, -28), (.82, 14), (.92, 0), (1, 0))), 'tail': rx(50 * sq)}
    e = idle(0); p = rolling(p, d)
    return puffs(arm(p, 0, .1 * sq, -.14 * sq + .08 * re + .018 * d, open=6 + 24 * sq), t, .9)
m.clip('spawn', .9, spawn)
if os.environ.get('LOADED'): m.hidden.discard('load')      # look at it with its load
m.done()
