"""Bosun: a big woman in a bell of an orange coat, chin like an anvil, a megaphone as large as her chest and a signal flag."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from forge import *

ORANGE, CREAM, DARK, STEEL, BRASS, YELLOW, LAMP, LEATHER, INK = '#f07a2a', '#f3e3c0', '#3f4756', '#9aa7b5', '#d9a441', '#ffc62e', '#ffd27a', '#7a4a2c', '#20222b'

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


def bang(bone, at, r, color='#ffd27a', glow=4, d=(0, -1, 0)):
    """Muzzle flash: two crossed spikes of light and one long one ahead."""
    a, d = Vector(at), Vector(d); u = d.cross(Vector((1, 0, 0))).normalized(); x = Vector((1, 0, 0))
    m.spike(bone, a - d * r * .1, a + d * r * 1.9, r * .5, color, glow=glow, seg=4)
    for q in (u, x): m.raw([a + q * r, a + d * r * .35, a - q * r, a - d * r * .15], [[0, 1, 2, 3], [3, 2, 1, 0]], bone, color, glow=glow)
def gem(bone, at, r, color, **kw):
    """Eight-sided lump: knobs, puffs of smoke."""
    x, y, z = r if isinstance(r, tuple) else (r, r, r); a = Vector(at)
    m.raw([a + Vector(p) for p in ((x, 0, 0), (0, y, 0), (-x, 0, 0), (0, -y, 0), (0, 0, z), (0, 0, -z))], [[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4], [1, 0, 5], [2, 1, 5], [3, 2, 5], [0, 3, 5]], bone, color, **kw)
def dome(bone, at, r, bulge, color, seg=8, **kw):
    """Shallow round cone looking to -Y: lenses, eyes, badges."""
    a = Vector(at); m.raw([a + Vector((r * cos(2 * pi * j / seg), 0, r * sin(2 * pi * j / seg))) for j in range(seg)] + [a + Vector((0, -bulge, 0))], [[j, (j + 1) % seg, seg] for j in range(seg)], bone, color, **kw)
def cloth(rings, wf, color, seg=12, rag=None, under=None, **kw):
    """Open skirt from rings (z, cy, rx, ry), low to high; wf(x, y, z) -> weights; rag(i ring, j) moves a point up."""
    v = [(rx_ * cos(2 * pi * j / seg), cy + ry_ * sin(2 * pi * j / seg), z + (rag(i, j) if rag else 0)) for i, (z, cy, rx_, ry_) in enumerate(rings) for j in range(seg)]
    f = [[i * seg + j, i * seg + (j + 1) % seg, (i + 1) * seg + (j + 1) % seg, (i + 1) * seg + j] for i in range(len(rings) - 1) for j in range(seg)]
    w = [wf(*p) for p in v] if callable(wf) else wf; m.raw(v, f, w, color, **kw)
    if under: m.raw([(x * .98, y, z + .01) for x, y, z in v[:seg]], [list(range(seg))[::-1]], w[:seg], under)


m = Lean('bosun', 'Bosun', height=1.9, side='rig', about='Bellows at everybody until they work twice as fast. Her megaphone also fires flares.')
SKIN, HAIR, COAT = '#a5633a', '#38283a', '#f07a2a'
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('hips', (0, .02, .62), (0, .02, .85), 'root')
m.bone('chest', (0, .02, .92), (0, 0, 1.30), 'hips')
m.bone('head', (0, -.02, 1.36), (0, -.02, 1.62), 'chest')
m.bone('jaw', (0, -.06, 1.46), (0, -.22, 1.42), 'head')
m.bone('cap', (0, .02, 1.66), (0, .02, 1.80), 'head')
m.bones_lr('arm', (.32, .02, 1.24), (.46, .06, 1.00), 'chest')
m.bones_lr('fore', (.46, .06, 1.00), (.44, -.18, .84), 'arm')
m.bones_lr('thigh', (.14, .02, .60), (.16, -.02, .36), 'hips')
m.bones_lr('shin', (.16, -.02, .36), (.16, .03, .11), 'thigh')
m.bones_lr('foot', (.16, .03, .11), (.16, -.18, .06), 'shin')
M = Vector((0, -.30, 1.47))                        # the megaphone at her mouth, horn to -Y
m.bone('mega', M, M + Vector((0, -.3, 0)), 'root')
m.bone('ring1', M + Vector((0, -.92, .03)), M + Vector((0, -1.1, .03)), 'mega', hidden=True)
m.bone('ring2', M + Vector((0, -.92, .03)), M + Vector((0, -1.2, .03)), 'mega', hidden=True)
m.bone('flare', M + Vector((0, -.80, .03)), M + Vector((0, -1.0, .03)), 'mega', hidden=True)
F = Vector((.44, -.20, .86))                       # the flag in her left hand
m.bone('flag', F, F + Vector((0, 0, .5)), 'root')
m.bone('wave1', F + Vector((.02, 0, .85)), F + Vector((.24, 0, .85)), 'flag')
m.bone('wave2', F + Vector((.30, 0, .85)), F + Vector((.56, 0, .85)), 'wave1')

# boots like buckets
for s, k in (('_l', 1), ('_r', -1)):
    m.tube([(.14 * k, .02, .56), (.16 * k, -.02, .36)], [.11, .11], DARK, 'thigh' + s, seg=5, cap=False)
    m.tube([(.16 * k, -.02, .38), (.16 * k, .03, .09)], [.135, .11], '#5a3a26', 'shin' + s, seg=6, cap=False)
    m.box('foot' + s, (.17 * k, -.06, .08), (.23, .42, .17), '#5a3a26', taper=.75)
# the coat: a bell with a cream hem and lapels
def coatw(x, y, z):
    a = clamp((.72 - z) / .4) * .75 * clamp(abs(x) / .12); w = {'hips' if z < .95 else 'chest': 1 - a}
    if a: w['thigh_l' if x > 0 else 'thigh_r'] = a
    return w
N = 9
cloth([(.30, .03, .47, .42), (.40, .03, .455, .405)], coatw, CREAM, seg=N, under='#5c3524')
cloth([(.40, .03, .45, .40), (.88, .02, .295, .25), (1.12, .0, .345, .30), (1.28, .01, .33, .22), (1.40, .0, .13, .13)], coatw, COAT, seg=N, color2='#ff9446')
m.tube([(0, .02, .86), (0, .02, .945)], [(.315, .272), (.318, .272)], INK, 'hips', seg=8, cap=False); m.box('hips', (0, -.275, .90), (.15, .05, .12), BRASS, metal=True)
m.raw([(-.17, -.255, 1.27), (.17, -.255, 1.27), (.10, -.335, 1.08), (.05, -.29, .95), (-.05, -.29, .95), (-.10, -.335, 1.08), (0, -.33, 1.2)], [[0, 6, 1], [1, 6, 2], [2, 6, 5], [5, 6, 0], [2, 5, 4, 3]], 'chest', CREAM)
for z in (.62,): gem('hips', (0, -.335 + (z - .52) * .30, z), (.07, .06, .07), BRASS, metal=True)
for k, s in ((1, '_l'), (-1, '_r')):                       # shoulders, sleeves with cream cuffs, gloves
    m.raw([(.33 * k + r * cos(a), .01 + r * sin(a), z) for r, z in ((.165, 1.30), (.12, 1.40)) for a in (2 * pi * j / 6 for j in range(6))], [[j, (j + 1) % 6, 6 + (j + 1) % 6, 6 + j] for j in range(6)] + [[6 + j for j in range(6)]], 'chest', BRASS, metal=True)
    m.tube([(.31 * k, .02, 1.22), (.46 * k, .06, 1.0)], [.125, .115], COAT, 'arm' + s, seg=5, color2='#ff9446', cap=False)
    m.tube([(.46 * k, .06, 1.02), (.442 * k, -.12, .88)], [.115, .12], COAT, 'fore' + s, seg=5, cap=False)
    m.tube([(.445 * k, -.09, .90), (.44 * k, -.16, .855)], [.145, .145], CREAM, 'fore' + s, seg=6)
    m.ball('fore' + s, (.44 * k, -.20, .83), .105, DARK, seg=5, rings=3)
# a short cape over the shoulders in the player's colour: from above and in front one sees whose she is
def capew(x, y, z):
    a = clamp((abs(x) - .20) / .22) * .5; return {'chest': 1 - a, 'arm_l' if x > 0 else 'arm_r': a} if a else {'chest': 1.0}
cloth([(1.10, .02, .53, .37), (1.29, .015, .40, .285), (1.40, 0, .16, .16)], capew, TEAM, seg=8, shade=.2)
# two ends of her scarf on her back
m.raw([(-.16, .20, 1.36), (.16, .20, 1.36), (.24, .36, .92), (.04, .37, 1.0), (-.04, .37, 1.0), (-.24, .36, .92)], [[0, 1, 2, 3, 4, 5], [5, 4, 3, 2, 1, 0]], 'chest', TEAM)
# head: chin like an anvil, white bun, a peaked cap
m.ball('head', (0, -.02, 1.56), (.185, .185, .19), SKIN, seg=8, rings=5)
m.box('jaw', (0, -.10, 1.435), (.22, .23, .12), '#b06c40', taper=1.15)
m.box('jaw', (0, -.20, 1.468), (.12, .09, .05), '#d8283a', taper=.7); m.box('head', (0, -.165, 1.500), (.17, .07, .03), '#5a2018')
gem('head', (0, -.215, 1.585), (.045, .075, .042), '#cf8450')
for k in (1, -1): [m.raw([(.082 * k + x * w, -.196 - d, 1.622 + z * h) for x, z in ((-1, -1), (1, -1), (1, 1 - .5 * (k < 0)), (-1, 1 - .5 * (k > 0)))], [[0, 1, 2, 3]], 'head', c) for w, h, d, c in ((.056, .050, 0, '#fffaf0'), (.025, .034, .014, INK))]; m.tube([(.15 * k, .06, 1.60), (.25 * k, .02, 1.44), (.23 * k, -.20, 1.27), (.20 * k, -.29, 1.04)], [.085, .10, .085, .06], HAIR, ['head', 'chest'], seg=5, cap=False); gem('chest', (.20 * k, -.29, 1.02), (.075, .07, .085), '#ff9446')
m.ball('head', (0, .15, 1.55), (.19, .16, .18), HAIR, seg=5, rings=3)
m.tube([(0, 0, 1.655), (0, .01, 1.75)], [.21, .22], TEAM, 'cap', seg=8, cap=False)
m.lathe('cap', (0, .02, 1.735), [(.21, 0), (.32, .075), (.27, .135)], CREAM, seg=9, rot=rx(9), color2='#fffaf0', shade=.1)
m.raw([(-.19, -.10, 1.69), (-.12, -.30, 1.655), (.12, -.30, 1.655), (.19, -.10, 1.69), (0, -.16, 1.73)], [[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 2, 1, 0]], 'cap', INK)
gem('cap', (0, -.25, 1.765), (.075, .045, .085), BRASS, metal=True)
# megaphone
q = lambda x, y, z: M + Vector((x, y, z))
m.tube([q(0, .06, 0), q(0, -.12, .0), q(0, -.60, .03), q(0, -.86, .03)], [.075, .07, .21, .34], CREAM, 'mega', seg=9, cap=False, color2='#fff6df')
m.tube([q(0, -.80, .03), q(0, -.90, .03)], [.325, .365], ORANGE, 'mega', seg=9, cap=False)
m.raw([q(0, -.28, .01)] + [q(.35 * cos(2 * pi * j / 9), -.885, .03 + .35 * sin(2 * pi * j / 9)) for j in range(9)], [[0, 1 + j, 1 + (j + 1) % 9] for j in range(9)], 'mega', '#a3541f')
m.box('mega', q(0, -.30, -.17), (.055, .09, .20), DARK)
for b, r in (('ring1', .34), ('ring2', .46)):
    for a0 in (0,): m.raw([q(rr * cos(2 * pi * j / 8), -.95, .03 + rr * sin(2 * pi * j / 8)) for rr in (r * .76, r) for j in range(8)], [[j, 8 + j, 8 + (j + 1) % 8, (j + 1) % 8] for j in range(8)] + [[(j + 1) % 8, 8 + (j + 1) % 8, 8 + j, j] for j in range(8)], b, LAMP, glow=2.5)
gem('flare', q(0, -.95, .03), .15, '#ff5a3a', glow=4); m.spike('flare', q(0, -.90, .03), q(0, -.30, .03), .09, LAMP, glow=3, seg=4)
# signal flag, halved: player's colour and cream
f = lambda x, y, z: F + Vector((x, y, z))
m.tube([f(0, 0, -.42), f(0, 0, 1.12)], .032, '#a8622f', 'flag', seg=4); gem('flag', f(0, 0, 1.15), .07, BRASS, metal=True)
def fl(pts, w, c):
    n = len(pts); m.raw([f(x, y, z) for y in (-.012, .012) for x, z in pts], [list(range(n)), [n + i for i in range(n)][::-1]], w * 2, c)
a, b, c0 = {'flag': 1}, {'wave1': 1}, {'wave2': 1}
fl([(.02, .50), (.32, .50), (.32, 1.08), (.02, 1.08)], [a, b, b, a], TEAM)
fl([(.32, .50), (.64, .50), (.64, 1.08), (.32, 1.08)], [b, c0, c0, b], CREAM)

LEGS = [dict(u='thigh_l', l='shin_l', f='foot_l', phase=0), dict(u='thigh_r', l='shin_r', f='foot_r', phase=.5)]
LOW = move(-.44, .12, -.44) * rz(-12) * rx(-12)
def hands(p, right=True, left=True):
    if right: m.reach(p, 'arm_r', 'fore_r', m.point(p, 'mega', q(0, -.30, -.20)), (-1, .5, -.5))
    if left: m.reach(p, 'arm_l', 'fore_l', m.point(p, 'flag', F), (1, .5, -.5))
    return p
def flap(t, k=1.0, n=1): return {'wave1': rz(14 * k * wave(t, 0, n)), 'wave2': rz(26 * k * wave(t, -.22, n))}
def base(**kw):
    p = {'mega': LOW, 'flag': move(.10, 0, .02) * ry(9), 'head': Pose(), 'chest': Pose(), 'hips': Pose()}; p.update(kw); return p
def idle(t):
    b = wave(t); look = track(t, (0, 0), (.2, 22), (.45, 22), (.62, -24), (.82, -24), (1, 0)); tap = max(0, wave(t, 0, 5)) * bump(t, .45, .6, .95)
    p = base(hips=move(0, 0, -.012 + .008 * b), chest=rx(1.5 * b) , head=rz(look) * rx(3 * b), mega=LOW * move(0, 0, .014 * b) * rx(3 * wave(t, .1)), flag=move(.10, 0, .02 + .012 * b) * ry(9 + 3 * wave(t, .2)), **flap(t, 1, 2))
    m.plant(p, LEGS); p['foot_r'] = p['foot_r'] * rx(15 * tap); return hands(p)
m.clip('idle', 2.6, idle)
WS, WL = .80, .62
def walk(t):
    b = wave(t, .06, 2); r = wave(t, .22)
    p = base(hips=move(.03 * wave(t, .0), 0, -.05 + .03 * b) * rz(9 * r) * ry(4 * wave(t)), chest=rz(-15 * r) * rx(-7 + 2 * b), head=rz(6 * r) * rx(6 - 2 * b), cap=move(0, 0, .014 * wave(t, -.12, 2)),
             mega=move(.03 * r, -.06 * r, .03 * b) * LOW * rz(-6 * r) * rx(6 * b), flag=move(.10, .05 * r, .03 * b) * ry(8 + 7 * r) * rx(8), **flap(t, 1.1, 2))
    return hands(m.step(p, t, LEGS, WL, .15, duty=.58))
m.clip('walk', WS, walk, speed=WL / (.58 * WS))
def rings(p, u, every=None):
    for b, d in (('ring1', 0), ('ring2', .09)):
        x = (u - d) / .32
        if 0 <= x <= 1: p[b] = move(0, -1.0 * x, 0) * size((.55 + 1.0 * x) * min(1, (1 - x) * 4 + .05))
AT, HIT = 1.0, .40
def shout(t):
    k = track(t, (0, 0), (.26, 1), (.68, 1), (1, 0)); wind = bump(t, .0, .26, .42); r = track(t, (.36, 0), (.42, 1), (.62, .7), (.8, 0)); buzz = r * wave(t, 0, 9)
    p = blend(base(), {'mega': move(0, -.06, -.04), 'chest': rx(-12), 'head': rx(4), 'hips': move(0, -.03, -.07), 'flag': move(.22, .12, .06) * ry(34)}, k)
    p['chest'] = rx(20 * wind - 9 * r) * p['chest']; p['mega'] = move(.012 * buzz, .16 * wind - .12 * r, .06 * wind + .012 * buzz) * p['mega'] * rx(8 * wind + 2 * buzz)
    p['jaw'] = rx(-16 * r); p['cap'] = move(0, 0, .09 * bump(t, .38, .47, .70)) * rx(12 * bump(t, .38, .47, .70)); p.update(flap(t, 1 + 1.2 * r, 2))
    rings(p, t * AT - HIT); m.plant(p, LEGS); return hands(p)
m.clip('attack_a', AT, shout)
m.attack('attack_a', 'Dressing-down', 'cone', HIT, 5.0, LAMP, effect='push', bone='mega', at=tuple(q(0, -.92, .03)), about='One word through the megaphone, and everything in front of it staggers.')
FT, FH = 1.4, .62
def flare(t):
    k = track(t, (0, 0), (.30, 1), (.66, 1), (1, 0)); r = track(t, (FH / FT, 0), (FH / FT + .05, 1), (.72, 0)); u = t * FT - FH
    p = blend(base(), {'mega': move(-.30, .0, .10) * rx(80), 'chest': rx(6) * rz(-8), 'head': rx(24) * rz(14), 'hips': move(0, 0, -.05), 'flag': move(.18, .06, -.08) * ry(26)}, k)
    p['mega'] = move(0, 0, -.20 * r) * p['mega']; p['hips'] = move(0, 0, -.12 * r) * p['hips']; p['cap'] = move(0, .02 * r, .02) * rx(10 * r); p['jaw'] = rx(-12 * k); p.update(flap(t, 1 + r, 2))
    if 0 <= u < .62: p['flare'] = move(0, -4.2 * (u / .62) ** .8, 0) * size(1.5 * min(1, (.62 - u) * 8 + .05))
    if 0 <= u < .3: p['ring1'] = move(0, -.5 * u, 0) * size((.6 + 2 * u) * min(1, (.3 - u) * 8 + .05))
    return hands(m.plant(p, LEGS))
m.clip('attack_b', FT, flare)
m.attack('attack_b', 'Flare', 'area', FH, 20.0, '#ff5a3a', radius=9.0, bone='mega', at=tuple(q(0, -.95, .03)), about='Fires a flare out of the megaphone: everything under it is seen.')
ST, SH = 1.6, .55
def over(t):
    """Overtime: the flag goes round and round overhead, she stamps and bellows in all directions."""
    k = track(t, (0, 0), (.20, 1), (.80, 1), (1, 0)); s = ramp(t, .22, .80); beat = abs(sin(pi * 3 * s)) if 0 < s < 1 else 0; turn = 34 * sin(2 * pi * s)
    p = blend(base(), {'mega': move(-.02, -.04, .05) * rx(16), 'chest': rx(5), 'head': rx(14), 'flag': move(.02, .22, .72)}, k)
    an = 2 * pi * 2 * s; tilt = 48 * k
    p['flag'] = p['flag'] * rx(tilt * sin(an)) * ry(tilt * cos(an) - 9 * (1 - k)); p['chest'] = rz(turn) * p['chest']; piv = Vector((0, 0, 0))
    a = math.radians(turn); c = m.bones['mega'][0] + p['mega'].loc; p['mega'] = move(c.x * cos(a) - c.y * sin(a) - M.x, c.x * sin(a) + c.y * cos(a) - M.y, p['mega'].loc.z + .03 * beat) * rz(turn) * Pose(p['mega'].q)
    p['hips'] = move(0, 0, -.05 * k + .06 * beat * k); p['jaw'] = rx(-15 * k); p['cap'] = move(0, 0, .05 * beat) * rx(6 * k); p.update(flap(t, 1 + .7 * k, 5))
    u = t * ST
    for b, d in (('ring1', .42), ('ring2', .62)):
        x = ((u - d) % .40) / .40
        if .42 <= u < 1.28 and u >= d: p[b] = move(0, -.9 * x, 0) * size((.5 + 1.0 * x) * min(1, (1 - x) * 4 + .05))
    legs = {b: 1 for b in ()}; m.plant(p, LEGS)
    st = track(t, (.24, 0), (.34, .20), (.41, 0), (.51, 0)) ; st2 = track(t, (.42, 0), (.53, .20), (.60, 0)); st3 = track(t, (.61, 0), (.72, .20), (.79, 0))
    for g_, lift in ((LEGS[0], st + st3), (LEGS[1], st2)):
        if lift > 0: m.reach(p, g_['u'], g_['l'], m.bones[g_['l']][1] + Vector((0, -.06 * lift / .2, lift)), last=g_['f'], last_pose=rx(18 * lift / .2))
    return hands(p)
m.clip('special', ST, over)
m.attack('special', 'Overtime', 'self', SH, 0.0, LAMP, radius=7.0, effect='rally', bone='mega', at=tuple(q(0, -.92, .03)), about='Flag, boots and megaphone: everybody around works and shoots faster.')
def death(t):
    """Sits down hard, then topples back; the flag comes down over her."""
    s = track(t, (0, 0), (.14, -.06), (.40, 1), (1, 1)); f = track(t, (.44, 0), (.72, 1.06), (.80, .97), (.87, 1), (1, 1))
    p = base(hips=move(0, .16 * s + .05 * f, -.36 * s - .02 * f + .06 * bump(t, .38, .44, .52)) * rx(8 * s + 74 * f), chest=rx(-14 * s * (1 - f)), head=rx(-22 * s * (1 - f) - 10 * f) * rz(28 * f), jaw=rx(-14 * s))
    for z, k in (('_l', 1), ('_r', -1)):
        p['thigh' + z] = rx(track(t, (0, 0), (.4, 74), (.72, 16), (1, 16))) * ry(-16 * k * s); p['shin' + z] = rx(-10 * s - 10 * f)
    p['cap'] = move(0, -.10 * f, .30 * bump(t, .3, .5, .78)) * rx(-38 * f)
    g_ = ramp(t, .08, .42); mq = blend({'x': LOW}, {'x': move(-.78, -.12, -1.12) * rz(-50) * rx(2)}, g_)['x']; p['mega'] = move(0, 0, .16 * sin(pi * g_)) * mq
    fk = ramp(t, .40, .86); fq = blend({'x': base()['flag']}, {'x': move(.42, .18, -.81) * rz(64) * rx(-88)}, fk)['x']; p['flag'] = fq; p.update({'wave1': rz(10 * (1 - fk)), 'wave2': rz(18 * (1 - fk))})
    for z, k, a0, a1 in (('_r', -1, .05, .35), ('_l', 1, .40, .70)):
        w = dict(p); hands(w, z == '_r', z == '_l'); fr = {'arm' + z: rx(-6) * ry(-58 * k), 'fore' + z: ry(-16 * k)}
        p.update(blend({b: w[b] for b in fr}, fr, ramp(t, a0, a1)))
    return p
m.clip('death', 1.5, death)
def spawn(t):
    z = track(t, (0, 1.1), (.10, 1.0), (.34, 0), (1, 0)); sq = track(t, (.32, 0), (.42, 1), (.66, 0)); up = bump(t, .55, .74, .98)
    p = base(root=move(0, 0, z) * size(track(t, (0, .25), (.2, 1), (1, 1))), hips=move(0, 0, -.20 * sq), chest=rx(-20 * sq + 5 * up), head=rx(10 * sq + 6 * up), cap=move(0, 0, .16 * bump(t, .30, .42, .56)),
             mega=move(0, 0, -.12 * sq + .10 * up) * LOW * rx(24 * up), flag=move(.10, 0, .02 - .10 * sq + .26 * up) * ry(9 + 10 * up), **flap(t, 1.4, 2))
    w = {k: v for k, v in p.items() if k != 'root'}; m.plant(w, LEGS); w = hands(w); w['root'] = p['root']; return w
m.clip('spawn', 1.0, spawn)
m.done()
