"""Skipjack: a tin tuna on three wheels. Lower jaw with teeth, headlamps as fish eyes, crescent tail fin; a driver who is all goggles."""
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



m = Lean('skipjack', 'Skipjack', height=1.6, side='rig', about='Three wheels, two nail guns, one grin. Never stands quite still.')
SKIN, CAP = '#e3a273', '#6b4227'
RF, RR = .34, .51                                  # front and rear wheel: 2 turns in front are 4/3 turns behind
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('body', (0, .10, .50), (0, .10, .80), 'root')
m.bone('wheel_l', (.68, -.62, RF), (.88, -.62, RF), 'root'); m.bone('wheel_r', (-.68, -.62, RF), (-.88, -.62, RF), 'root')
m.bone('rear', (0, .74, RR), (.3, .74, RR), 'root')
m.bone('jaw', (0, -.70, .46), (0, -1.10, .40), 'body')
m.bone('fin', (0, .98, .95), (0, 1.25, 1.35), 'body')
m.bone('driver', (0, .10, .72), (0, .10, 1.0), 'body')
m.bone('head', (0, .08, 1.08), (0, .08, 1.36), 'driver')
m.bones_lr('flap', (.17, .10, 1.30), (.24, .20, 1.10), 'head')
m.bone('scarf1', (0, .22, 1.08), (0, .44, 1.08), 'driver'); m.bone('scarf2', (0, .46, 1.08), (0, .78, 1.08), 'scarf1')
m.bones_lr('arm', (.17, .06, 1.0), (.14, -.20, .90), 'driver')
m.bone('gun_l', (.43, -.10, .86), (.43, -.6, .86), 'body'); m.bone('gun_r', (-.43, -.10, .86), (-.43, -.6, .86), 'body')
m.bone('flash_l', (.43, -1.08, .86), (.43, -1.3, .86), 'gun_l', hidden=True); m.bone('flash_r', (-.43, -1.08, .86), (-.43, -1.3, .86), 'gun_r', hidden=True)
m.bone('smoke1', (.30, 1.06, .62), (.3, 1.2, .62), 'root', hidden=True); m.bone('smoke2', (-.30, 1.06, .62), (-.3, 1.2, .62), 'root', hidden=True)

def wheel(bone, at, r, w, knobs, hubs, hub_sides=(1, -1)):
    """A knobbly tyre: every second point of the rim lies deeper. The hub is a star so that one sees it turn."""
    at = Vector(at); n = 2 * knobs; v = []; deep = .90
    for sx in (-1, 1):
        for j in range(n):
            a = 2 * pi * j / n; rr = r if (j + (sx > 0)) % 2 else r * deep
            v.append(at + Vector((sx * w / 2, rr * cos(a), rr * sin(a))))
    m.raw(v, [[j, n + j, n + (j + 1) % n, (j + 1) % n][::-1] for j in range(n)] + [list(range(n))[::-1], [n + j for j in range(n)]], bone, INK, shade=.05, color2='#3a3e4a')
    for sx in hub_sides:
        k = 2 * hubs; pts = [at + Vector((sx * (w / 2 + .035), (r * .70 if j % 2 else r * .42) * cos(2 * pi * j / k), (r * .70 if j % 2 else r * .42) * sin(2 * pi * j / k))) for j in range(k)] + [at + Vector((sx * (w / 2 + .07), 0, 0))]
        m.raw(pts, [[j, (j + 1) % k, k] if sx > 0 else [(j + 1) % k, j, k] for j in range(k)], bone, YELLOW, shade=.05)
wheel('wheel_l', (.76, -.62, RF), RF, .26, 6, 3, (1,)); wheel('wheel_r', (-.76, -.62, RF), RF, .26, 6, 3, (-1,)); wheel('rear', (0, .74, RR), RR, .42, 6, 3)

# the body: a tin tuna. cream belly, orange back
m.tube([(0, -1.06, .50), (0, -.88, .53), (0, -.30, .60), (0, .30, .68), (0, .62, .86)], [(.17, .13), (.31, .23), (.42, .29), (.33, .25), (.16, .12)], ORANGE, 'body', seg=8, color2='#ff9a48', up=(1, 0, 0))
m.box('jaw', (0, -.86, .365), (.50, .56, .12), CREAM, taper=1.12)                     # lower jaw sticks out
m.box('jaw', (0, -.90, .44), (.46, .46, .06), INK)
for x in (-.19, -.065, .065, .19): m.spike('jaw', (x, -1.10 + abs(x) * .25, .42), (x, -1.12 + abs(x) * .25, .55), .055, '#fffaf0', seg=3)
for k, r in ((1, .15), (-1, .12)):                       # headlamps as fish eyes, one is a smaller spare
    m.tube([(.20 * k, -.78, .78), (.21 * k, -.96, .79)], [r * .8, r * 1.15], DARK, 'body', seg=7, cap=False)
    dome('body', (.21 * k, -.955, .79), r * 1.12, r * .5, LAMP, seg=7, glow=3); dome('body', (.195 * k, -1.015, .775), r * .42, r * .25, INK, seg=4)
m.tube([(0, .10, .84), (0, .12, .92)], [(.26, .30), (.25, .29)], DARK, 'body', seg=6)                                  # edge of the cockpit
m.raw([(-.20, -.26, .86), (.20, -.26, .86), (.17, -.20, 1.02), (-.17, -.20, 1.02)], [[0, 1, 2, 3], [3, 2, 1, 0]], 'body', '#cfe6ea')      # windscreen
# suspension and mudguards like breast fins, in the player's colour
for k, s in ((1, '_l'), (-1, '_r')):
    m.tube([(.26 * k, -.44, .62), (.68 * k, -.60, RF)], [.06, .055], STEEL, ['body', 'root'], seg=4, metal=True, cap=False)
    m.tube([(.26 * k, -.84, .46), (.68 * k, -.64, RF)], [.06, .055], STEEL, ['body', 'root'], seg=4, metal=True, cap=False)
    v = [(.36 * k, -.30, .70), (.66 * k, -.20, .66), (.96 * k, .22, .56), (.60 * k, .16, .64), (.33 * k, .24, .74)]
    f = [[0, 1, 3], [1, 2, 3], [0, 3, 4]]; f = f if k > 0 else [q[::-1] for q in f]
    m.raw(v + [(x, y, z - .05) for x, y, z in v], f + [[a + 5 for a in q[::-1]] for q in f] + [([a, a + 5, (a + 1) % 5 + 5, (a + 1) % 5] if k > 0 else [(a + 1) % 5, (a + 1) % 5 + 5, a + 5, a]) for a in range(5)], 'body', TEAM, shade=.06)
    m.tube([(.28 * k, .28, .70), (.34 * k, .60, .92), (.34 * k, 1.00, 1.06)], [.06, .07, .105], BRASS, 'body', seg=4, metal=True)       # exhausts
    # nail gun: barrel, drum, muzzle
    g = 'gun' + s
    m.box(g, (.385 * k, -.12, .85), (.25, .38, .15), DARK); m.tube([(.43 * k, -.30, .86), (.43 * k, -.96, .86)], [.055, .055], STEEL, g, seg=5, metal=True, cap=False)
    m.tube([(.43 * k, -.92, .86), (.43 * k, -1.06, .86)], [.08, .09], BRASS, g, seg=5, metal=True); m.lathe(g, (.43 * k, -.10, .93), [(.145, 0), (.145, .13)], YELLOW, seg=5)
    bang('flash' + s, (.43 * k, -1.08, .86), .36)
# tail: mudguard over the rear wheel and a tuna's crescent fin
m.raw([(sx * .17, .74 + r * cos(a), RR + r * sin(a)) for r in (.60, ) for a in (math.radians(q) for q in (140, 95, 50, 10)) for sx in (-1, 1)], [[2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2] for i in range(3)], 'body', ORANGE)
o = [(.74, 1.02), (1.12, .84), (1.52, .78), (1.30, 1.10), (1.52, 1.62), (1.06, 1.34)]
m.raw([(sx * .05, y, z) for sx in (-1, 1) for y, z in o], [[0, 1, 5], [1, 3, 5], [1, 2, 3], [3, 4, 5]][0:0] + [[5, 1, 0], [5, 3, 1], [3, 2, 1], [5, 4, 3]] + [[6 + 0, 6 + 1, 6 + 5], [6 + 1, 6 + 3, 6 + 5], [6 + 1, 6 + 2, 6 + 3], [6 + 3, 6 + 4, 6 + 5]] + [[a, (a + 1) % 6, 6 + (a + 1) % 6, 6 + a] for a in range(6)], 'fin', TEAM)
# the driver: all goggles and teeth
m.tube([(0, .12, .80), (0, .10, 1.08)], [(.20, .16), (.15, .13)], CREAM, 'driver', seg=6, cap=False)
m.tube([(.15 * cos(a), .10 + .14 * sin(a), 1.085) for a in (i * pi / 2.5 for i in range(6))], .065, TEAM, 'driver', seg=4, cap=False)
for z0, z1 in ((1.09, 1.0),):
    v = [(-.03, .22, 1.12), (.09, .22, 1.06), (.10, .48, 1.08), (-.05, .48, 1.13), (-.10, .84, 1.12), (.12, .82, 1.02)]
    m.raw(v, [[0, 1, 2, 3], [3, 2, 5, 4], [3, 2, 1, 0], [4, 5, 2, 3]], [{'driver': 1}] * 2 + [{'scarf1': 1}] * 2 + [{'scarf2': 1}] * 2, TEAM)
m.ball('head', (0, .08, 1.28), (.19, .19, .20), SKIN, seg=6, rings=5)
m.lathe('head', (0, .115, 1.30), [(.205, 0), (.21, .09), (.12, .22)], CAP, seg=6)
for k, s in ((1, '_l'), (-1, '_r')):
    m.tube([(.095 * k, -.05, 1.335), (.10 * k, -.17, 1.335)], [.09, .118], BRASS, 'head', seg=6, metal=True, cap=False); dome('head', (.10 * k, -.165, 1.335), .106, .05, '#e8f8ff', seg=6)
    m.raw([(.18 * k, .02, 1.33), (.18 * k, .20, 1.33), (.25 * k, .19, 1.10), (.25 * k, .08, 1.10)], [[0, 1, 2, 3], [3, 2, 1, 0]], [{'head': 1}] * 2 + [{'flap' + s: 1}] * 2, CAP)
    m.tube([(.16 * k, .08, 1.0), (.22 * k, -.04, .90), (.11 * k, -.20, .97)], [.062, .06, .05], CREAM, 'arm' + s, seg=4, cap=False); gem('arm' + s, (.10 * k, -.21, .97), .075, CAP)
m.box('head', (0, -.085, 1.185), (.20, .07, .065), '#fffaf0')
for b, k in (('smoke1', 1), ('smoke2', -1)): m.ball(b, (.34 * k, 1.12, 1.08), (.13, .14, .12), '#d9d4cc', seg=5, rings=3, rot=rx(20) * ry(25 * k))

def roll(d):                                        # turned by the way driven
    f, r = rx(-math.degrees(d / RF)), rx(-math.degrees(d / RR)); return {'wheel_l': f, 'wheel_r': f, 'rear': r}
def puffs(t, back=.7, n=2, k=1.0):
    out = {}
    for b, ph in (('smoke1', 0), ('smoke2', .5)):
        u = (t * n + ph) % 1.0; out[b] = move(0, back * u, .28 * u) * size(max(.001, k * 1.25 * sin(pi * min(u * 1.6, 1) * .5) * (1 - u) ** .7 * min(1, u * 8)))
    return out
def flutter(t, up, n=2, amp=10):
    return {'scarf1': rx(-up + amp * wave(t, 0, n)), 'scarf2': rx(amp * 1.8 * wave(t, -.22, n)) * rz(amp * wave(t, .1, n))}
def idle(t):
    r = wave(t, 0, 13); b = wave(t); look = track(t, (0, 0), (.15, 40), (.36, 40), (.52, -38), (.74, -38), (.9, 0), (1, 0)); rev = bump(t, .74, .84, .98)
    p = {'body': move(0, .03 * rev, .010 * r + .012 * b) * rx(5 * rev + .6 * r) * ry(1.2 * wave(t, .1, 9)), 'driver': rx(-3 + 5 * rev) * ry(2 * b), 'head': rz(look) * rx(3 * wave(t, 0, 2)), 'jaw': rx(3 * wave(t, .3, 9) + 6 * rev), 'fin': rz(7 * wave(t, .1, 2)),
         'gun_l': rx(1.5 * wave(t, .2, 5)), 'gun_r': rx(1.5 * wave(t, .7, 5)), 'flap_l': ry(6 * b), 'flap_r': ry(-6 * b)}
    p.update(flutter(t, -52 + 14 * rev, 2, 6)); p.update(puffs(t, .35, 4, .8)); return p
m.clip('idle', 2.4, idle)
WS = .80; WAY = 2 * pi * RF * 2
def walk(t):
    """It skips: nose up, then the tail, one hop in every round."""
    hf, hr = .15 * bump(t, .06, .22, .42), .17 * bump(t, .20, .38, .58); up = math.degrees(math.atan((hf - hr) / 1.36)); b = wave(t, 0, 2); c = wave(t, .15, 2)
    p = roll(WAY * t); lean = 3.5 * wave(t); land = bump(t, .50, .64, .86); air = bump(t, .1, .36, .6)
    p.update({'body': move(0, 0, .02 + (hf + hr) / 2 + .03 * air - .085 * land) * rx(2 + 1.5 * up - 3 * land) * ry(lean), 'driver': move(0, 0, .07 * air) * rx(-15 - 9 * land) * ry(-lean * 1.4), 'head': rx(13 + 5 * wave(t, .3, 2)), 'jaw': rx(5 * wave(t, .4, 2)), 'fin': rz(13 * wave(t, .1, 2)),
              'flap_l': rx(0) * ry(-62 + 16 * wave(t, 0, 4)), 'flap_r': ry(62 - 16 * wave(t, .5, 4)), 'gun_l': rx(2 * wave(t, .3, 2)), 'gun_r': rx(2 * wave(t, .5, 2))})
    p['wheel_l'] = move(0, 0, hf) * p['wheel_l']; p['wheel_r'] = move(0, 0, hf * .8) * p['wheel_r']; p['rear'] = move(0, 0, hr) * p['rear']
    p.update(flutter(t, 2, 3, 13)); p.update(puffs(t, 1.3, 2, 1.2)); return p
m.clip('walk', WS, walk, speed=WAY / WS)
AT = .9; SHOTS = [.12, .24, .36, .48, .60]
def fire(t):
    s = t * AT; k = track(t, (0, 0), (.10, 1), (.74, 1), (1, 0)); p = blend(idle(0), {'driver': rx(-14), 'head': rx(9), 'body': rx(3), 'jaw': rx(12)}, k); shake = 0
    for i, h in enumerate(SHOTS):
        sd = 'l' if i % 2 == 0 else 'r'; u = s - h
        if -.034 <= u < .034: p['flash_' + sd] = size(1.25)
        if u >= -.02: q = math.exp(-max(u, 0) * 16) * (1 - ramp(t, .85, 1)); p['gun_' + sd] = move(0, .16 * q, .01) * rx(4 * q); shake += q * (1 if sd == 'l' else -1); p['body'] = move(0, .06 * q, .02 * q) * p['body']
    p['body'] = p['body'] * ry(5 * shake) * rz(5 * shake); p['head'] = p['head'] * ry(6 * shake); p.update({k2: v for k2, v in flutter(t, -52 + 22 * k, 2, 6).items()}); p['fin'] = rz(10 * shake)
    a, b_ = idle(0), ramp(t, .85, 1); return blend(p, a, b_) if b_ > 0 else p
m.clip('attack_a', AT, fire)
m.attack('attack_a', 'Nail guns', 'projectile', SHOTS, 5.0, LAMP, bone='body', at=(0, -1.12, .86), about='Left, right, left, right, left: a handful of nails.')
def death(t):
    """The grin ploughs into the ground, it rolls over on its side with the belly up, all wheels run off, the driver jumps clear."""
    n = track(t, (0, 0), (.10, -.15), (.34, 1.12), (.46, .92), (.56, 1), (1, 1)); r = track(t, (.05, 0), (.40, 1), (.52, .9), (.62, 1), (1, 1)); sl = ramp(t, 0, .6)
    p = {'body': move(0, 0, -.17 * n) * rx(-19 * n) * ry(17 * r), 'jaw': rx(-26 * n), 'driver': move(0, -.3 * r, 1.1 * bump(t, .06, .30, .52)) * rx(-20 * n) * size(1 - ramp(t, .34, .46)), 'head': rx(-20 * n) * rz(24 * r), 'gun_l': rx(-22 * r), 'gun_r': rx(30 * n) * rz(-14 * n), 'fin': ry(28 * ramp(t, .4, .7)),
         'arm_l': rx(-50 * n), 'arm_r': rx(-30 * n) * ry(-20 * n), 'flap_l': ry(-50 * bump(t, .1, .3, .6)), 'flap_r': ry(50 * bump(t, .1, .3, .6)), 'root': move(0, -.35 * sl, 0)}
    k = ramp(t, .08, .85); hop = abs(sin(pi * 3 * k)) * (1 - k); lie = ramp(t, .70, .92)
    p['wheel_l'] = move(.62 * k, -.80 * k, .42 * hop - (RF - .13) * lie) * rz(-34 * k) * ry(-80 * lie) * rx(-420 * k); p['wheel_r'] = ry(-20 * r) * rx(-80 * sl); p['rear'] = move(0, .0, .16 * bump(t, .2, .36, .52)) * rx(-560 * ramp(t, 0, 1.3) / ramp(1, 0, 1.3))
    over = track(t, (.12, 0), (.52, 132), (.60, 118), (.70, 124), (1, 124)); p['body'] = move(-.30 * sl, 0, 0) * p['body'] * ry(over)
    if over > 0:
        D = m.deltas(p); lo = min(min((D[b] @ v).z for b in w) for v, w in zip(m.v, m.w) if set(w) <= {'body', 'jaw', 'fin', 'gun_l', 'gun_r'}); p['body'] = move(0, 0, -lo * ramp(t, .12, .3) + .25 * bump(t, .12, .3, .5)) * p['body']
    p['wheel_r'] = move(-.55 * k, .25 * k, .3 * hop - (RF - .13) * lie) * rz(30 * k) * ry(74 * lie) * rx(-300 * k); p['rear'] = move(-.35 * k, .75 * k, .25 * hop - (RR - .21) * lie) * rz(-50 * k) * ry(80 * lie) * rx(-560 * k)
    p['scarf1'] = rx(track(t, (0, 52), (.3, -70), (.6, -120), (1, -125))); p['scarf2'] = rx(track(t, (0, 0), (.35, -30), (.7, -40), (1, -36)))
    if t > .3:
        u = (t - .3) / .7
        for b, d in (('smoke1', 0), ('smoke2', .25)):
            x = clamp((u - d) / .75); p[b] = move(-.34 * (1 if b == 'smoke1' else -1), -1.5, .1 + .75 * x) * size(max(.001, 2.2 * sin(pi * x)))
    return p
m.clip('death', 1.4, death)
def spawn(t):
    """Comes down on its rear wheel, bounces and shakes itself."""
    z = track(t, (0, 1.0), (.26, 0), (.42, .22), (.56, 0), (1, 0)); tilt = track(t, (0, 26), (.26, 18), (.42, -9), (.56, 0), (.66, 2.5), (.78, 0), (1, 0)); sq = bump(t, .25, .31, .42) + .8 * bump(t, .54, .62, .80)
    p = idle(0); p.update(roll(1.2 * (1 - ramp(t, 0, .7)))); p.update(puffs(t, .5, 2, 1.3 if t < .95 else .8)) if .1 < t < .9 else None
    p['root'] = move(0, 0, z + RR * 0) * rx(tilt) * size(track(t, (0, .2), (.16, 1), (1, 1))); p['body'] = move(0, 0, -.12 * sq) * rx(-4 * sq); p['driver'] = move(0, 0, .16 * bump(t, .28, .42, .58)) * rx(-3 - 14 * sq); p['head'] = rx(14 * sq); p['jaw'] = rx(22 * bump(t, .25, .42, .7))
    p['flap_l'] = ry(-70 * (1 - ramp(t, .5, .9))); p['flap_r'] = ry(70 * (1 - ramp(t, .5, .9))); p['scarf1'] = rx(52 - 120 * (1 - ramp(t, .3, .85))); p['fin'] = rz(20 * wave(t, 0, 3) * bump(t, .5, .7, 1)); return p
m.clip('spawn', 1.0, spawn)
m.done()
