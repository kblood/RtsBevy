"""Puffer: an anxious balloon with spines, flapping fins far too small for it and eyes that do not agree."""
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

TEAL, TEAL2, SAND, CORAL, CORAL2, VIO, EYE, SPOT, PUP, POISON = '#1f9e9a', '#4fd0c4', '#f7e4bd', '#ff7d6b', '#ffa58f', '#4b2f7a', '#fff4d6', '#7dfff0', '#160d26', '#c4ec62'
m = Lean('puffer', 'Puffer', height=1.5, side='brine', about='An anxious balloon with spines. Takes one deep breath and nobody wants to be near when it lets go.')
C = Vector((0, 0, .72)); R = Vector((.50, .60, .47))

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('body', C, C + Vector((0, 0, .3)), 'root')
m.bone('spines', C, C + Vector((0, 0, .2)), 'body')
m.bones_lr('eye', (.31, -.34, 1.02), (.31, -.50, 1.02), 'body')
m.bones_lr('lid', (.31, -.34, 1.02), (.31, -.34, 1.2), 'body')
m.bone('mouth', (0, -.56, .70), (0, -.72, .70), 'body')
m.bones_lr('fin', (.46, .0, .76), (.72, .08, .80), 'body')
m.bones_lr('tip', (.74, .10, .80), (1.0, .2, .82), 'fin')
m.bone('crest', (0, .02, 1.14), (0, .1, 1.4), 'body')
m.bone('tail', (0, .54, .76), (0, .74, .80), 'body')
m.bone('fan', (0, .78, .81), (0, 1.1, .9), 'tail')
for i in (1, 2): m.bone(f'fog{i}', (0, 0, .7), (0, 0, .9), 'root', hidden=True)

# ---- body: teal above, sand below, violet saddle patches
def shell(rows, c1, c2):       # rows: angle from below in degrees; two shells meet in a clean, wavy line
    n = len(m.v); q = 11; v = []
    for i, a in enumerate(rows):
        for j in range(q):
            b = 2 * pi * (j + .75) / q; e = math.radians(a + (7 * cos(3 * b + pi / 2) if a == 96 else 0)); v.append(C + Vector((R.x * sin(e) * cos(b), R.y * sin(e) * sin(b), -R.z * cos(e))))
    f = [[i * q + j, i * q + (j + 1) % q, (i + 1) * q + (j + 1) % q, (i + 1) * q + j] for i in range(len(rows) - 1) for j in range(q)]
    m.raw(v, f + ([list(range(q))[::-1]] if rows[0] < 90 else [[(len(rows) - 1) * q + j for j in range(q)]]), 'body', c1, color2=c2, shade=.10)
shell((22, 48, 73, 96), '#ecd3a4', '#fff0cc'); shell((96, 122, 145, 165), TEAL, '#62dccf')
for x, y, r in ():
    for k in (1, -1):
        z = C.z + R.z * math.sqrt(1 - (x / R.x) ** 2 - (y / R.y) ** 2); p = Vector((x * k, y, z)); d = Vector((p.x / R.x ** 2, p.y / R.y ** 2, (p.z - C.z) / R.z ** 2)).normalized()
        m.lathe('body', p - d * .02, [(r, 0), (r * .8, .035)], VIO, seg=6, rot=Pose(Vector((0, 0, 1)).rotation_difference(d)), color2='#6a48a4')
NS = 34
# ---- spines: short stubs at rest, out when it swells
for i in range(NS):
    z = 1 - 2 * (i + .5) / NS; a = i * 2.39996; r = math.sqrt(1 - z * z); d = Vector((r * cos(a), r * sin(a), z))
    if d.y < -.62 or (d.y < -.25 and d.z > .3) or d.y > .85 or (abs(d.x) > .85 and abs(d.z) < .35) or (abs(d.x) < .25 and d.z > .5): continue
    p = Vector((d.x * R.x, d.y * R.y, d.z * R.z)); q = Vector((d.x / R.x, d.y / R.y, d.z / R.z)).normalized()
    a = C + p * .93; s = q.cross(Vector((0, 1, .3))).normalized() * .10; u = q.cross(s)
    m.raw([a + s, a + u, a - s, a - u, C + p + q * .34], [[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]], 'spines', CORAL2 if d.z > 0 else CORAL)
# ---- face
m.ball('eye_l', (.31, -.34, 1.02), .23, EYE, seg=8, rings=5, mirror=True, shade=.05)
for k in (1, -1):
    s = '_l' if k > 0 else '_r'; d = Vector((.30 * k + .10, -.90, .48 + .14 * k)).normalized()      # they do not quite look the same way
    m.ball('eye' + s, Vector((.31 * k, -.34, 1.02)) + d * .185, (.10, .065, .115), PUP, seg=6, rings=3, rot=rz(math.degrees(math.atan2(d.x, -d.y))))
    m.ball('eye' + s, Vector((.31 * k, -.34, 1.02)) + d * .245 + Vector((.035, 0, .045)), .034, '#ffffff', seg=4, rings=2)
m.lathe('lid_l', (.31, -.34, 1.02), [(.27, .08), (.19, .25)], TEAL, seg=8, rot=rx(60) * ry(16), mirror=True)
m.lathe('mouth', (0, -.585, .70), [(.13, -.04), (.18, .04), (.14, .12), (.08, .09)], CORAL, seg=8, rot=rx(90), squash=.82)
m.ball('mouth', (0, -.67, .70), (.085, .035, .07), '#5a1f3c', seg=6, rings=3)
m.box('mouth', (0, -.695, .75), (.09, .03, .05), '#fff8e8')
# ---- fins: the player's colour
def fin(bones, at, rot, pts, c, mirror=False, soft=None, thick=.05): m.plate(bones, pts, thick, c, at=at, rot=rot, mirror=mirror, bones=soft)
fin('fin_l', (.44, 0, .76), rx(72), [(0, -.10), (.22, -.20), (.50, -.12), (.62, .10), (.56, .34), (.34, .30), (.10, .20)], TEAM, True, lambda x, z: {'fin_l': 1 - ramp(x, .2, .42) + 1e-6, 'tip_l': ramp(x, .2, .42) + 1e-6})
fin('crest', (0, .02, 1.10), rz(90), [(-.30, .02), (.40, -.06), (.62, .26), (.34, .22), (.24, .40), (.05, .28), (-.12, .36)], TEAM)
m.tube([(0, .46, .74), (0, .64, .78), (0, .84, .82)], [.22, .13, .10], TEAL, ['body', 'tail', 'fan'], seg=7, color2=TEAL2)
for k in (1, -1): fin('fan', (0, .78, .82), rz(90) * rx(0), [(0, -.06), (.36, -.02), (.52, .30), (.30, .24), (0, .08)], TEAM) if 0 else m.plate('fan', [(.0, -.09), (.20, -.02), (.34, .26), (.30, .54), (.14, .40), (-.02, .34)] if k > 0 else [(.02, .34), (-.14, .40), (-.30, .54), (-.34, .26), (-.20, -.02), (0, -.09)], .05, CORAL, color2=CORAL2, at=(0, .84, .82), rot=ry(-24 * k) * rx(66))
# ---- the breath
for i, bl in ((1, ((.0, -.75, .55, .5), (.7, .45, .5, .5))), (2, ((-.72, .3, .55, .55), (.1, .1, 1.2, .42)))):
    for x, y, z, r in bl: m.ball(f'fog{i}', (x, y, z), (r, r, r * .85), '#7fa83c', color2='#e2f78c', seg=6, rings=4, jitter=.04)

# ---- motion
def swell(k, sp=None, flat=False):
    """k = 0 at rest, 1 a full ball. Face and fins keep their size and sit on the skin."""
    k = k if flat else .30 + .70 * k
    s = 1 + .80 * k; i = size(1 / s); e = size((1 + .22 * k) / s)
    q = {'body': size(s, s * (1 - .10 * k), s * (1 + .06 * k)), 'spines': size(lerp(.90, 1.10, k) if sp is None else sp)}
    for b in ('fin_l', 'fin_r', 'crest', 'tail'): q[b] = size(1.06 / s)
    for b in ('eye_l', 'eye_r', 'lid_l', 'lid_r'): q[b] = e
    q['mouth'] = i; return q
def flap(t, n, up=0, a=1):
    f = 26 * a * wave(t, 0, n) + up; g = 24 * a * wave(t, -.14, n) + up * .4
    return {'fin_l': ry(-f), 'fin_r': ry(f), 'tip_l': ry(-g), 'tip_r': ry(g)}
def lids(k): e = size(1 - .15 * ramp(k, .4, 1)); return {'lid_l': rx(-92 * k), 'lid_r': rx(-92 * k), 'eye_l': e, 'eye_r': e}
def wag(t, n, a=1): return {'tail': rz(14 * a * wave(t, 0, n)), 'fan': rz(20 * a * wave(t, -.16, n)), 'crest': rx(5 * a * wave(t, .1, n)) * ry(6 * a * wave(t, .2, n))}
def look(y, p): return {'eye_l': rz(y) * rx(p), 'eye_r': rz(y) * rx(p)}

def idle(t):
    b = wave(t); br = .07 + .07 * wave(t, .1, 2); bl = bump(t, .30, .34, .39) + bump(t, .40, .43, .48)
    return merge({'body': move(0, 0, .05 * b) * rx(2 * wave(t, .2)) * rz(4 * wave(t, .3))}, swell(br), flap(t, 6, 6), wag(t, 2), lids(bl), look(track(t, (0, 0), (.1, 14), (.25, 14), (.4, 0), (.55, -14), (.7, -14), (.85, 0), (1, 0)), 0), {'mouth': size(1 + .10 * wave(t, 0, 4))})
def walk(t):
    return merge({'body': move(0, 0, .05 * wave(t, .1, 2)) * rx(-13 + 3 * wave(t, .3, 2)) * ry(3 * wave(t)) * rz(5 * wave(t, .25))}, swell(.03), flap(t, 4, 4, 1.25), wag(t, 2, 1.7), lids(.04), {'crest': rx(12)}, {'mouth': size(1 + .12 * wave(t, 0, 4))})
def spit(t):
    c = track(t, (0, 0), (.36, 1), (.42, 1), (.50, 0), (1, 0)); f = track(t, (.40, 0), (.50, 1), (.60, .8), (.88, 0))
    return merge({'body': move(0, .14 * c - .16 * f, .05 * c) * rx(16 * c - 10 * f)}, swell(.06 + .50 * c), flap(t, 4, 24 * c - 20 * f, .6), wag(t, 3), lids(.55 * c - .12 * f), {'mouth': size(1 - .30 * c + .45 * f, 1 + .5 * f, 1 - .30 * c + .45 * f) * move(0, -.05 * f, 0)})
def balloon(t):
    k = track(t, (0, 0), (.10, -.10), (.20, .35), (.26, .30), (.36, .75), (.41, .70), (.50, 1.05), (.55, 1), (.68, 1), (.80, -.12), (.92, .10), (1, 0)); q = bump(t, .42, .52, .74); j = wave(t, 0, 14) * bump(t, .46, .56, .68); g = bump(t, .66, .74, .92)
    p = merge({'body': move(.02 * j, 0, .42 * ramp(t, .1, .5) * (1 - ramp(t, .68, .95))) * ry(3 * j) * rz(-360 * ramp(t, .67, .92)) * rx(8 * q)}, swell(k + .10 * (1 - ramp(t, 0, .1)) + .07 * ramp(t, .92, 1) - .10 * ramp(t, .92, 1)), flap(t, 9, 30 * q, .7), wag(t, 5, .7),
              lids(-.25 * q + .85 * g), {'mouth': size(1 - .25 * q + .7 * g)})
    for i in (1, 2):
        s = track(t, (.62 + .02 * i, 0), (.80, 1), (1, 1.2)) * (1 - ramp(t, .88, 1))
        if s > .01: p[f'fog{i}'] = size(1.35 * s) * rz(70 * t)
    return p
def death(t):
    # the air goes out of it: it whizzes about like a balloon and lands on its back
    k = track(t, (0, .06), (.12, .6), (.18, .6), (.60, -.20), (1, -.25)); f = ramp(t, .16, .60); o = bump(t, .16, .36, .62); a = 2 * pi * f; l = ramp(t, .50, .64); fl = ramp(t, .56, .68); b = bump(t, .64, .72, .80)
    p = swell(lerp(.30 + .70 * k, k, ramp(t, .2, .6)), lerp(1.05, .80, ramp(t, .2, .6)), True); w = wave(t, 0, 9) * (1 - l)
    p = merge(p, {'body': move(.42 * sin(a), .30 * (1 - cos(a)) * .5, .34 * o - .50 * l + .07 * b) * rz(400 * f) * ry(180 * l + 10 * w) * rx(20 * o) * size(1 + .22 * fl, 1 + .16 * fl, 1 - .42 * fl)},
              flap(t, 8, -34 * l, 1 - .95 * l), wag(t, 6, 1 - l), {'mouth': size(1 + .5 * o - .1 * l), 'fan': rx(-10 * l)}, lids(-.2 * o + .62 * l))
    return p
def spawn(t):
    k = track(t, (0, -.5), (.35, -.35), (.55, .85), (.70, .02), (.82, .18), (1, .07)); s = track(t, (0, .05), (.30, .8), (.5, 1), (1, 1)); w = wave(t, 0, 4) * (1 - ramp(t, .5, .9))
    return merge({'root': size(s), 'body': move(0, 0, track(t, (0, -.30), (.35, -.2), (.6, .15), (.8, -.03), (1, 0))) * ry(12 * w) * rz(90 * (1 - ramp(t, .1, .6)))}, swell(k), flap(t, 4, 6 + 40 * bump(t, .4, .55, .75), ramp(t, .4, .7)), wag(t, 3, ramp(t, .5, .8) * (1 - ramp(t, .85, 1))), lids(track(t, (0, 1), (.40, 1), (.52, -.2), (.8, 0))))
m.clip('idle', 2.4, idle); m.clip('walk', .8, walk, speed=3.2)
m.clip('attack_a', .9, spit); m.attack('attack_a', 'Spit', 'projectile', .44, 5.0, POISON, damage='poison', effect='poison', bone='mouth', at=(0, -.72, .70), about='Fills its cheeks and spits a bubble of poison.')
m.clip('special', 1.9, balloon); m.attack('special', 'Deep breath', 'area', 1.33, 0.0, POISON, damage='poison', radius=3.5, effect='poison', bone='body', at=tuple(C), about='Blows itself up into a ball and lets go: a cloud of poison stays behind.')
m.clip('death', 1.6, death); m.clip('spawn', 1.0, spawn)
m.done()
