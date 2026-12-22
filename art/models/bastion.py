"""Bastion: a walking church window with a bell. Its folded apse opens into a dome of eight wings."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

PORC, GOLD, LEAD, SHADE = '#f4f1ea', '#e8b64a', '#2b2e3c', '#cfcad0'


class Lean(Model):
    """Thrifty shapes, and `pane`: a flat piece of glass, sharp-edged, from points in space."""
    def raw(self, verts, faces, weights, color, **kw):       # flat ends of tubes and lathes: one polygon and no middle point
        n = getattr(self, 'ends', 0); self.ends = 0
        if n:
            b = len(verts) - 1 - n; faces = [list(range(n, 0, -1))] + faces[n:-n] + [list(range(b, b + n))]
            faces = [[i - 1 for i in f] for f in faces]; verts = verts[1:-1]; weights = weights if isinstance(weights, str) else weights[1:-1]
        super().raw(verts, faces, weights, color, **kw)
    def lathe(self, bone, at, profile, color, seg=8, **kw):
        self.ends = seg; super().lathe(bone, at, profile, color, seg=seg, **kw)
    def ball(self, bone, at, r, color, seg=6, rings=4, **kw): super().ball(bone, at, r, color, seg=seg, rings=rings, **kw)
    def tube(self, path, radii, color, bones, seg=5, **kw):
        self.ends = seg if kw.get('cap', True) else 0; super().tube(path, radii, color, bones, seg=seg, **kw)
    def spike(self, bone, base, tip, r, color, seg=4, flat=1.0, turn=0, **kw):
        a, b = Vector(base), Vector(tip); d = (b - a).normalized(); s = (Vector((1, 0, 0)) if abs(d.x) < .9 else Vector((0, 1, 0))); s = (s - d * s.dot(d)).normalized(); u = d.cross(s); n = seg
        self.raw([a + s * r * cos(2 * pi * i / n + turn) + u * r * flat * sin(2 * pi * i / n + turn) for i in range(n)] + [b], [[i, (i + 1) % n, n] for i in range(n)] + [list(range(n))[::-1]], bone, color, **kw)
    def gem(self, bone, at, r, color, seg=6, up=1.0, down=1.0, **kw):
        """Cut stone: a girdle and two points."""
        at = Vector(at); r = (r, r, r) if isinstance(r, (int, float)) else r
        v = [at + Vector((r[0] * cos(2 * pi * i / seg), r[1] * sin(2 * pi * i / seg), 0)) for i in range(seg)] + [at + Vector((0, 0, r[2] * up)), at - Vector((0, 0, r[2] * down))]
        self.raw(v, [[i, (i + 1) % seg, seg] for i in range(seg)] + [[(i + 1) % seg, i, seg + 1] for i in range(seg)], bone, color, **kw)
    def box(self, bone, at, size3, color, rot=None, taper=1.0, **kw):
        q = rot.q if rot else Quaternion(); x, y, z = (s / 2 for s in size3); k = taper
        self.raw([Vector(at) + q @ Vector(p) for p in ((-x, -y, -z), (x, -y, -z), (x, y, -z), (-x, y, -z), (-x * k, -y * k, z), (x * k, -y * k, z), (x * k, y * k, z), (-x * k, y * k, z))],
                 [[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], bone, color, **kw)
    def pane(self, bone, pts, th, color, inset=0.0, out=0.0, back=True, **kw):
        """Points counter-clockwise seen from outside. inset: metres in from the edge; out: moved along the outward side."""
        pts = [Vector(p) for p in pts]; k = len(pts); c = sum(pts, Vector()) / k
        n = Vector()
        for a, b in zip(pts, pts[1:] + pts[:1]): n += (a - c).cross(b - c)
        n.normalize()
        if inset: pts = [c + (p - c) * max(0, 1 - inset * 1.25 / max((p - c).length, 1e-6)) for p in pts]
        v = [p + n * (out + th / 2) for p in pts] + [p + n * (out - th / 2) for p in pts]
        f = [list(range(k))] + ([list(range(2 * k - 1, k - 1, -1))] if back else []) + [[(i + 1) % k, i, i + k, (i + 1) % k + k] for i in range(k)]
        self.raw(v, f, bone, color, **kw)
    def torus(self, bone, at, R, r, color, axis='z', n=10, seg=4, a0=0.0, a1=2 * pi, tilt=None, **kw):
        at = Vector(at); q = tilt.q if tilt else Quaternion()
        f = {'z': lambda a: (cos(a), sin(a), 0), 'y': lambda a: (cos(a), 0, sin(a)), 'x': lambda a: (0, cos(a), sin(a))}[axis]
        self.tube([at + q @ (Vector(f(lerp(a0, a1, i / n))) * R) for i in range(n + 1)], r, color, bone, seg=seg, cap=a1 - a0 < 6.28, **kw)
    # ---- poses
    def put(self, p, bone, target, rot=None, s=None):
        """Sets `bone` so that its head is at `target` with turn `rot`, both in model space. Parents first."""
        par = self.bones[bone][2]; d = self.deltas(p, par)[par] if par else Matrix(); h = self.bones[bone][0]
        p[bone] = Pose(d.to_quaternion().inverted() @ (rot.q if rot else Quaternion()), d.inverted() @ Vector(target) - h, s); return p


def fly(m, bone, t, t0, t1, to, rot, up=.3):
    """A piece thrown to `to` (its bone head ends there), turning by rot(k), with one small bounce. Its parent stays at rest."""
    k = clamp((t - t0) / (t1 - t0)); h = m.bones[bone][0]; d = Vector(to) - h
    if k < .8: j = k / .8; z = d.z * j * j + up * 4 * j * (1 - j)
    else: j = (k - .8) / .2; z = d.z + .10 * up * 4 * j * (1 - j)
    return move(d.x * smooth(k) , d.y * smooth(k), z) * rot(min(k / .8, 1.0))

BLUE, SKY, ICE, DEEP = '#3f8cff', '#86c4ff', '#cfe8ff', '#1f49b8'
m = Lean('bastion', 'Bastion', height=3.0, side='vit', about='A church window that went for a walk and took the bell along. Opens into a dome with room for everybody.')

# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('body', (0, 0, .80), (0, 0, 1.1), 'root')
m.bone('west', (-.40, -.40, 1.30), (-.40, -.40, 1.5), 'body'); m.bone('east', (.40, -.40, 1.30), (.40, -.40, 1.5), 'body')
m.bone('rose', (0, -.40, 2.12), (0, -.40, 2.4), 'body'); m.bone('lamp', (0, -.48, 2.10), (0, -.6, 2.10), 'rose')
m.bone('cote', (0, -.36, 2.62), (0, -.36, 2.9), 'rose'); m.bone('core', (0, .05, .84), (0, .05, 1.2), 'body'); m.bone('bell', (0, -.36, 3.08), (0, -.36, 2.8), 'cote')
m.bones_lr('flag', (1.08, -.38, 1.76), (1.08, -.38, 1.1), 'body')
for f, y in (('f', -.30), ('b', .44)):
    m.bones_lr('thigh' + f, (.62, y, .82), (1.04, y * 1.25, .52), 'body'); m.bones_lr('shank' + f, (1.04, y * 1.25, .52), (.94, y * 1.5, .10), 'thigh' + f); m.bones_lr('foot' + f, (.94, y * 1.5, .10), (.94, y * 1.5 - .2, .04), 'shank' + f)
m.bone('crown', (0, 0, 3.30), (0, 0, 3.6), 'root')
for i in range(8): m.bone(f'wing{i}', (0, 0, 0), (0, 0, .4), 'root')
m.bone('toll', (0, 0, .4), (0, 0, .7), 'root', hidden=True)

# ---- the window: a pointed arch of porcelain, two lancets, a rose with a lamp in it
Y = -.42
ARCH = [(.80, .84), (.80, 1.72), (.70, 2.10), (.44, 2.46), (0, 2.76)]
def flat(b, pts, th, col, y=Y, **kw): m.pane(b, [(x, y, z) for x, z in pts], th, col, **kw)
for k, b in ((-1, 'west'), (1, 'east')):
    s = lambda pts: [(x * k, z) for x, z in pts][::k]
    flat(b, s([(0, .86), (.78, .86), (.78, 1.70), (0, 1.70)]), .10, LEAD)
    flat(b, s([(.08, .90), (.74, .90), (.74, 1.02), (.08, 1.02)]), .22, DEEP)
    flat(b, s([(.08, 1.06), (.385, 1.06), (.385, 1.44), (.08, 1.30)]), .22, BLUE if k > 0 else SKY); flat(b, s([(.425, 1.06), (.74, 1.06), (.74, 1.30), (.425, 1.44)]), .22, SKY if k > 0 else BLUE)
    flat(b, s([(.08, 1.34), (.385, 1.48), (.385, 1.72), (.08, 1.62)]), .22, ICE); flat(b, s([(.425, 1.48), (.74, 1.34), (.74, 1.60), (.425, 1.72)]), .22, ICE if k < 0 else SKY)
    m.tube([(x * k, Y, z) for x, z in ARCH[:2]], .115, PORC, b, seg=4)
    m.tube([(.0, Y - .06, .86), (.0, Y - .06, 1.66)], .055, GOLD, b, seg=4, metal=True)
flat('rose', [(-.78, 1.70), (.78, 1.70), (.68, 2.10), (.42, 2.45), (0, 2.72), (-.42, 2.45), (-.68, 2.10)], .10, LEAD)
m.tube([(-x, Y, z) for x, z in ARCH[1:]] + [(x, Y, z) for x, z in ARCH[1:-1][::-1]], .115, PORC, 'rose', seg=4)
for i in range(8):
    a0, a1 = i * pi / 4 + .045, (i + 1) * pi / 4 - .045; q = lambda a, r: (r * cos(a), 2.12 + r * sin(a))
    flat('rose', [q(a0, .24), q(a0, .43), q((a0 + a1) / 2, .50), q(a1, .43), q(a1, .24)], .22, (BLUE, SKY)[i % 2])
m.torus('rose', (0, Y - .10, 2.12), .235, .04, GOLD, axis='y', n=8, metal=True)
m.lathe('lamp', (0, Y - .08, 2.12), [(.21, 0), (.18, .08), (.06, .15)], BLUE, seg=8, rot=rx(90), glow=3)
# belfry with the bell
for k in (1, -1): m.box('cote', (.35 * k, -.36, 2.76), (.12, .16, .70), PORC)
m.raw([(-.54, -.60, 3.08), (.54, -.60, 3.08), (.54, -.12, 3.08), (-.54, -.12, 3.08), (0, -.64, 3.42), (0, -.08, 3.42)], [[3, 2, 1, 0], [0, 1, 4], [1, 2, 5, 4], [2, 3, 5], [3, 0, 4, 5]], 'cote', TEAM)
m.tube([(0, -.67, 3.43), (0, -.05, 3.43)], .055, GOLD, 'cote', seg=4, metal=True)
m.lathe('bell', (0, -.36, 2.76), [(.25, 0), (.18, .10), (.15, .24), (.05, .31)], '#ffcf5e', seg=8, metal=True); m.ball('bell', (0, -.36, 2.74), .07, LEAD, seg=5, rings=3)

# ---- body: a plinth, a dark core behind the panes
m.lathe('body', (0, 0, 0), [(.62, .62), (.92, .70), (.92, .84), (.80, .90)], PORC, seg=8, squash=.78, rot=rz(22.5))
m.lathe('body', (0, 0, 0), [(.60, .56), (.72, .63)], GOLD, seg=8, squash=.78, rot=rz(22.5), metal=True)
m.lathe('core', (0, .05, 0), [(.58, .88), (.56, 1.75), (.36, 2.15), (.10, 2.40)], LEAD, seg=8, squash=.94)
for k, s in ((1, '_l'), (-1, '_r')):
    m.pane('flag_l' if k > 0 else 'flag_r', [(k * .92, -.40, 1.72), (k * 1.24, -.34, 1.72), (k * 1.27, -.38, 1.16), (k * 1.09, -.42, 1.00), (k * .92, -.44, 1.16)][::-k], .06, TEAM)
    m.tube([(k * .80, -.40, 1.76), (k * 1.30, -.33, 1.76)], .05, GOLD, 'body', seg=4, metal=True)

# ---- four flying buttresses for legs
for f, y in (('f', -.30), ('b', .44)):
    m.tube([(.60, y, .80), (.86, y * 1.15, .74), (1.05, y * 1.25, .52)], [.15, .15, .12], PORC, f'thigh{f}_l', seg=4, mirror=True)
    m.tube([(1.05, y * 1.25, .56), (1.02, y * 1.36, .34), (.94, y * 1.5, .10)], [.13, .15, .11], PORC, f'shank{f}_l', seg=4, mirror=True)
    m.spike(f'thigh{f}_l', (1.02, y * 1.22, .58), (1.10, y * 1.25, .98), .11, GOLD, seg=4, metal=True, mirror=True)
    m.lathe(f'foot{f}_l', (.94, y * 1.5, 0), [(.21, 0), (.19, .07), (.10, .15)], GOLD, seg=6, metal=True, mirror=True)

# ---- the wings, drawn wide open (dome of 2.6 m); folded they are the apse behind the window
ROW = [(2.62, .22), (2.50, 1.45), (1.75, 2.62), (.50, 3.30)]
for i in range(8):
    b = f'wing{i}'; T_ = math.tan(math.radians(22.5)); L = [Vector((r * T_, r, z)) for r, z in ROW]; R = [Vector((-r * T_, r, z)) for r, z in ROW]
    m.tube([R[0], R[1], R[2], R[3]], [.085, .08, .075, .07], GOLD, b, seg=4, metal=True)
    m.pane(b, [L[0], R[0], R[1], L[1]], .09, (BLUE, SKY)[i % 2], inset=.17)
    m.tube([L[0], R[0]], .08, PORC, b, seg=4)
    lo, hi = (L[1] + R[1]) / 2, (L[2] + R[2]) / 2
    m.pane(b, [lo + Vector((0, 0, .10)), lo.lerp(hi, .45) + Vector((-.52, 0, 0)), hi - Vector((0, 0, .08)), lo.lerp(hi, .45) + Vector((.52, 0, 0))], .09, BLUE, glow=2)
m.lathe('crown', (0, 0, 3.22), [(.60, 0), (.56, .08), (.10, .42)], TEAM, seg=8, rot=rz(22.5)); m.torus('crown', (0, 0, 3.24), .60, .06, GOLD, n=8, metal=True, tilt=rz(22.5))
m.gem('crown', (0, 0, 3.72), (.11, .11, .20), GOLD, seg=4, metal=True)
# the sound of the bell
for i in range(12):
    a0, a1 = i * pi / 6, (i + 1) * pi / 6; e = lambda a, r, z: (r * cos(a), r * sin(a), z)
    m.pane('toll', [e(a0, 1.0, .36), e(a0, 1.12, .40), e(a1, 1.12, .40), e(a1, 1.0, .36)], .05, SKY, glow=3)

# ================= motion =================
LEGS = [dict(u=f'thigh{f}{s}', l=f'shank{f}{s}', f=f'foot{f}{s}', phase=ph, bend=(x, 0, .55)) for f, s, ph, x in (('f', '_l', 0, 1), ('b', '_r', .25, -1), ('f', '_r', .5, -1), ('b', '_l', .75, 1))]
KX, KY, KZ, UP = .155, .30, .615, .42
def wings(o, p, breath=0.0, late=1.0, body=None):
    """o: 0 folded behind the window, 1 a dome all round."""
    for i in range(8):
        u = i - 3.5; k = clamp(o * (1 + .35 * late) - .35 * late * (1 - abs(u) / 3.5)) if 0 < o < 1 else o; j = smooth(k)
        w = Pose(rz(u * lerp(26, 45, j)).q, (0, 0, lerp(UP, 0, j)), (lerp(KX * 1.12, 1, j), lerp(KY, 1, j) * (1 + breath), lerp(KZ, 1, smooth(k * 1.3)) * (1 + breath * .5)))
        if body: d = m.deltas(p, 'body')['body']; w = Pose(d.to_quaternion() @ w.q, d @ w.loc, w.s)
        p[f'wing{i}'] = w
    c = Pose(None, (0, lerp(.16, 0, o), lerp(-.98, 0, smooth(o * 1.3)) + breath * 1.6), (lerp(.62, 1.25, o),) * 3)
    if body: d = m.deltas(p, 'body')['body']; h = m.bones['crown'][0]; c = Pose(d.to_quaternion(), d @ (h + c.loc) - h, c.s)
    p['crown'] = c; return p
def soft(t, sw=1.0, n=1):
    return {'bell': rx(9 * sw * wave(t, 0, n)), 'flag_l': rx(5 * sw * wave(t, -.2, n)), 'flag_r': rx(5 * sw * wave(t, .1, n)), 'lamp': size(1 + .05 * wave(t, .2, 2))}
def idle(t):
    b = wave(t); p = merge(soft(t), {'body': move(0, 0, .02 * b) * ry(1.2 * wave(t, .2))}); m.plant(p, LEGS); return wings(0, p, .015 * b, body=True)
def walk(t):
    """Like a wardrobe being walked across a room."""
    s = wave(t, .05); d = wave(t, .1, 2)
    p = merge(soft(t, 2.6), {'body': move(-.05 * s, 0, -.02 + .035 * d) * ry(-5.5 * s) * rx(-3 + 1.5 * d) * rz(4 * wave(t, .2))}); p['bell'] = ry(24 * wave(t, .32)) * rx(6)
    m.step(p, t, LEGS, .56, .17, .68); return wings(0, p, 0, body=True)
def chime(t):
    """Rears up, throws itself forward: the bell strikes, the sound runs out over the ground."""
    c, s = bump(t, 0, .30, .44), bump(t, .36, .48, .92)
    p = merge(soft(t, .3), {'body': move(0, .10 * c - .16 * s, .10 * c - .14 * s) * rx(13 * c - 15 * s), 'lamp': size(1 + .7 * s), 'flag_l': rx(14 * c - 22 * s), 'flag_r': rx(14 * c - 22 * s)})
    p['bell'] = rx(track(t, (0, 0), (.30, 50), (.46, -62), (.62, 38), (.78, -18), (1, 0)))
    m.plant(p, LEGS); wings(0, p, .10 * s, body=True)
    if .44 < t < .92: g = (t - .44) / .48; p['toll'] = size(.6 + 2.3 * smooth(g), None, max(.01, 1 - ramp(g, .6, 1)))
    return p
SETZ = -.24
def dome(t, o, breath=0.0, ring=0.0):
    p = merge(soft(t, .5), {'body': move(0, .10 * o, SETZ * o)}); m.plant(p, LEGS)
    p['bell'] = rx(10 * o * wave(t)) if not ring else rx(ring)
    return wings(o, p, breath, body=o < 1e-3)
def unfold(t):
    """Crouches, throws the wings up and round, and sits down under its own roof."""
    if t <= 0: return idle(0)
    o = ramp(t, .22, .84); c = bump(t, 0, .14, .34); p = merge(soft(0, 0), {'body': move(0, .10 * ramp(t, .1, .6), SETZ * ramp(t, .45, .82) - .16 * c + .10 * bump(t, .2, .36, .55)) * rx(6 * c)}); m.plant(p, LEGS)
    p['bell'] = rx(40 * wave(t, 0, 3) * bump(t, .2, .6, 1)); p['lamp'] = size(1 + .6 * bump(t, .3, .7, 1))
    q = {**p}; wings(o, p, .06 * bump(t, .72, .84, 1)); a = ramp(t, .0, .3)
    if a < 1:
        wings(0, q, 0, body=True); mix = blend({b: q[b] for b in q if b[:4] in ('wing', 'crow')}, {b: p[b] for b in p if b[:4] in ('wing', 'crow')}, a); p.update(mix)
    return p
def set_idle(t): p = dome(t, 1.0, .012 * wave(t)); p['lamp'] = size(1.15 + .15 * wave(t)); return p
def set_chime(t):
    s = bump(t, .30, .46, .95); c = bump(t, 0, .26, .42); p = dome(0, 1.0, .05 * s - .02 * c, track(t, (0, .001), (.28, 60), (.44, -66), (.60, 44), (.78, -20), (1, .001)))
    p['lamp'] = size(1.15 + .8 * s)
    if .42 < t < .95: g = (t - .42) / .53; p['toll'] = size(2.2 + 1.6 * smooth(g), None, max(.01, 1 - ramp(g, .6, 1)))
    return p
def death(t):
    """The legs give way, the apse opens like a dropped fan, the window falls on its face; last of all the bell."""
    a = bump(t, 0, .10, .22); dn = ramp(t, .10, .34) ** 1.4
    p = merge(soft(t, 1), {'body': move(0, .10 * dn, .08 * a - .58 * dn) * rx(5 * a + 7 * dn) * ry(6 * dn)}); 
    for g in LEGS:
        x = g['bend'][0]; h = m.bones[g['l']][1]; m.reach(p, g['u'], g['l'], (h.x + x * .28 * dn, h.y * (1 + .2 * dn), .10), (x, 0, .5), last=g['f'], last_pose=ry(x * 18 * dn))
    wings(0, p, .06 * a, body=True)
    for i in range(8):
        u = i - 3.5; t0 = .20 + .03 * ((i * 5) % 8); k = clamp((t - t0) / .34) ** 2; b = f'wing{i}'
        if k > 0:
            ang = u * lerp(26, 40, k); tip = 97 * k; s = (KX * (1 + 1.5 * k), KY * (1 - .72 * k), KZ * (1 - .38 * k)); q = rz(ang).q @ rx(tip).q @ rz((170 if i % 2 else -170) * k).q; rim = Vector((0, ROW[0][0] * s[1], ROW[0][1] * s[2])); foot = rz(ang).q @ Vector((0, lerp(rim.y, .60 + .18 * (i % 3), k), lerp(p['body'].loc.z + UP + rim.z, .08, k)))
            p[b] = Pose(q, foot - q @ rim, s)
    k = clamp((t - .22) / .30); f = lambda t0, L=.32: clamp((t - t0) / L)
    for b, to, rot, t0 in (('west', (-.62, -1.05, .10), lambda k: rz(16 * k) * rx(-84 * k), .34), ('east', (.66, -1.0, .14), lambda k: rz(-22 * k) * rx(-80 * k), .40), ('rose', (.02, -1.55, .16), lambda k: rz(6 * k) * rx(-87 * k), .36), ('crown', (.95, .75, .10), lambda k: rz(80 * k) * rx(150 * k), .28)):
        k = f(t0)
        if k > 0:
            h = m.point({**p, b: Pose()} if b != 'crown' else p, b, m.bones[b][0]); z = lerp(h.z, to[2], k * k); m.put(p, b, (lerp(h.x, to[0], smooth(k)), lerp(h.y, to[1], smooth(k)), z), rot(k * k), (.62,) * 3 if b == 'crown' else None)
    k = f(.44, .5)
    if k > 0:
        h = m.point({**p, 'bell': Pose()}, 'bell', m.bones['bell'][0]); z = .30 + .55 * abs(cos(k * 2.5 * pi)) * (1 - k) ** 1.2 * 1.6
        m.put(p, 'bell', (lerp(h.x, -.75, k), lerp(h.y, -2.35, k) if False else lerp(-1.1, -2.2, k), z), rz(50 * k) * rx(-90 * ramp(k, 0, .3) - 0 * k) * rz(300 * k))
    p['lamp'] = size(max(.02, 1 - ramp(t, .55, .95) + .3 * wave(t, 0, 9) * bump(t, .4, .6, .9)))
    p['core'] = size(1, 1, max(.12, 1 - .9 * ramp(t, .26, .5))); p['flag_l'] = rx(-40 * dn); p['flag_r'] = rx(-40 * dn); return p
def spawn(t):
    """Plinth and legs first, then the two lancets, the rose, the bell; the apse closes behind them."""
    e = lambda a, b: ramp(t, a, b); g = lambda a, b: max(.02, track(t, (a, .02), (b, 1.10), (b + .08, 1.0)))
    p = merge(soft(t, 1), {'body': move(0, 0, -.10 * bump(t, .72, .82, 1))}); m.plant(p, LEGS); wings(0, p, 0, body=True); p['root'] = size(g(0, .20))
    for b, a, dx, dz, r in (('west', .14, -1.6, .6, -70), ('east', .20, 1.6, .6, 70), ('rose', .32, 0, 1.7, 0)): j = 1 - e(a, a + .28); p[b] = move(dx * j, 0, dz * j) * ry(r * j) * size(g(a, a + .26))
    p['core'] = size(1, 1, g(.12, .40)); p['cote'] = move(0, 0, .9 * (1 - e(.50, .74))) * size(g(.50, .74)); p['bell'] = rx(46 * wave(t, 0, 4) * e(.6, .7) * (1 - e(.75, 1)))
    for i in range(8):
        a = .22 + .045 * i; j = 1 - e(a, a + .24); w = p[f'wing{i}']; s = g(a, a + .22); p[f'wing{i}'] = Pose(w.q, w.loc + Vector((0, 1.3 * j, 1.0 * j)), w.s * s)
    j = 1 - e(.62, .86); w = p['crown']; p['crown'] = Pose(w.q, w.loc + Vector((0, 0, 1.2 * j)), w.s * g(.62, .84)); return p
m.clip('idle', 3.0, idle); m.clip('walk', 1.2, walk, speed=.56 / (.68 * 1.2)); m.clip('attack_a', 1.2, chime); m.clip('special', 1.5, unfold); m.clip('set_idle', 3.0, set_idle)
m.clip('set_attack', 1.2, set_chime); m.clip('death', 1.6, death); m.clip('spawn', 1.2, spawn)
m.attack('attack_a', 'Chime', 'area', .56, 2.5, SKY, damage='magic', radius=2.8, effect='push', bone='bell', at=(0, -.36, 2.76), about='Throws itself forward so that the bell strikes; the sound pushes them back.')
m.attack('special', 'Open the wings', 'self', 1.25, 0, BLUE, radius=2.7, effect='shield', bone='crown', at=(0, 0, 3.3), about='The apse opens into a dome that shields all inside.')
m.attack('set_attack', 'Great chime', 'area', .54, 3.5, SKY, damage='magic', radius=3.8, effect='push', bone='bell', at=(0, -.36, 2.76), about='The bell strikes under the dome.')
m.done()
