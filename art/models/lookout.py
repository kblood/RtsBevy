"""Lookout: a thin old man whose hat does the looking: periscope hat over the eyes, nose, moustache, a harpoon rifle longer than he is."""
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
def cloth(rings, wf, color, seg=12, rag=None, **kw):
    """Open skirt from rings (z, cy, rx, ry), low to high; wf(x, y, z) -> weights; rag(i ring, j) moves a point up."""
    v = [(rx_ * cos(2 * pi * j / seg), cy + ry_ * sin(2 * pi * j / seg), z + (rag(i, j) if rag else 0)) for i, (z, cy, rx_, ry_) in enumerate(rings) for j in range(seg)]
    f = [[i * seg + j, i * seg + (j + 1) % seg, (i + 1) * seg + (j + 1) % seg, (i + 1) * seg + j] for i in range(len(rings) - 1) for j in range(seg)]
    m.raw(v, f + [list(range(seg))[::-1]], [wf(*p) for p in v] if callable(wf) else wf, color, **kw)


m = Lean('lookout', 'Lookout', height=1.7, side='rig', about='Kneels and puts a harpoon through somebody very far away. His hat does the looking.')
WOOD, SKIN, HAIR, TROUS = '#a8622f', '#d9996b', '#f2efe8', '#8593a2'
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('hips', (0, .02, .60), (0, .02, .76), 'root')
m.bone('chest', (0, .02, .78), (0, .0, 1.04), 'hips')
m.bone('head', (0, -.01, 1.06), (0, -.01, 1.30), 'chest')
m.bone('hat', (0, 0, 1.27), (0, 0, 1.42), 'head')
m.bone('scope', (0, .02, 1.44), (0, .02, 1.66), 'hat')
m.bone('eye', (0, .02, 1.70), (0, -.14, 1.70), 'scope')
m.bone('tache', (0, -.18, 1.10), (0, -.24, 1.06), 'head')
m.bone('tail', (0, .16, 1.00), (0, .34, .70), 'chest')
m.bones_lr('arm', (.17, .01, 1.0), (.27, .05, .79), 'chest')
m.bones_lr('fore', (.27, .05, .79), (.24, -.14, .62), 'arm')
m.bones_lr('thigh', (.10, .02, .60), (.13, -.01, .34), 'hips')
m.bones_lr('shin', (.13, -.01, .34), (.13, .03, .09), 'thigh')
m.bones_lr('foot', (.13, .03, .09), (.13, -.14, .05), 'shin')
G = Vector((-.13, -.20, 1.0))                           # where the right hand holds the rifle, muzzle to -Y
m.bone('gun', G, G + Vector((0, -.3, 0)), 'root')
m.bone('harp', G + Vector((0, -1.0, .03)), G + Vector((0, -1.3, .03)), 'gun')
m.bone('flash', G + Vector((0, -1.12, .03)), G + Vector((0, -1.3, .03)), 'gun', hidden=True)
m.bone('puff', G + Vector((0, -1.15, .06)), G + Vector((0, -1.15, .2)), 'gun', hidden=True)

# legs, boots much too large
for s, k in (('_l', 1), ('_r', -1)):
    m.tube([(.10 * k, .02, .64), (.13 * k, -.01, .34), (.13 * k, .03, .10)], [.095, .078, .068], TROUS, ['thigh' + s, 'shin' + s], seg=6, blendness=.4, cap=False)
    m.box('foot' + s, (.14 * k, -.045, .075), (.18, .35, .15), '#5a3a26', taper=.72)
    m.tube([(.13 * k, .03, .13), (.13 * k, .02, .24)], [.085, .105], '#5a3a26', 'shin' + s, seg=6, cap=False)
    m.tube([(.15 * k, .01, 1.0), (.27 * k, .05, .79)], [.078, .064], CREAM, 'arm' + s, seg=5, cap=False)
    m.tube([(.27 * k, .05, .79), (.243 * k, -.12, .637)], [.070, .058], CREAM, 'fore' + s, seg=5, cap=False)
    m.ball('fore' + s, (.24 * k, -.145, .615), .078, LEATHER, seg=5, rings=4)
# body: thin, in a long orange jerkin
m.tube([(0, .02, .52), (0, .02, .72), (0, .01, 1.05)], [(.20, .16), (.135, .115), (.15, .12)], ORANGE, ['hips', 'chest'], seg=8, color2='#ff9a4a', cap=False)
m.tube([(0, .02, .70), (0, .02, .77)], [(.152, .13), (.150, .128)], INK, 'hips', seg=8, cap=False)
# poncho in the player's colour, four corners
def capw(x, y, z):
    a = clamp((abs(x) - .12) / .2) * .45 if z < 1 else 0
    w = {'chest': 1 - a}
    if a: w['arm_l' if x > 0 else 'arm_r'] = a
    return w
cloth([(.80, .02, .36, .27), (.98, .01, .24, .19), (1.10, 0, .09, .09)], capw, '#ff9a4a', seg=8, rag=lambda i, j: (-.10 if j % 2 == 0 else .03) if i == 0 else 0, shade=.2)
m.raw([(-.13, .17, .98), (.13, .17, .98), (.10, .36, .62), (0, .42, .52), (-.10, .36, .62)], [[0, 1, 2, 3, 4], [4, 3, 2, 1, 0]], [{'chest': 1}] * 2 + [{'tail': 1}] * 3, TEAM)
# blanket roll across the back
B = 'chest'
m.tube([(-.47, .29, 1.0), (.47, .29, 1.0)], .165, '#c8442c', B, seg=8, color2='#e2603a')
for x in (-.25, .25): m.tube([(x - .05, .29, 1.0), (x + .05, .29, 1.0)], .182, CREAM, B, seg=8, cap=False)
for k in (1, -1): m.raw([(k * .476, .29 + r * cos(a), 1.0 + r * sin(a)) for r in (.115, .06) for a in (2 * pi * j / 6 for j in range(6))], [[j, (j + 1) % 6, 6 + (j + 1) % 6, 6 + j][::k] for j in range(6)], B, CREAM)
# head: a nose, a moustache, and a hat down over the eyes
m.ball('head', (0, -.01, 1.20), (.165, .165, .17), SKIN, seg=8, rings=5)
m.tube([(0, -.13, 1.19), (0, -.33, 1.20), (0, -.45, 1.165)], [.05, .075, .035], '#ea7a55', 'head', seg=5)
for k in (1, -1): m.tube([(0, -.20, 1.12), (.13 * k, -.24, 1.12), (.31 * k, -.20, 1.01)], [.05, .062, .008], HAIR, 'tache', seg=4, cap=False)
m.ball('head', (0, -.10, 1.04), (.10, .08, .10), HAIR, seg=5, rings=3)
# the hat: wide brim, tall crown, brass periscope
m.lathe('hat', (0, 0, 1.255), [(.18, .03), (.45, .0), (.44, .055), (.20, .085)], TEAM, seg=9, rot=rx(9), shade=.08)
m.tube([(0, 0, 1.315), (0, 0, 1.38)], [.215, .205], ORANGE, 'hat', seg=8, cap=False)
m.lathe('hat', (0, 0, 1.37), [(.215, 0), (.185, .13), (.09, .16)], CREAM, seg=8, color2='#fff3d2')
m.tube([(0, .02, 1.40), (0, .02, 1.60)], .066, DARK, 'hat', seg=5, cap=False)
m.tube([(0, .02, 1.40), (0, .02, 1.72)], .048, BRASS, 'scope', seg=5, metal=True, cap=False)
m.tube([(0, .10, 1.72), (0, -.16, 1.72)], [.075, .085], BRASS, 'eye', seg=6, metal=True)
m.tube([(0, -.155, 1.72), (0, -.185, 1.72)], [.115, .12], DARK, 'eye', seg=8)
dome('eye', (0, -.19, 1.72), .095, .06, LAMP, seg=8, glow=3)
# the rifle, longer than he is
g = lambda x, y, z: G + Vector((x, y, z))
m.box('gun', g(0, .17, -.045), (.11, .30, .22), WOOD); m.box('gun', g(0, -.06, 0), (.11, .30, .14), WOOD)
m.tube([g(0, -.10, .03), g(0, -1.08, .03)], [.078, .066], DARK, 'gun', seg=6, metal=True, cap=False)
m.tube([g(0, -1.0, .03), g(0, -1.12, .03)], [.095, .11], BRASS, 'gun', seg=6, metal=True)
m.tube([g(-.09, -.30, -.04), g(.09, -.30, -.04)], .15, YELLOW, 'gun', seg=7)       # reel of line
m.box('gun', g(0, -.52, .0), (.12, .28, .12), WOOD)
m.tube([g(0, -1.10, .03), g(0, -1.36, .03)], .040, STEEL, 'harp', seg=4)
H = -1.30
m.raw([g(0, H - .34, .03), g(.17, H + .10, .03), g(0, H - .0, .10), g(-.17, H + .10, .03), g(0, H, -.04)], [[0, 2, 1], [0, 3, 2], [0, 1, 4], [0, 4, 3], [1, 2, 3, 4]], 'harp', '#e9eef4', metal=True)
bang('flash', g(0, -1.13, .03), .32)
for i, (x, y, z, r) in enumerate(((.03, -.02, 0, .12), (-.08, -.12, .07, .09))): m.ball('puff', g(x, -1.17 + y, .06 + z), r, '#e9e2d6', seg=5, rings=3, rot=rx(20 + 30 * i))

LEGS = [dict(u='thigh_l', l='shin_l', f='foot_l', phase=0), dict(u='thigh_r', l='shin_r', f='foot_r', phase=.5)]
CARRY = move(-.07, -.03, -.27) * rz(50) * rx(24)
def hands(p, right=True, left=True):
    if right: m.reach(p, 'arm_r', 'fore_r', m.point(p, 'gun', G + Vector((0, .0, -.04))), (-.8, .5, -.7))
    if left: m.reach(p, 'arm_l', 'fore_l', m.point(p, 'gun', G + Vector((0, -.42, -.03))), (.8, .1, -.8))
    return p
def base(**kw):
    p = {'gun': CARRY, 'chest': rz(-6) * rx(-5), 'head': rx(4), 'hips': Pose()}; p.update(kw); return p
def idle(t):
    b = wave(t); look = track(t, (0, 0), (.18, 55), (.42, 55), (.58, -70), (.80, -70), (1, 0))
    p = base(hips=move(0, 0, -.012 + .008 * b), chest=rz(-6) * rx(-5 + 1.5 * b), gun=CARRY * move(0, 0, .010 * b) * rx(1.5 * b), head=rz(look * .12) * rx(4 - b),
             eye=rz(look), scope=move(0, 0, .03 * bump(t, .1, .3, .55)), tache=rx(6 * wave(t, .2, 2)), tail=rx(-4 + 5 * wave(t, .3)))
    return hands(m.plant(p, LEGS))
m.clip('idle', 3.0, idle)
WS, WL = .60, .58
def walk(t):
    b = wave(t, .06, 2)
    p = base(hips=move(0, 0, -.045 + .024 * b) * rz(7 * wave(t, .22)), chest=rz(-6 - 11 * wave(t, .22)) * rx(-15 + 2 * b), head=rx(13 - 3 * b) * rz(4 * wave(t, .22)),
             gun=move(.02 * wave(t, .22), 0, .025 * b) * CARRY * rx(4 * wave(t, .1, 2)), hat=move(0, 0, .012 * wave(t, -.12, 2)), scope=rx(5 * wave(t, .15, 2)), eye=rz(14 * wave(t)),
             tache=rx(12 * wave(t, .3, 2)), tail=rx(-24 - 12 * wave(t, .3, 2)))
    return hands(m.step(p, t, LEGS, WL, .13, duty=.55))
m.clip('walk', WS, walk, speed=WL / (.55 * WS))
AT = 1.2; HIT = .54
def kneel(t):
    """0 stands, 1 kneels with the rifle level."""
    k = track(t, (0, 0), (.30, 1), (.66, 1), (1, 0)); r = track(t, (HIT / AT - .01, 0), (HIT / AT + .035, 1), (.72, 0)) ; up = track(t, (.12, 0), (.32, 1), (.70, 1), (.9, 0))
    p = blend(base(), {'hips': move(0, .05, -.265), 'chest': rz(-30) * rx(-6), 'head': rz(28) * rx(2), 'gun': move(.0, -.05, -.24)}, k)
    p['gun'] = move(0, .17 * r, .04 * r) * p['gun'] * rx(9 * r); p['chest'] = rx(13 * r) * p['chest']; p['hips'] = move(0, .03 * r, 0) * p['hips']
    p['scope'] = move(0, 0, .13 * up); p['eye'] = rz(0); p['hat'] = move(0, 0, .06 * bump(t, HIT / AT, HIT / AT + .05, .68)) * rx(14 * r); p['tail'] = rx(-20 * k); p['tache'] = rx(-60 * r)
    st = 4 * k * (1 - k)
    for s, x, y, z, pole, tilt in (('_l', .15, -.20, .09, (0, -1, .3), 0), ('_r', -.13, .30, .13, (0, -1, -.5), -62)):
        h = m.bones['shin' + s][1]; tgt = h.lerp(Vector((x, y, z)), k) + Vector((0, 0, .05 * st * (s == '_l')))
        m.reach(p, 'thigh' + s, 'shin' + s, tgt, pole, last='foot' + s, last_pose=rx(tilt * k))
    hands(p); u = t * AT - HIT
    if 0 <= u < .5: p['harp'] = size(.001)
    elif u >= .5: p['harp'] = move(0, .28 * (1 - ramp(u, .5, .62)), 0)
    if -.01 <= u < .10: p['flash'] = size(1.25 - 5 * max(u, 0))
    if 0 <= u < .5: p['puff'] = move(0, -.25 * ramp(u, 0, .5), .25 * u) * size(max(.01, 1.9 * ramp(u, -.05, .12) * (1 - ramp(u, .12, .5))))
    return p
m.clip('attack_a', AT, kneel)
m.attack('attack_a', 'Harpoon rifle', 'projectile', HIT, 12.0, LAMP, bone='gun', at=tuple(g(0, -1.2, .03)), about='Kneels, the periscope goes up, and a harpoon crosses half the field.')
def death(t):
    f = track(t, (0, 0), (.14, -.10), (.48, 1.05), (.58, .95), (.68, 1), (1, 1)); a = ramp(t, .1, .42)
    p = base(hips=move(0, .14 * a, -.40 * max(f, 0)) * rx(84 * f), chest=rx(-10 * a) * rz(-6 * (1 - a)), head=rx(-16 * a))
    p['thigh_l'] = rx(track(t, (0, 0), (.4, 65), (.7, 8), (1, 8))) * ry(9 * a); p['thigh_r'] = rx(track(t, (0, 0), (.36, 40), (.75, 34), (1, 34))) * ry(-7 * a)
    p['shin_l'] = rx(-10 * a); p['shin_r'] = rx(-62 * a)
    fly = track(t, (.12, 0), (.42, 1), (.80, 0)); k = ramp(t, .12, .80)              # the hat goes up and lands on his face
    p['hat'] = move(0, -.12 * k - .05 * fly, .0) * move(0, -.62 * fly, .35 * fly) * rx(-78 * k) * rz(360 * k); p['scope'] = move(0, 0, -.12 * ramp(t, .8, .95)); p['eye'] = rz(25 * ramp(t, .8, 1))
    gk = ramp(t, .10, .55); q = blend({'gun': CARRY}, {'gun': move(-.42, .12, -.93) * rz(-14)}, gk); p['gun'] = move(0, 0, .22 * sin(pi * gk)) * q['gun']
    for s, k2 in (('_r', -1), ('_l', 1)):
        tgt = p.copy(); hands(tgt, s == '_r', s == '_l'); fr = {'arm' + s: rx(-10) * ry(-78 * k2 * .9), 'fore' + s: rx(4) * ry(-14 * k2)}
        p.update(blend({b: tgt[b] for b in fr}, fr, ramp(t, .10, .40)))
    p['tail'] = rx(-20 * a); return p
m.clip('death', 1.5, death)
def spawn(t):
    """First only the periscope comes up and looks about, then all of him."""
    z = track(t, (0, -1.80), (.18, -1.42), (.52, -1.42), (.80, .10), (.90, 0), (1, 0)); p = idle(0)
    look = track(t, (.14, 0), (.26, 80), (.36, 80), (.48, -80), (.54, -80), (.66, 0)); sq = bump(t, .84, .92, 1)
    p.update(root=move(0, 0, z), eye=rz(look)); p['hips'] = move(0, 0, -.10 * sq) * p['hips']; p['scope'] = move(0, 0, .10 * bump(t, .1, .3, .7)); p['hat'] = move(0, 0, .07 * bump(t, .74, .86, 1)); p['harp'] = size(ramp(t, .52, .62))      # else the harpoon shows before him
    q = {k: v for k, v in p.items() if k[:4] not in ('thig', 'shin', 'foot')}; return hands(m.plant(q, LEGS)) if z >= 0 and t > .8 else p
m.clip('spawn', 1.2, spawn)
m.done()
