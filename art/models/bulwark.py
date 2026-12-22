"""Bulwark: a hermit crab who found an old lifeboat and moved in. Set: the boat drops upside down on the sand, the big claw shuts the door."""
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

m = Lean('bulwark', 'Bulwark', height=2.4, side='brine', about='A hermit crab in the hull of an old lifeboat. Pulls everything in and lets them shoot.')
TILT = 36; P = Vector((0, 0, .62))
# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('body', (0, -.45, .70), (0, -.8, .75), 'root')
m.bone('hull', P, P + Vector((0, .6, .45)), 'root')
m.bone('ring', (0, 1.0, 1.75), (0, 1.0, 1.95), 'hull')
m.bones_lr('eye', (.20, -.86, .92), (.30, -1.02, 1.42), 'body')
m.bones_lr('lid', (.29, -1.0, 1.36), (.29, -1.0, 1.5), 'eye', hidden=True)
m.bones_lr('feel', (.12, -.98, .82), (.42, -1.5, 1.0), 'body')
m.bones_lr('arm', (.46, -.72, .66), (.88, -.92, .70), 'body')
m.bones_lr('fore', (.88, -.92, .70), (.74, -1.24, .66), 'arm')
m.bones_lr('claw', (.74, -1.24, .66), (.62, -1.7, .66), 'fore')
m.bones_lr('thumb', (.70, -1.38, .84), (.62, -1.75, .95), 'claw')
LEGS = []
for i, (y0, y1, xf, ph) in enumerate(((-.50, -.62, 1.22, 0), (-.22, -.10, 1.34, .5), (.08, .48, 1.22, 0))):
    m.bones_lr(f'leg{i}', (.42, y0, .60), (.98, (y0 + y1) / 2, .88), 'body')
    m.bones_lr(f'tip{i}', (.98, (y0 + y1) / 2, .88), (xf, y1, .02), f'leg{i}')
    for s, k in (('_l', 0), ('_r', .5)): LEGS.append(dict(u=f'leg{i}{s}', l=f'tip{i}{s}', phase=(ph + k) % 1, bend=(1 if s == '_l' else -1, 0, 1.2)))

# ---- the boat, upside down: strakes from the gunwale (0) to the keel (90 degrees)
Q = rx(-TILT)
def H(x, u, h): return P + Q.q @ Vector((x, u, h))
ST = [(-.42, .76, .82), (-.04, .88, .93), (.36, .92, .95), (.76, .82, .88), (1.14, .57, .76), (1.45, .27, .58), (1.64, .05, .42)]      # a stubby boat: it must not cover its neighbours
def sec(i, a, out=0.0):
    u, w, h = ST[i]; a = math.radians(a); return ((w + out) * cos(a) ** .75, (h + out) * sin(a) ** .8)
def strake(a0, a1, color, lift=.03, **kw):
    v = []
    for i in range(len(ST)):
        for a, o in ((a0, -.01), (a0, lift), (a1, lift * .2)):
            x, h = sec(i, a, o); v.append(H(x, ST[i][0], h))
    f = []
    for i in range(len(ST) - 1):
        a, b = i * 3, i * 3 + 3
        f += [[a + 1, b + 1, b + 2, a + 2], [a, b, b + 1, a + 1]]
    f += [[0, 1, 2]]
    m.raw(v, f, 'hull', color, mirror=True, **kw)
strake(0, 18, SAND, .05, color2=SAND2); strake(18, 48, TEAM, .045, shade=.06); strake(48, 62, SAND, .04, color2=SAND2); strake(62, 88, TEAL, .035, color2=TEAL2)
# keel, one long beam; it ends in the stem
kv = []
for i in range(len(ST)):
    h = ST[i][2]; kv += [H(-.06, ST[i][0], h - .06), H(.06, ST[i][0], h - .06), H(.05, ST[i][0], h + .10), H(-.05, ST[i][0], h + .10)]
n = len(ST); m.raw(kv + [H(-.05, 1.73, -.02), H(.05, 1.73, -.02)], [[i * 4 + j, i * 4 + (j + 1) % 4, i * 4 + 4 + (j + 1) % 4, i * 4 + 4 + j] for i in range(n - 1) for j in range(4)] +
      [[3, 2, 1, 0], [4 * n - 1, 4 * n - 2, 4 * n + 1, 4 * n], [4 * n - 4, 4 * n - 1, 4 * n], [4 * n - 3, 4 * n + 1, 4 * n - 2]], 'hull', '#8a5a3c', color2='#b07c50')
# underside and the dark inside
m.raw([H(s * (ST[i][1] - .02), ST[i][0], .03) for i in range(1, n) for s in (-1, 1)], [[2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1] for i in range(n - 2)], 'hull', '#6a4632')
rim = [sec(0, a, -.03) for a in (0, 25, 50, 75)]; rim = [(x, h) for x, h in rim] + [(-x, h) for x, h in rim[::-1]]
m.raw([H(x, -.36, h) for x, h in rim] , [list(range(8))[::-1]], 'hull', DARK)
# barnacles, a star, an anemone who came along
def knob(i, a, r, h, side=1):
    x, z = sec(i, a, -.02); x *= side; at = H(x, ST[i][0] + .2, z); d = (Q.q @ Vector((x * .9, .0, z))).normalized()
    m.lathe('hull', at, [(r, 0), (r * .55, h)], SAND2, seg=5, rot=Pose(Vector((0, 0, 1)).rotation_difference(d)), color2='#fff6e2'); m.ball('hull', at + d * h, r * .42, DARK, seg=4, rings=2)
knob(1, 72, .14, .14, -1); knob(2, 58, .11, .12, -1); knob(3, 70, .12, .12, 1)
sx, sz = sec(1, 58, .03); at = H(sx, .32, sz); d = (Q.q @ Vector((sx, 0, sz * 1.1))).normalized(); sq = Vector((0, 0, 1)).rotation_difference(d)
star = [at + sq @ Vector((r * cos(a), r * sin(a), 0)) for a, r in [(pi * i / 5, .27 if i % 2 == 0 else .11) for i in range(10)]]
m.raw(star + [at + d * .10], [[i, (i + 1) % 10, 10] for i in range(10)], 'hull', '#ff8a5e', color2=CORAL2)
# the lifebuoy on the bow, tossed there by somebody
RQ = Q.q @ rx(90 - 14).q; RC = H(0, 1.22, .32)
for i in range(8):
    v = [RC + RQ @ Vector(((.50 + .105 * cos(b)) * cos(a), (.50 + .105 * cos(b)) * sin(a), .105 * sin(b))) for a in (2 * pi * i / 8, 2 * pi * (i + 1) / 8) for b in (0, pi / 2, pi, 1.5 * pi)]
    m.raw(v, [[j, 4 + j, 4 + (j + 1) % 4, (j + 1) % 4] for j in range(4)], 'ring', TEAM if i % 4 in (0, 1) else '#fff6e2', shade=.05)

# ---- the crab
m.ball('body', (0, -.50, .68), (.56, .52, .36), CORAL, seg=9, rings=5, color2=CORAL2)
m.ball('body', (0, -.86, .60), (.30, .20, .20), SAND, seg=8, rings=4, color2=SAND2)
m.spike('body', (.10, -.98, .64), (.05, -1.10, .48), .07, VIOLET, mirror=True); m.spike('body', (.23, -.94, .62), (.17, -1.06, .46), .06, VIOLET2, mirror=True)
m.tube([(.18, -.84, .86), (.25, -.95, 1.12), (.29, -1.0, 1.30)], [.09, .065, .07], CORAL, 'eye_l', seg=5, color2=CORAL2, mirror=True)
m.ball('eye_l', (.30, -1.01, 1.42), .175, '#fff3d8', seg=8, rings=5, mirror=True)
m.ball('eye_l', (.29, -1.14, 1.43), (.10, .07, .11), DARK, seg=6, rings=3, mirror=True); m.ball('eye_l', (.33, -1.20, 1.48), .032, SPOT, seg=4, rings=2, glow=3, mirror=True)
m.ball('lid_l', (.30, -1.01, 1.42), (.215, .245, .215), CORAL, seg=6, rings=4, mirror=True)
m.tube([(.12, -1.12, 1.52), (.30, -1.12, 1.60), (.46, -1.02, 1.58)], [.03, .055, .025], VIOLET, 'eye_l', seg=4, mirror=True)        # stern brows
m.tube([(.10, -.98, .84), (.28, -1.32, 1.12), (.52, -1.62, 1.02)], [.032, .026, .012], VIOLET, 'feel_l', seg=3, mirror=True)
for i, (y0, y1, xf, _) in enumerate(((-.50, -.62, 1.22, 0), (-.22, -.10, 1.34, .5), (.08, .48, 1.22, 0))):
    k = Vector((.98, (y0 + y1) / 2, .88)); a = Vector((.40, y0, .60)); f = Vector((xf, y1, .0))
    m.tube([a, a.lerp(k, .5) + Vector((0, 0, .04)), k], [.13, .15, .11], CORAL, f'leg{i}_l', seg=5, color2=CORAL2, mirror=True)
    m.tube([k + Vector((-.05, 0, .03)), k.lerp(f, .4) + Vector((.05, 0, 0))], [.13, .10], CORAL, f'tip{i}_l', seg=5, mirror=True)
    m.spike(f'tip{i}_l', k.lerp(f, .38) + Vector((.05, 0, 0)), f, .10, VIOLET, seg=5, mirror=True)
m.tube([(.42, -.70, .66), (.90, -.93, .70)], [.12, .15], CORAL, 'arm_l', seg=5, mirror=True)
m.tube([(.90, -.90, .70), (.74, -1.28, .66)], [.16, .12], CORAL, 'fore_l', seg=5, color2=CORAL2, mirror=True)
# the big claw (left), a shield; the small one (right) is for snacks
m.ball('claw_l', (.70, -1.50, .66), (.30, .36, .40), CORAL, seg=9, rings=6, color2=CORAL2)
m.tube([(.68, -1.68, .46), (.60, -2.0, .40), (.52, -2.24, .56)], [.21, .16, .02], CORAL, 'claw_l', seg=6, color2=SAND)
m.tube([(.70, -1.50, .92), (.62, -1.92, 1.02), (.52, -2.22, .72)], [.19, .17, .02], VIOLET, 'thumb_l', seg=6, color2=VIOLET2)
for y, z in ((-1.86, .62), (-2.03, .60)): m.spike('claw_l', (.60, y, z - .10), (.60, y, z + .06), .06, SAND2)
for y, z in ((-1.42, 1.02), (-1.24, .92)): m.spike('claw_l', (.76, y, z - .06), (.80, y + .06, z + .16), .07, SAND2)
m.ball('claw_r', (-.72, -1.36, .66), (.13, .20, .15), CORAL, seg=6, rings=4, color2=CORAL2)
m.spike('claw_r', (-.70, -1.46, .60), (-.62, -1.76, .62), .085, SAND, seg=4); m.spike('thumb_r', (-.70, -1.42, .74), (-.62, -1.74, .70), .08, VIOLET, seg=4)

# ---- poses
def blend(a, b, k):      # a hidden bone that a pose does not name stays hidden
    out = {}
    for n in set(a) | set(b):
        z = size(.001) if n in m.hidden else Pose(); p, q = a.get(n, z), b.get(n, z); out[n] = Pose(p.q.slerp(q.q, k), p.loc.lerp(q.loc, k), p.s.lerp(q.s, k))
    return out
HOME = {s: m.bones['fore' + s][1].copy() for s in ('_l', '_r')}
def base(z=0, y=0, tilt=0, roll=0, hull=0, turn=0):
    return {'body': move(0, y, z) * ry(roll) * rx(tilt) * rz(turn), 'hull': move(0, y, z) * ry(roll) * rx(hull)}
def arms(p, l=(0, 0, 0), r=(0, 0, 0), lq=Pose(), rq=Pose(), jaw=0, jawr=0):
    m.reach(p, 'arm_l', 'fore_l', HOME['_l'] + Vector(l), (1, 0, .2), last='claw_l', last_pose=lq); m.reach(p, 'arm_r', 'fore_r', HOME['_r'] + Vector(r), (-1, 0, .2), last='claw_r', last_pose=rq)
    p['thumb_l'] = rx(jaw); p['thumb_r'] = rx(jawr); return p
def blink(t, *at):
    k = max(bump(t, a, a + .03, a + .06) for a in at); return {f'lid{s}': size(k) if k > .02 else size(.001) for s in ('_l', '_r')}
def idle(t):
    p = base(z=.025 * wave(t), hull=1.6 * wave(t, -.1), roll=1.2 * wave(t, .2)); m.plant(p, LEGS); k = bump(t, .35, .5, .75)      # a snack
    arms(p, (0, 0, .03 * wave(t, .1)), (.42 * k, -.05 * k, .02 * k + .03 * wave(t, .3)), lq=rz(-18) * rx(3 * wave(t)), rq=rz(55 * k), jaw=4 + 4 * wave(t, .2), jawr=12 + 12 * wave(t, 0, 3))
    p.update({'eye_l': ry(3 + 4 * wave(t)) * rx(4 * wave(t, .3)), 'eye_r': ry(-3 + 4 * wave(t, .3)) * rx(4 * wave(t)), 'feel_l': rx(8 * wave(t, 0, 2)), 'feel_r': rx(8 * wave(t, .3, 2)), 'ring': ry(2 * wave(t, -.2))})
    return {**p, **blink(t, .22, .85)}
def walk(t):
    p = base(z=.05 * wave(t, .1, 2), roll=3.5 * wave(t), tilt=2 * wave(t, 0, 2), hull=4 * wave(t, -.15, 2)); p['hull'] = p['hull'] * ry(5 * wave(t, -.12))
    m.step(p, t, LEGS, .62, .28, duty=.6)
    arms(p, (0, .06 * wave(t), .06 * wave(t, .2, 2)), (0, -.06 * wave(t), .05 * wave(t, .4, 2)), lq=rz(-18) * rx(5 * wave(t, .1, 2)), rq=rx(6 * wave(t, 0, 2)), jaw=6)
    p.update({'eye_l': rx(9 * wave(t, -.2, 2)), 'eye_r': rx(9 * wave(t, -.12, 2)), 'feel_l': rx(12 * wave(t, .2, 2)), 'feel_r': rx(12 * wave(t, .4, 2)), 'ring': ry(-7 * wave(t, -.2)) * rx(5 * wave(t, .1, 2))})
    return p
I0 = idle(0)
def attack(t):          # winds up high, brings the big claw down like a gate
    w, s = track(t, (0, 0), (.32, 1), (.45, 0), (1, 0)), track(t, (0, 0), (.32, 0), (.45, 1), (.62, 1), (1, 0)); e = (1 - ramp(t, 0, .15)) + ramp(t, .85, 1)
    p = base(z=.12 * w - .14 * s, y=.16 * w - .30 * s, tilt=10 * w - 8 * s, hull=9 * w - 9 * s, turn=16 * w - 14 * s); m.plant(p, LEGS)
    arms(p, (.12 * w - .35 * s, .12 * w - .42 * s, 1.15 * w - .22 * s), (0, .1 * w, .1 * w), lq=rz(-18) * rx(62 * w - 14 * s), jaw=4 + 44 * w - 6 * s * bump(t, .4, .5, .9), jawr=12)
    p.update({'eye_l': ry(3) * rx(-14 * s + 12 * w), 'eye_r': ry(-3) * rx(-14 * s + 12 * w), 'ring': rx(-14 * s)}); return blend(p, I0, e) if e > 0 else p
def tuck(k, l=0.0, peek=0.0, t=0.0):            # 0 standing, 1 everything inside and the claw for a door. l: the claw thrusts out
    a, b = ramp(k, 0, .4), ramp(k, .2, 1); drop = b
    p = {'hull': move(0, -.62 * b, -.60 * b + .06 * bump(k, 0, .25, .5)) * rx(TILT * b - 6 * bump(k, 0, .25, .6)), 'body': move(0, .10 * b - .10 * a - .26 * peek * b, -.24 * b + .03 * wave(t) * b) * size(lerp(1, .72, b))}
    for g in LEGS:
        h = m.bones[g['l']][1]; q = h.lerp(Vector((h.x * .38, h.y * .5 - .15, .02)), b) + Vector((0, 0, .14 * bump(k, .3, .55, .9))); m.reach(p, g['u'], g['l'], q, g['bend'])
        p[g['u']] = p[g['u']] * size(lerp(1, .62, b))
    arms(p, (-.34 * b * (1 - l), -.02 * b - .55 * l + .06 * peek * b, -.16 * b + .1 * l - .20 * peek * b), (.25 * b, .42 * b, -.2 * b), lq=rz(-18 - 62 * b * (1 - l)) * rx(0), jaw=4 + 40 * l * (1 - ramp(l, .85, 1)), jawr=12)
    p['claw_l'] = p['claw_l'] * size(lerp(1, 1.45, b)); p['arm_r'] = p['arm_r'] * size(lerp(1, .5, b))
    c = ramp(k, .05, .45); e = c * (1 - peek); q = lerp(1, lerp(.45, 1.35, peek), c); p.update({'eye_l': rx(62 * e - 78 * b * peek) * ry(3) * size(q), 'eye_r': rx(62 * e - 78 * b * peek) * ry(-3) * size(q), 'feel_l': rx(30 * b), 'feel_r': rx(30 * b), 'ring': rx(8 * bump(k, .8, .92, 1))})
    return p
T0 = tuck(0)
def special(t):
    k = ramp(t, .05, .85); p = tuck(k); e = 1 - ramp(t, 0, .2); return blend(p, I0, e) if e > 0 else p
def set_idle(t):
    k = bump(t, .3, .42, .8); p = tuck(1, 0, .8 * k, t); p['hull'] = p['hull'] * rx(.8 * wave(t))
    p['eye_l'] = p['eye_l'] * ry(10 * k * wave(t, 0, 3)); p['eye_r'] = p['eye_r'] * ry(10 * k * wave(t, 0, 3)); return p
def set_attack(t):
    l = track(t, (0, 0), (.2, -.12), (.42, 1), (.55, 1), (1, 0)); p = tuck(1, l); p['hull'] = p['hull'] * rx(5 * bump(t, .25, .42, .8)); return p
def death(t):           # the boat rolls over with him inside, legs in the air
    a, b = ramp(t, 0, .25), ramp(t, .22, .68); k = b + .06 * bump(t, .68, .8, .95); sh = wave(t, 0, 6) * (1 - ramp(t, .3, .9))
    p = {'root': move(-.35 * b, 0, .62 * bump(t, .2, .45, .75) + .92 * b) * ry(-172 * k)}
    p['body'] = move(0, .10 * b, .10 * b); p['hull'] = rx((TILT - 10) * b) * move(0, -.2 * b, 0)
    for i, g in enumerate(LEGS):
        s = 1 if g['u'][-1] == 'l' else -1; tw = 14 * wave(t, i * .3, 3) * (1 - ramp(t, .7, 1)) * b; p[g['u']] = ry(-s * (30 * b + tw)); p[g['l']] = ry(s * (62 * b + 3 * i * b + tw))
    p.update({'arm_l': rz(20 * b) * ry(24 * b), 'arm_r': rz(-20 * b), 'claw_l': rx(-20 * b) * rz(-18), 'thumb_l': rx(4 + 30 * b), 'eye_l': ry(24 * b + 8 * sh) * rx(-20 * b), 'eye_r': ry(-34 * b + 8 * sh) * rx(12 * b)})
    if b > .5: p.update({'lid_l': size(ramp(b, .5, .9)), 'lid_r': size(ramp(b, .5, .9))})
    p['ring'] = move(0, .1 * b, -.1 * b) * rx(12 * b); return blend(I0, p, ramp(t, 0, .2))
def spawn(t):           # an upturned boat on the beach ... that stands up
    p = tuck(1 - ramp(t, .35, .92)); g = track(t, (0, .05), (.22, 1.12), (.34, 1), (1, 1)); p['root'] = size(g, g, g * (1 - .15 * bump(t, .15, .28, .4))) * ry(6 * wave(t, 0, 4) * bump(t, .2, .35, .55))
    e = ramp(t, .85, 1); return blend(p, I0, e) if e > 0 else p
m.clip('idle', 3.0, idle); L = 1.15; m.clip('walk', L, walk, speed=.62 / (.6 * L))
m.clip('attack_a', 1.1, attack); m.attack('attack_a', 'Gate slam', 'melee', .5, 2.4, SPOT, radius=.8, effect='push', bone='claw_l', at=(.6, -2.0, .6))
m.clip('special', 1.0, special); m.clip('set_idle', 3.0, set_idle)
m.clip('set_attack', .9, set_attack); m.attack('set_attack', 'Shut the door', 'melee', .38, 1.8, SPOT, bone='claw_l', at=(.6, -2.0, .6))
m.clip('death', 1.5, death); m.clip('spawn', 1.2, spawn)
m.done()
