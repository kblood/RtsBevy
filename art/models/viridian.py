"""Viridian: a bent porcelain gardener in a straw hat of gold, with a pot on its back and a parasol tree of green glass in the pot."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *
import numpy as np

WHITE, GOLD, LEAD, SHADOW = '#f4f1ea', '#e8b64a', '#2b2e3c', '#c9c3ba'


class Glass(Model):
    """Thrifty shapes, panes in lead lines, and pieces that fall apart or fly together."""
    def raw(self, verts, faces, weights, color, **kw):       # flat ends of tubes and lathes: one polygon and no middle point
        n = getattr(self, 'ends', 0); self.ends = 0
        if n:
            b = len(verts) - 1 - n; faces = [list(range(n, 0, -1))] + faces[n:-n] + [list(range(b, b + n))]
            faces = [[i - 1 for i in f] for f in faces]; verts = verts[1:-1]; weights = weights if isinstance(weights, str) else weights[1:-1]
        super().raw(verts, faces, weights, color, **kw)
    def lathe(self, bone, at, profile, color, seg=8, **kw): self.ends = seg; super().lathe(bone, at, profile, color, seg=seg, **kw)
    def tube(self, path, radii, color, bones, seg=5, **kw): self.ends = seg if kw.get('cap', True) else 0; super().tube(path, radii, color, bones, seg=seg, **kw)
    def cone(self, bone, a, b, r, color, seg=4, turn=0, **kw):
        a, b = Vector(a), Vector(b); d = (b - a).normalized(); s = Vector((1, 0, 0)) if abs(d.x) < .9 else Vector((0, 1, 0)); s = (s - d * s.dot(d)).normalized(); u = d.cross(s)
        self.raw([a + (s * cos(2 * pi * i / seg + turn) + u * sin(2 * pi * i / seg + turn)) * r for i in range(seg)] + [b], [[i, (i + 1) % seg, seg] for i in range(seg)] + [list(range(seg))[::-1]], bone, color, **kw)
    def gem(self, bone, at, r, up, down, color, seg=5, **kw):   # double cone
        at = Vector(at); v = [at + Vector((r * cos(2 * pi * i / seg), r * sin(2 * pi * i / seg), 0)) for i in range(seg)] + [at + Vector((0, 0, up)), at - Vector((0, 0, down))]
        self.raw(v, [[i, (i + 1) % seg, seg] for i in range(seg)] + [[(i + 1) % seg, i, seg + 1] for i in range(seg)], bone, color, **kw)
    def ring(self, bone, at, R, r, color, seg=12, rot=None, sides=4, **kw):
        """Ring round the Y axis (turn it with rot). r: (outwards, along the axis)."""
        q = rot.q if rot else Quaternion(); at = Vector(at); rr, rh = r if isinstance(r, tuple) else (r, r); v = []
        for i in range(seg):
            a = 2 * pi * i / seg
            for j in range(sides):
                b = 2 * pi * j / sides; k = R + rr * cos(b); v.append(at + q @ Vector((k * cos(a), -rh * sin(b), k * sin(a))))
        self.raw(v, [[i * sides + j, (i + 1) % seg * sides + j, (i + 1) % seg * sides + (j + 1) % sides, i * sides + (j + 1) % sides] for i in range(seg) for j in range(sides)], bone, color, **kw)
    def pane(self, bone, pts, color, thick=.04, back=True, **kw):
        """Flat plate with these corners, counter-clockwise from its bright side."""
        p = [Vector(x) for x in pts]; n = len(p); o = Vector()
        for a, b in zip(p, p[1:] + p[:1]): o += a.cross(b)
        o = o.normalized() * thick / 2
        self.raw([x + o for x in p] + [x - o for x in p], [list(range(n))] + ([list(range(2 * n - 1, n - 1, -1))] if back else []) + [[(i + 1) % n, i, n + i, n + (i + 1) % n] for i in range(n)], bone, color, **kw)
    def leaf(self, bone, base, tip, width, up, c1, c2=None, g1=0, g2=0, thick=.05, prof=((.42, 1),), lead=.035):
        """A pane cut as a leaf or feather: two halves of glass with a ridge between, in a lead line. up: where its face looks."""
        b, t, up = Vector(base), Vector(tip), Vector(up); d = t - b; side = d.cross(up).normalized() * width / 2; n = side.cross(d).normalized()
        top = max(prof, key=lambda p: p[1])[0]; mid = b + d * top
        for s, c, g in ((1, c1, g1), (-1, c2 or c1, g2)):
            edge = [b] + [b + d * k + side * s * w for k, w in prof] + [t]; e = len(edge); f = []
            for i in range(e - 1): f += [[i, i + 1, e], [i + 1, i, e + 1]]
            self.raw(edge + [mid + n * thick, mid - n * thick], f if s > 0 else [x[::-1] for x in f], bone, c, glow=g)
        if lead:
            u = d.normalized(); L = [b - u * lead] + [b + d * k + side * w + side.normalized() * lead for k, w in prof] + [t + u * lead * 1.6] + [b + d * k - side * w - side.normalized() * lead for k, w in reversed(prof)]
            G = [b] + [b + d * k + side * w for k, w in prof] + [t] + [b + d * k - side * w for k, w in reversed(prof)]; e = len(L)      # a frame round the glass (materials are double-sided)
            self.raw([x + n * .006 for x in L + G], [[i, (i + 1) % e, e + (i + 1) % e, e + i] for i in range(e)], bone, LEAD)

    # ---------- pieces: every bone with a shape is a shard of its own
    def shards(self):
        if hasattr(self, '_sh'): return self._sh
        d = {}
        for v, w in zip(self.v, self.w): d.setdefault(max(w, key=w.get), []).append(v)
        self._sh = {}; rnd = random.Random(7)
        for b, vs in d.items():
            if b in self.hidden: continue
            a = np.array([tuple(v) for v in vs]); c = a.mean(0); _, e = np.linalg.eigh(np.cov((a - c).T)); n = Vector(e[:, 0])
            if n.z < 0: n = -n
            q = Quaternion((0, 0, 1), rnd.uniform(-1.4, 1.4)) @ n.rotation_difference(Vector((0, 0, 1))); c = Vector(c)
            self._sh[b] = (c, q, max(-min((q @ (v - c)).z for v in vs), .02), rnd.random(), rnd.uniform(-1, 1))
        return self._sh
    def placed(self, world, base):
        """Pose from wanted frames in model space."""
        out, D = {}, {}
        for b in self.order:
            h, _, par = self.bones[b]
            if b in self.hidden and b not in world: 
                p = base.get(b) or Pose(s=(.001,) * 3); out[b] = p; D[b] = D[par]; continue
            P = D[par] if par else Matrix(); D[b] = world.get(b, P); x = P.inverted() @ D[b]
            out[b] = Pose(x.to_quaternion(), (x @ h) - h, x.to_scale())
        return out
    def shatter(self, base, t, spread=.7, up=.5, start=.12, dur=.55):
        """Falls apart into its shards, the high ones later and farther."""
        D0, W = self.deltas(base), {}; top = max(s[0].z for s in self.shards().values())
        for b, (c, q1, land, r, r2) in self.shards().items():
            c0 = D0[b] @ c; q0 = D0[b].to_quaternion(); s = (t - start - .12 * r) / dur; k = clamp(s); h = c0.z / top
            out = Vector((c0.x, c0.y, 0)); out = (out.normalized() if out.length > .08 else Vector((cos(r * 6.3), sin(r * 6.3), 0))) + Vector((r2 * .7, (r - .5) * 1.2, 0))
            z = lerp(c0.z, land, k * k) + up * (.4 + h * r) * 4 * k * (1 - k) * .5 + (.10 * h * abs(sin(pi * clamp((s - 1) / .3))) if s > 1 else 0)
            p = Vector((c0.x, c0.y, 0)) + out * spread * (.35 + .8 * h) * (1 - (1 - k) ** 1.6); p.z = z
            W[b] = Matrix.Translation(p) @ q0.slerp(q0 @ (q0.inverted() @ q1), smooth(k)).to_matrix().to_4x4() @ Matrix.Translation(-c)
        return self.placed(W, base)
    def gather(self, end, t, wide=1.0, high=1.2, turn=2.6, each=.42):
        """Shards fly in on a spiral and join from below upwards."""
        D1, W = self.deltas(end), {}; top = max(s[0].z for s in self.shards().values())
        for b, (c, q1, land, r, r2) in self.shards().items():
            c1 = D1[b] @ c; a0 = (1 - each) * clamp(.85 * c1.z / top + .25 * r - .10) * .96; k = 1 - (1 - clamp((t - a0) / each)) ** 2.2; u = 1 - k
            off = Vector((cos(r * 6.3 + (u + (1 - t) * .6) * turn), sin(r * 6.3 + (u + (1 - t) * .6) * turn), 0)) * wide * u + Vector((0, 0, high * u * (.3 + r)))
            s = lerp(.08, .55, ramp(t, 0, .22)) + .45 * clamp(k * 1.6)
            W[b] = Matrix.Translation(c1 + off) @ (D1[b].to_quaternion() @ Quaternion((r2, .4, .6), u * 3)).to_matrix().to_4x4() @ Matrix.Diagonal((s, s, s, 1)) @ Matrix.Translation(-c)
        return self.placed(W, end)


LEAF, DEEP, MINT, SAP = '#3fe07a', '#1c8f55', '#b6f7cb', '#6df09a'
m = Glass('viridian', 'Viridian', height=2.2, side='vit', about='An old gardener who carries the tree on its back. It waters friends and the light of its leaves makes enemies slow.')

# ---- bones: it glides, the hem hangs just above the ground
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('robe', (0, .02, .78), (0, .02, .1), 'root')
m.bone('hem', (0, .02, .42), (0, .02, .05), 'robe')
m.bone('chest', (0, .02, .80), (0, -.10, 1.15), 'root')
m.bone('head', (0, -.24, 1.20), (0, -.32, 1.45), 'chest')
m.bone('pot', (0, .24, .92), (0, .28, 1.2), 'chest')
m.bone('trunk', (0, .28, 1.22), (0, .34, 1.62), 'pot')
CZ = 1.80
m.bone('crown', (0, .30, 1.62), (0, .16, 1.95), 'trunk')
CC = Vector((0, .27, CZ)); N = 7
for i in range(N):
    a = 2 * pi * i / N - pi / 2; m.bone(f'leaf{i}', CC + Vector((.10 * cos(a), .10 * sin(a), 0)), CC + Vector((.8 * cos(a), .8 * sin(a), -.2)), 'crown')
m.bone('top', CC + Vector((0, 0, .06)), CC + Vector((0, 0, .4)), 'crown')
m.bone('halo', CC + Vector((0, 0, .22)), CC + Vector((0, 0, .4)), 'crown')
m.bones_lr('fruit', (.44, -.20, 1.58), (.44, -.20, 1.3), 'crown')
m.bones_lr('arm', (.20, -.08, 1.12), (.40, -.12, .90), 'chest')
m.bones_lr('fore', (.40, -.12, .90), (.36, -.44, .86), 'arm')
m.bone('can', (-.36, -.46, .84), (-.36, -.6, .8), 'fore_r')
m.bone('sprout', (.36, -.46, .86), (.36, -.46, 1.1), 'fore_l')
m.bone('apron', (0, -.17, .84), (0, -.36, .3), 'robe')
m.bone('water', (-.36, -1.12, .92), (-.36, -1.3, .8), 'can', hidden=True)
m.bone('rain', CC, CC + Vector((0, 0, -.5)), 'root', hidden=True)

# ---- robe: a porcelain bell with green church windows
K = 8; prof = [(.45, .10), (.40, .42), (.21, .80)]
def R(i, r, z): a = 2 * pi * (i + .5) / K; return (r * sin(a), .02 - r * cos(a), z)
m.lathe('hem', (0, .02, 0), [(.30, .16), (.45, .08), (.41, .42)], WHITE, seg=K, rot=rz(22.5))
m.lathe('robe', (0, .02, 0), [(.41, .42), (.21, .80), (.15, .88)], WHITE, seg=K, rot=rz(22.5))
m.lathe('hem', (0, .02, 0), [(.435, .38), (.435, .45)], GOLD, seg=K, rot=rz(22.5), metal=True)
for i in range(K):
    if i in (0, 7): continue
    b0, b1 = R(i, .47, .14), R(i + 1, .47, .14); t0, t1 = R(i, .432, .36), R(i + 1, .432, .36); q = lambda a, b, k: tuple(lerp(x, y, k) for x, y in zip(a, b))
    mid = q(q(b0, b1, .5), q(t0, t1, .5), 1.0)
    m.pane('hem', [q(b0, b1, .2), q(b0, b1, .8), q(t0, t1, .8), q(q(t0, t1, .5), (0, .02, .5), .03), q(t0, t1, .2)], (LEAF, DEEP)[i % 2], thick=.03, back=False, glow=(2, 0)[i % 2])
for a, b in (((.12, -.19, .86), (.22, -.44, .46)), ((.22, -.44, .46), (.17, -.53, .18))): m.pane('apron', [(-a[0], *a[1:]), (-b[0], *b[1:]), b, a], TEAM, thick=.05)
m.pane('apron', [(-.17, -.53, .18), (0, -.55, .07), (.17, -.53, .18)], GOLD, thick=.05, metal=True)
m.gem('apron', (0, -.47, .44), .07, .09, .11, MINT, seg=4, glow=4)
# ---- chest, bent under the load; collar, head lantern
m.tube([(0, .02, .80), (0, .02, 1.00), (0, -.10, 1.18), (0, -.20, 1.24)], [(.17, .15), (.24, .19), (.20, .16), (.10, .09)], WHITE, 'chest', seg=7)
m.lathe('chest', (0, .02, .80), [(.205, 0), (.205, .07)], GOLD, seg=7, metal=True)
m.lathe('head', (0, -.27, 1.22), [(.08, 0), (.145, .07), (.135, .21)], LEAF, seg=6, glow=4)
m.lathe('head', (0, -.27, 1.18), [(.05, 0), (.14, .07)], GOLD, seg=6, metal=True)
m.lathe('head', (0, -.27, 1.42), [(.30, -.04), (.27, 0), (.11, .06), (.07, .16)], GOLD, seg=8, metal=True)       # straw hat
m.lathe('head', (0, -.27, 1.42), [(.135, .045), (.10, .10)], TEAM, seg=8)
# ---- pot and trunk
m.lathe('pot', (0, .30, .88), [(.13, 0), (.21, .26)], WHITE, seg=7, rot=rx(6))
m.lathe('pot', (0, .285, 1.13), [(.245, 0), (.245, .08)], TEAM, seg=7, rot=rx(6))
m.lathe('pot', (0, .28, 1.21), [(.19, 0), (.10, .05)], LEAD, seg=6)
m.tube([(0, .28, 1.20), (.06, .36, 1.40), (-.02, .34, 1.62)], [.085, .07, .06], GOLD, 'trunk', seg=5, metal=True)
m.tube([(-.02, .34, 1.60), (0, .30, 1.74), (0, .27, 1.86)], [.062, .06, .08], GOLD, 'crown', seg=5, metal=True)
for s in (1, -1): m.tube([(0, .30, 1.68), (.24 * s, .06, 1.69), (.44 * s, -.20, 1.59)], [.045, .035, .025], GOLD, 'crown', seg=4, metal=True)
# ---- the tree: a parasol of great leaves
for i in range(N):
    a = 2 * pi * i / N - pi / 2; d = Vector((cos(a), sin(a), 0)); hot = i % 2 == 0
    m.leaf(f'leaf{i}', CC + d * .06 + Vector((0, 0, .04)), CC + d * .84 - Vector((0, 0, .16)), .60, d * .25 + Vector((0, 0, 1)), LEAF if hot else SAP, DEEP, 2 if hot else 0, 0, thick=.07, prof=((.40, .92), (.68, .90)), lead=.035)
for i in range(4):
    a = pi / 2 * i + .35; d = Vector((cos(a), sin(a), 0))
    m.leaf('top', CC + d * .03 + Vector((0, 0, .10)), CC + d * .46 + Vector((0, 0, .22)), .42, Vector((0, 0, 1)) - d * .4, MINT, SAP, 0, 0, thick=.06, lead=.03)
m.gem('top', CC + Vector((0, 0, .22)), .10, .20, .16, MINT, seg=5, glow=4)
m.ring('halo', CC + Vector((0, 0, .17)), .50, (.05, .035), TEAM, seg=14, rot=rx(90))
for s in (1, -1):
    m.tube([(.44 * s, -.20, 1.59), (.44 * s, -.20, 1.50)], .018, LEAD, 'fruit_l' if s > 0 else 'fruit_r', seg=3)
    m.gem('fruit_l' if s > 0 else 'fruit_r', (.44 * s, -.20, 1.42), .085, .10, .15, MINT, seg=5, glow=4)
# ---- arms, watering can, a seedling in a cup
m.tube([(.18, -.08, 1.14), (.40, -.12, .90)], [.085, .07], WHITE, 'arm_l', seg=5, mirror=True)
m.tube([(.40, -.12, .90), (.38, -.28, .88), (.36, -.44, .86)], [.07, .12, .045], WHITE, 'fore_l', seg=5, mirror=True)
m.ball('fore_l', (.36, -.46, .86), .065, GOLD, seg=5, rings=4, metal=True, mirror=True)
m.lathe('can', (-.36, -.60, .62), [(.17, 0), (.15, .24), (.07, .28)], GOLD, seg=7, metal=True)
m.tube([(-.36, -.68, .68), (-.36, -.92, .80), (-.36, -1.04, .96)], [.05, .035, .03], GOLD, 'can', seg=4, metal=True)
m.cone('can', (-.36, -1.12, 1.06), (-.36, -1.00, .90), .10, WHITE, seg=6)
m.tube([(-.36, -.70, .88), (-.36, -.60, .99), (-.36, -.46, .90)], .028, GOLD, 'can', seg=4, metal=True)
m.lathe('sprout', (.36, -.48, .90), [(.06, 0), (.10, .13)], WHITE, seg=6)
for s in (1, -1): m.leaf('sprout', (.36, -.48, 1.01), (.36 + .16 * s, -.50, 1.18), .11, (-s * .6, -.3, .8), LEAF, MINT, 2, 0, thick=.03, lead=0)
# ---- light that is poured
for i in range(5):
    k = i / 4; m.gem('water', (-.36 + .10 * ((i * 2) % 3 - 1), -1.20 - .42 * k, .98 - .46 * k * k), .085 + .03 * (i % 2), .15, .11, LEAF, seg=4, glow=4)
for i in range(9):
    a = i * pi / 4.5; r = (.62, .95, .80)[i % 3]; m.gem('rain', (r * cos(a), .1 + r * sin(a), 1.45 - .22 * (i % 3)), .075, .22, .12, (MINT, LEAF)[i % 2], seg=4, glow=4)


# ---- moving
def leaves(f, k=1):        # f(i, side) = how far it lifts, degrees
    out = {}
    for i in range(N):
        a = 2 * pi * i / N - pi / 2; ax = Vector((-sin(a), cos(a), 0)); out[f'leaf{i}'] = Pose(Quaternion(-ax, math.radians(f(i))), s=(k, k, k))
    return out
def idle(t):
    return merge(leaves(lambda i: -4 + 5 * wave(t, i / N)), {
        'root': move(0, 0, .03 + .03 * wave(t)), 'chest': rx(2 * wave(t, .1)), 'head': rz(10 * wave(t, .1)) * rx(3 * wave(t, .3)), 'robe': ry(1.5 * wave(t, .2)), 'hem': ry(3 * wave(t, .1)) * rx(3 * wave(t, .35)),
        'crown': ry(2.5 * wave(t, .3)) * rx(2 * wave(t, .1)), 'top': rz(12 * wave(t, .1)) * size(1 + .05 * wave(t)), 'halo': move(0, 0, .03 * wave(t, .4)) * ry(4 * wave(t, .2)), 'fruit_l': ry(9 * wave(t, .1)), 'fruit_r': ry(9 * wave(t, .3)),
        'arm_l': rx(3 * wave(t, .1)), 'arm_r': rx(-3 * wave(t, .1)), 'can': rx(5 * wave(t, .3)), 'sprout': ry(5 * wave(t, .4)), 'apron': rx(-2 + 3 * wave(t, .3))})
def walk(t):          # a shuffle: two pushes in each round, the load sways behind
    return merge(leaves(lambda i: -10 + 8 * wave(t, .3 + .2 * sin(2 * pi * i / N), 2)), {
        'root': move(.03 * wave(t), 0, .05 + .045 * wave(t, 0, 2)) * rx(-7 + 2 * wave(t, .2, 2)) * ry(4 * wave(t, .05)), 'chest': rx(-5 - 3 * wave(t, .15, 2)) * rz(6 * wave(t)), 'head': rx(9 + 4 * wave(t, .2, 2)) * rz(-6 * wave(t)),
        'robe': ry(-3 * wave(t, -.05)), 'hem': rx(-9 + 7 * wave(t, -.1, 2)) * ry(-7 * wave(t, -.1)), 'apron': rx(-6 + 7 * wave(t, -.15, 2)), 'trunk': rx(4 - 4 * wave(t, 0, 2)) * ry(-5 * wave(t, 0)), 'crown': rx(4 - 5 * wave(t, -.1, 2)) * ry(-7 * wave(t, -.08)),
        'halo': move(0, 0, .03 * wave(t, -.2, 2)) * ry(-6 * wave(t, -.2)), 'fruit_l': rx(-14 + 16 * wave(t, -.1, 2)), 'fruit_r': rx(-14 + 16 * wave(t, -.2, 2)), 'arm_r': rx(16 * wave(t)), 'arm_l': rx(-14 * wave(t)), 'can': rx(-14 * wave(t, -.05)), 'sprout': rx(12 * wave(t))})
def pour(t):          # swings the can up and throws a gush of light
    b = bump(t, 0, .30, .50); f = track(t, (.28, 0), (.46, 1), (.66, 1), (1, 0)); w = bump(t, .42, .56, .82)
    p = merge(idle(0), leaves(lambda i: 14 * f - 8 * b), {
        'root': rx(6 * b - 9 * f) * move(0, .10 * b - .16 * f, 0), 'chest': rz(-26 * b + 24 * f) * rx(8 * b - 8 * f), 'head': rz(18 * b - 14 * f) * rx(6 * f), 'hem': rx(-6 * b + 10 * f), 'crown': rx(-8 * b + 10 * f), 'fruit_l': rx(24 * f - 14 * b), 'fruit_r': rx(24 * f - 14 * b),
        'arm_r': rx(-34 * b + 66 * f), 'fore_r': rx(34 * b + 4 * f), 'can': rx(26 * b - 62 * f), 'arm_l': rx(-22 * f) * ry(12 * f), 'halo': move(0, 0, .06 * f) * rx(-14 * b + 16 * f) * size(1 + .15 * f)})
    if w > .01: p['water'] = size(w) * move(0, -.55 * ramp(t, .42, .85), -.12 * ramp(t, .42, .85)) * rx(40)
    return p
def bless(t):         # curls up, then the whole tree opens and lets light fall
    b = bump(t, 0, .26, .44); f = track(t, (.24, 0), (.44, 1), (.74, 1), (1, 0)); r = track(t, (.40, 0), (.46, 1), (.80, 1), (.92, 0))
    p = merge(idle(0), leaves(lambda i: -34 * b + 13 * f, 1 - .12 * b + .32 * f), {
        'root': move(0, 0, -.05 * b + .14 * f), 'chest': rx(-14 * b + 12 * f), 'head': rx(-10 * b + 16 * f), 'robe': size(1 + .05 * b), 'hem': size(1 + .10 * b - .06 * f), 'crown': rz(-20 * b + 40 * f * (1 - t)) * move(0, 0, -.06 * b + .04 * f), 'top': size(1 - .3 * b + .25 * f),
        'halo': size(1 - .2 * b + .35 * f) * move(0, 0, .10 * f), 'arm_l': ry(-64 * f) * rx(10 * f - 14 * b), 'arm_r': ry(64 * f) * rx(10 * f - 14 * b), 'fruit_l': size(1 + .5 * f), 'fruit_r': size(1 + .5 * f), 'sprout': size(1 + .6 * f)})
    if r > .01: p['rain'] = size(.75 + .35 * r, .75 + .35 * r, r) * move(0, 0, .35 - 1.0 * ramp(t, .42, .92)) * rz(70 * t)
    return p
m.clip('idle', 2.8, idle)
m.clip('walk', 1.2, walk, speed=1.9)
m.clip('attack_a', 1.0, pour)
m.attack('attack_a', 'Heavy light', 'projectile', .50, 6.0, LEAF, damage='magic', radius=.8, effect='slow', bone='can', at=(-.36, -1.12, 1.06), about='A gush of green light that sticks to enemies and makes them slow.')
m.clip('special', 1.5, bless)
m.attack('special', 'Watering', 'area', [.68, .90, 1.12], 5.0, LEAF, damage='magic', radius=4.0, effect='heal', bone='crown', at=tuple(CC), about='The tree opens and its light mends all friends around.')
for b, a in (('robe', 100), ('hem', 80)):             # the bell lies on its side, not on its rim
    c, q, _, r, r2 = m.shards()[b]; q = rz(40).q @ rx(a).q; m._sh[b] = (c, q, max(.02, -min((q @ (v - c)).z for v, w in zip(m.v, m.w) if max(w, key=w.get) == b)), r, r2)
def die(t):               # the load wins: the tree topples over its shoulder and bursts on the ground
    f = ramp(t, .06, .46) ** 1.5
    p = merge(idle(0), {'trunk': ry(82 * f) * move(.28 * f, 0, -.35 * f), 'pot': ry(24 * f), 'robe': ry(-10 * f), 'hem': ry(-10 * f), 'top': move(0, 0, .25 * f), 'halo': move(0, 0, .45 * f), 'root': rx(12 * ramp(t, 0, .18)), 'chest': rx(14 * ramp(t, 0, .18)), 'arm_l': ry(-40 * ramp(t, 0, .18)), 'arm_r': ry(40 * ramp(t, 0, .18))})
    return m.shatter(p, t, spread=.8, up=.7, start=.20, dur=.44)
m.clip('death', 1.4, die)
m.clip('spawn', 1.2, lambda t: m.gather(idle(0), t, wide=1.0, high=1.0))
m.done()
