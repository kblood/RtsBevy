"""Amaranth: a violet flower of leaded glass that dances on two needles, a crescent moon on her hood and a crescent dagger in each hand."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

PORC, GOLD, LEAD = '#f4f1ea', '#e8b64a', '#2b2e3c'
RED, YELLOW, BLUE, ORANGE, GREEN, VIOLET = '#ff4438', '#ffd23e', '#3f8cff', '#ff8a2a', '#3fe07a', '#b05cff'
MIR, MIR2, MIR3 = '#d9eefa', '#9cc8e8', '#6a9fd0'            # the tints of a mirror, wedge by wedge
G = 9.8

class Glass(Model):
    """Leaded panes, thrifty shapes, and poses that take the figure apart into its pieces."""
    def raw(self, verts, faces, weights, color, **kw):         # flat ends of tubes and lathes: one polygon, no middle point
        n = getattr(self, 'ends', 0); self.ends = 0
        if n:
            b = len(verts) - 1 - n; faces = [list(range(n, 0, -1))] + faces[n:-n] + [list(range(b, b + n))]
            faces = [[i - 1 for i in f] for f in faces]; verts = verts[1:-1]; weights = weights if isinstance(weights, str) else weights[1:-1]
        super().raw(verts, faces, weights, color, **kw)
    def lathe(self, bone, at, profile, color, seg=12, **kw): self.ends = seg; super().lathe(bone, at, profile, color, seg=seg, **kw)
    def tube(self, path, radii, color, bones, seg=6, **kw): self.ends = seg if kw.get('cap', True) else 0; super().tube(path, radii, color, bones, seg=seg, **kw)
    def gem(self, bone, a, b, r, color, n=4, mid=.4, flat=1.0, **kw):
        """Pointed at both ends: shards, drops, pins."""
        a, b = Vector(a), Vector(b); d = (b - a).normalized(); s = Vector((1, 0, 0)) if abs(d.x) < .9 else Vector((0, 1, 0)); s = (s - d * s.dot(d)).normalized(); u = d.cross(s); c = a.lerp(b, mid)
        super().raw([a] + [c + s * r * cos(2 * pi * i / n) + u * r * flat * sin(2 * pi * i / n) for i in range(n)] + [b],
                    [[0, 1 + (i + 1) % n, 1 + i] for i in range(n)] + [[1 + i, 1 + (i + 1) % n, n + 1] for i in range(n)], bone, color, **kw)
    def pane(self, bone, pts, at, rot=None, rim=.05, thick=.05, glass=((MIR, 0),), frame=GOLD, bulge=.02, back=None, metal=True, apex=None, gm=False, inner=None):
        """A pane of glass in its frame, standing in the XZ plane, front to -Y. pts: outline (x, z), counter-clockwise from the front.
        glass: (colour, glow) for each wedge in turn. bone: one name, or one for each wedge (then it breaks along the wedges)."""
        q = rot.q if rot else Quaternion(); at = Vector(at); n = len(pts); P = [Vector((p[0], 0, p[1])) for p in pts]; back = bulge if back is None else back
        c = Vector((apex[0], 0, apex[1])) if apex else sum(P, Vector()) / n; I = [p + (c - p) * (rim / (c - p).length) for p in P]; h = Vector((0, thick / 2, 0))
        for i in range(n):
            j = (i + 1) % n; b = bone if isinstance(bone, str) else bone[i]; X = lambda L: [at + q @ v for v in L]
            self.raw(X([P[i] - h, P[j] - h, I[j] - h, I[i] - h, P[i] + h, P[j] + h, I[j] + h, I[i] + h]), [[0, 1, 2, 3], [7, 6, 5, 4], [0, 4, 5, 1]], b, frame, metal=metal and frame != TEAM, shade=.05)
            for (col, gl), s, d, face in ((glass[i % len(glass)], -1, bulge, [0, 1, 2]), ((inner or glass)[i % len(inner or glass)], 1, back, [0, 2, 1])):
                self.raw(X([c + s * (h * .5 + Vector((0, d, 0))), I[i] + s * h * .5, I[j] + s * h * .5]), [face], b, col, glow=gl, shade=.04, metal=gm and not gl)
    def cloth(self, grid, weight, color, th=.014):
        """Thin two-sided cloth over rows of points."""
        ni, nj = len(grid), len(grid[0]); g = [[Vector(p) for p in r] for r in grid]; v, w, f = [], [], []
        for i in range(ni):
            for j in range(nj):
                a = g[min(i + 1, ni - 1)][j] - g[max(i - 1, 0)][j]; b = g[i][min(j + 1, nj - 1)] - g[i][max(j - 1, 0)]; k = a.cross(b).normalized() * th
                v += [g[i][j] + k, g[i][j] - k]; w += [weight(i, j)] * 2
        x = lambda i, j: 2 * (i * nj + j)
        for i in range(ni - 1):
            for j in range(nj - 1): k = [x(i, j), x(i + 1, j), x(i + 1, j + 1), x(i, j + 1)]; f += [k, [a + 1 for a in reversed(k)]]
        edge = [x(i, 0) for i in range(ni)] + [x(ni - 1, j) for j in range(1, nj)] + [x(i, nj - 1) for i in range(ni - 2, -1, -1)] + [x(0, j) for j in range(nj - 2, 0, -1)]
        for a, b in zip(edge, edge[1:] + edge[:1]): f.append([b, a, a + 1, b + 1])
        self.raw(v, f, w, color, shade=.08)

    # ---- pieces: want = bone -> (place of its head, turn, size), all in the model's space
    def world(self, base, want):
        out, D = dict(base), {}
        for b in self.order:
            h, _, par = self.bones[b]; P = D[par] if par else Matrix(); p = base.get(b) or (size(.001) if b in self.hidden else Pose())
            if b in want: pos, q, s = want[b]; p = Pose(P.to_quaternion().inverted() @ q, P.inverted() @ Vector(pos) - h, (s / P.median_scale,) * 3); out[b] = p
            D[b] = P @ Matrix.Translation(h + p.loc) @ p.q.to_matrix().to_4x4() @ Matrix.Diagonal((*p.s, 1)) @ Matrix.Translation(-h)
        return out
    def floor(self, b, q, pieces):
        """Height of the bone's head at which the piece, so turned, just touches the ground."""
        if not hasattr(self, 'own'): self.own = {}
        if b not in self.own:
            kin = {b}
            for c in self.order:
                if self.bones[c][2] in kin and c not in pieces and c not in self.hidden: kin.add(c)
            h = self.bones[b][0]; self.own[b] = [v - h for v, w in zip(self.v, self.w) if max(w, key=w.get) in kin] or [Vector()]
        return -min((q @ v).z for v in self.own[b]) + .004
    def shatter(self, base, sec, pieces, t0=.1):
        """pieces: bone -> (rest axis that points up when it lies, speed outwards, speed upwards, delay, turn when lying)."""
        D = self.deltas(base); want = {}
        for b, (up, vo, vu, delay, yaw) in pieces.items():
            H, Q = D[b] @ self.bones[b][0], D[b].to_quaternion(); c = D[b] @ (sum(self.bones[b][:2], Vector()) / 2); out = Vector((c.x, c.y, 0)); out = out.normalized() if out.length > .05 else rz(yaw).q @ Vector((0, -1, 0))
            end = rz(yaw).q @ Vector(up).rotation_difference(Vector((0, 0, 1))); lie = self.floor(b, end, pieces); T = max(.12, (vu + math.sqrt(vu * vu + 2 * G * max(H.z - lie, .02))) / G)
            u = max(0, sec - t0 - delay); k = clamp(u / T); q = Q.slerp(end, k ** 1.4); z = H.z + vu * u - G / 2 * u * u if k < 1 else lie + .10 * abs(sin(pi * clamp((u - T) / .16))) * min(1, T * 1.6)
            want[b] = (Vector((H.x, H.y, max(z, self.floor(b, q, pieces) if u > 0 else z))) + out * vo * (min(u, T) + .12 * smooth((u - T) / .3)), q, 1.0)
        return self.world(base, want)
    def gather(self, base, t, pieces, wide=.9, turn=200):
        """Shards fly in and join from below upwards."""
        D = self.deltas(base); want = {}; hs = {b: (D[b] @ self.bones[b][0]).z for b in pieces}; lo, hi = min(hs.values()), max(hs.values())
        for i, b in enumerate(pieces):
            H, Q = D[b] @ self.bones[b][0], D[b].to_quaternion(); d = .42 * (hs[b] - lo) / max(hi - lo, .01); a = i * 2.4
            k = ramp(t, d, d + .42); r = 1 - k; want[b] = (H + Vector((wide * cos(a + 2 * k), wide * sin(a + 2 * k), .5 * r)) * r - (Q @ Vector((0, .05, 0))) * bump(t, d + .36, d + .44, d + .54), rz(turn * r).q @ rx(130 * r).q @ Q, max(.001, ramp(t, d - .02, d + .22)))
        return self.world(base, want)

def octagon(rx_, rz_, n=8, off=.5): return [(rx_ * sin(2 * pi * (i + off) / n), -rz_ * cos(2 * pi * (i + off) / n)) for i in range(n)]


DEEP, LILAC, PLUM = '#7a35c4', '#dcb4ff', '#4a2280'
m = Glass('amaranth', 'Amaranth', height=2.0, side='vit', about='A veiled dagger dancer. Steps through a slit in space, and is only seen when it is too late.')
# ---- bones
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('hips', (0, 0, 1.0), (0, 0, 1.15), 'root')
m.bone('chest', (0, 0, 1.15), (0, 0, 1.4), 'hips')
m.bone('head', (0, -.01, 1.46), (0, -.02, 1.7), 'chest')
m.bone('moon', (0, 0, 1.80), (0, 0, 2.05), 'head')
m.bones_lr('arm', (.15, 0, 1.38), (.40, .02, 1.32), 'chest')
m.bones_lr('fore', (.40, .02, 1.32), (.66, -.04, 1.32), 'arm')
m.bones_lr('dag', (.66, -.04, 1.32), (.66, -.04, 1.6), 'fore')
m.bones_lr('leg', (.085, 0, .96), (.10, -.03, .50), 'hips')
m.bones_lr('shin', (.10, -.03, .50), (.09, 0, .0), 'leg')
m.bone('skirt', (0, 0, 1.02), (0, 0, 1.1), 'hips')
for i in range(6):
    a = i * pi / 3; m.bone(f'pet{i}', (.10 * sin(a), -.10 * cos(a), 1.02), (.5 * sin(a), -.5 * cos(a), .82), 'skirt')
m.bone('veil1', (0, .14, 1.62), (0, .36, 1.25), 'head')
m.bone('veil2', (0, .36, 1.25), (0, .62, .80), 'veil1')
m.bone('arc', (0, 0, 1.25), (0, 0, 1.4), 'root', hidden=True)
m.bone('rift', (0, 0, 1.05), (0, 0, 1.4), None, hidden=True)

# ---- body: porcelain, waisted like an hourglass
m.tube([(0, 0, .93), (0, 0, 1.02), (0, 0, 1.14), (0, -.01, 1.30), (0, 0, 1.40), (0, 0, 1.47)], [(.10, .09), (.13, .11), (.075, .07), (.145, .11), (.13, .09), (.05, .05)], PORC, ['hips', 'chest', 'chest'], seg=8, shade=.16)
m.lathe('hips', (0, 0, 1.0), [(.15, 0), (.17, .03), (.13, .07)], GOLD, seg=8, metal=True)
m.gem('chest', (0, -.10, 1.12), (0, -.10, 1.42), .075, VIOLET, n=4, mid=.6, flat=.8, glow=2.5)
m.lathe('chest', (0, 0, 1.40), [(.16, -.02), (.17, .02), (.07, .07)], GOLD, seg=8, squash=.7, metal=True)
# ---- legs: porcelain thighs, shins that are long glass needles
m.tube([(.085, 0, .97), (.095, -.015, .72), (.10, -.03, .52)], [.085, .07, .05], PORC, 'leg_l', seg=6, mirror=True)
m.gem('shin_l', (.09, 0, 0), (.10, -.03, .58), .078, VIOLET, n=5, mid=.72, mirror=True, color2=LILAC)
m.ball('shin_l', (.10, -.035, .52), (.068, .068, .06), GOLD, seg=6, rings=4, mirror=True, metal=True)
# ---- the flower: six long petals of violet glass in gold
for i in range(6):
    a = i * 60; R = rz(a) * rx(-62)            # hangs down when 0; lifted outwards, front face up
    q = Pose(rz(a).q @ rx(64).q)
    m.pane(f'pet{i}', [(0, -.68), (.17, -.42), (.12, -.06), (-.12, -.06), (-.17, -.42)], (.0, 0, 1.03), rot=q, rim=.036, thick=.04, bulge=.03,
           glass=((VIOLET, 1.2), (DEEP, 0), (LILAC, 0), (PLUM if i % 2 else DEEP, 0), (LILAC, 0)), apex=(0, -.34))
# ---- head: a lamp under a hood, with the moon behind it
m.gem('head', (0, -.07, 1.46), (0, -.05, 1.76), .105, LILAC, n=6, mid=.55, glow=3.5)
COWL = ((1.90, .035, .05, .0), (1.80, .13, .13, .02), (1.66, .18, .17, .03), (1.50, .19, .17, .04), (1.38, .25, .19, .03))      # height, half width, half depth, y
m.cloth([[(x * sin(b), y - d * cos(b) * (1 if i else -1 * 0 + 1), z - (.03 if i == 4 and j % 2 else 0)) for j, b in enumerate((.85, 1.5, 2.3, 3.14, 3.98, 4.78, 5.43))] for i, (z, x, d, y) in enumerate(COWL)], lambda i, j: {'head': 1.0}, TEAM, th=.018)
m.pane('head', [(0, -.20), (.13, -.02), (.12, .06), (-.12, .06), (-.13, -.02)], (0, -.175, 1.56), rot=rx(6), rim=.022, thick=.03, bulge=.03, glass=((VIOLET, 0), (DEEP, 0), (LILAC, 0), (DEEP, 0), (VIOLET, 0)))      # the veil before the lamp
def moon(n=9):
    """A crescent with its horns up."""
    o, u = [], []
    for i in range(n): a = lerp(-2.35, 2.35, i / (n - 1)); o.append((.27 * sin(a), -.27 * cos(a))); u.append((.205 * sin(a * .95), .055 - .205 * cos(a * .95)))
    return o, u
o, u = moon(); n = len(o); v, f = [], []; MZ = 2.03
for (x, z), (x2, z2) in zip(o, u): v += [(x, -.04, MZ + z), (x2, -.04, MZ + z2), (x, .04, MZ + z), (x2, .04, MZ + z2)]
for i in range(n - 1): a, b = 4 * i, 4 * i + 4; f += [[a, b, b + 1, a + 1], [a + 2, a + 3, b + 3, b + 2], [a, a + 2, b + 2, b], [a + 1, b + 1, b + 3, a + 3]]
m.raw(v, f + [[0, 1, 3, 2], [4 * n - 4, 4 * n - 2, 4 * n - 1, 4 * n - 3]], 'moon', GOLD, metal=True, shade=.05)
m.gem('moon', (0, 0, 1.90), (0, 0, 2.10), .05, VIOLET, n=4, glow=2.5)
# ---- the veil down her back, cut like a swallow's tail, in the player's colour
ROWS = ((.17, .16, 1.64, 0), (.21, .24, 1.42, 0), (.27, .36, 1.17, .02), (.35, .50, .92, .05), (.44, .64, .72, .16))
m.cloth([[(w * x, y - .10 * x * x * (1 + i * .3) + (.035 if abs(x) == .5 else 0), z + (cut * (1 - abs(x)) if i < 4 else (.17, .0, -.12)[int(abs(x) * 2)])) for x in (-1, -.5, 0, .5, 1)] for i, (w, y, z, cut) in enumerate(ROWS)],
        lambda i, j: ({'head': .4, 'veil1': .6}, {'veil1': 1.0}, {'veil1': .5, 'veil2': .5}, {'veil2': 1.0}, {'veil2': 1.0})[i], TEAM, th=.018)
# ---- arms and the crescent daggers
m.tube([(.13, 0, 1.38), (.28, .012, 1.35), (.42, .02, 1.32)], [.06, .055, .045], PORC, 'arm_l', seg=6, mirror=True)
m.gem('fore_l', (.36, .025, 1.32), (.68, -.045, 1.32), .062, LILAC, n=5, mid=.4, mirror=True)
m.ball('dag_l', (.66, -.04, 1.32), (.055, .055, .065), GOLD, seg=6, rings=4, mirror=True, metal=True)
B = [(.0, .02), (.10, .10), (.17, .28), (.17, .47), (.08, .68), (.055, .48), (.03, .28), (-.045, .10)]
m.pane('dag_l', B[::1], (.66, -.04, 1.32), rim=.022, thick=.045, bulge=.01, glass=(('#cf9bff', 1.2),), frame=VIOLET, metal=False, apex=(.09, .36))
m.pane('dag_r', [(-x, z) for x, z in reversed(B)], (-.66, -.04, 1.32), rim=.022, thick=.045, bulge=.01, glass=(('#cf9bff', 1.2),), frame=VIOLET, metal=False, apex=(-.09, .36))
# ---- effects: the two sweeps of the pirouette, the slit in space
for s in (0, pi):
    g = [[(r * sin(s + a), -r * cos(s + a), 1.25 + .05 * (r - .9)) for r in (1.18 - .32 * k, 1.20)] for k, a in ((i / 8, -i * .26) for i in range(9))]
    v = [p for r in g for p in r]; m.raw(v, [x for i in range(8) for x in ([2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2], [2 * i + 2, 2 * i + 3, 2 * i + 1, 2 * i])], 'arc', VIOLET, glow=1.5)
m.gem('rift', (0, .0, .0), (0, .0, 2.15), .16, LILAC, n=4, mid=.5, flat=.35, glow=1.6)
for k in (1, -1):
    for z, L in ((.5, .3), (1.2, .42), (1.75, .24)): m.gem('rift', (.1 * k, 0, z), ((.1 + L) * k, 0, z + .16), .05, VIOLET, n=4, flat=.5, glow=1.6)

# ================= motion =================
LEGS = [dict(u='leg_l', l='shin_l', phase=0), dict(u='leg_r', l='shin_r', phase=.5)]
IL, IR, DL, DR = (.50, -.10, 1.70), (-.56, -.24, 1.20), ry(34), ry(-105) * rx(0)
FL, FR = (0, .01, 0), (.03, -.13, .40)              # stands on one point, the other foot at the knee
def turn(a, b, k): return Pose(a.q.slerp(b.q, k))
def hands(p, l, dl, r, dr, el=(.5, .6, -.5), frame='chest'):
    """Hands in the space of the chest's frame at rest, daggers turned in the model's space."""
    for s, k, h, d in (('_l', 1, l, dl), ('_r', -1, r, dr)):
        q = m.deltas(p, frame)[frame].to_quaternion(); m.reach(p, 'arm' + s, 'fore' + s, m.point(p, frame, h), q @ Vector((k * el[0], el[1], el[2])), last='dag' + s, last_pose=Pose(q @ d.q))
    return p
def feet(p, l, r, q=Quaternion()):
    m.reach(p, 'leg_l', 'shin_l', l, q @ Vector((.1, -1, 0))); m.reach(p, 'leg_r', 'shin_r', r, q @ Vector((-1, -.75, 0))); return p
def skirt(t, lift=0, rip=5, spin=0, n=1):
    p = {'skirt': rz(spin)}
    for i in range(6): a = i * pi / 3; q = lift + rip * wave(t, i / 6, n); p[f'pet{i}'] = rx(q * cos(a)) * ry(q * sin(a))
    return p
def veils(t, back=0, n=1, k=6): return {'veil1': rx(-back * .6 - k * .5 * wave(t, 0, n)) * ry(3 * wave(t, .1, n)), 'veil2': rx(-back * .7 - k * wave(t, -.2, n)) * ry(6 * wave(t, -.1, n))}
def idle(t):
    b, s = wave(t), wave(t, .25)
    p = merge(skirt(t, 4, 6), veils(t, 24), {'hips': move(.03 * b, 0, -.02 + .015 * wave(t, 0, 2)) * ry(4 * b), 'chest': ry(-9 * b - 3) * rz(10 + 5 * s), 'head': rz(-14 + 6 * wave(t, .1)) * ry(6 * b + 4), 'moon': ry(4 * wave(t, -.1))})
    hands(p, (IL[0], IL[1], IL[2] + .03 * b), turn(DL, ry(52), .5 + .5 * s), (IR[0], IR[1] + .04 * b, IR[2] + .05 * b), turn(DR, ry(-80), .5 + .5 * b))
    return feet(p, FL, (FR[0], FR[1], FR[2] + .05 * wave(t)))
T = .56
def walk(t):
    """Runs on her points like over broken glass, daggers trailing, the skirt whirling."""
    h = abs(sin(2 * pi * (t + .02)))
    p = merge(skirt(t, 14, 7, -360 * t, 1), veils(t, 34, 1, 8), {'hips': move(0, 0, -.09 + .05 * h) * rx(-15) * rz(9 * wave(t, .05)), 'chest': rx(-8) * rz(-20 * wave(t, .05)), 'head': rx(16) * rz(11 * wave(t, .05))})
    hands(p, (.52, .28, 1.24 + .05 * wave(t)), rx(75) * ry(48), (-.52, .28, 1.24 - .05 * wave(t)), rx(75) * ry(-48), el=(.6, .2, .4))
    return m.step(p, t, LEGS, .86, .26, duty=.45)
DL0, DR0 = ry(52), turn(DR, ry(-80), .5)       # as idle begins
def slash(t):
    """Coils up low, then a pirouette with both blades out."""
    c = bump(t, 0, .22, .36); s = ramp(t, .22, .34) * (1 - ramp(t, .66, .92)); sp = track(t, (0, 0), (.22, 50), (.66, -360 - 20), (.86, -360), (1, -360))
    if t >= .999: sp = 0
    i = idle(0); p = merge(blend(skirt(0, 4, 6), skirt(t, 36 * s - 8 * c, 6 * s, 0, 2), max(c, s)), blend(veils(0, 24), veils(t, 52 * s + 8 * c, 2, 6 * s), max(c, s)))
    ch = i['chest']; hd = i['head']; k = max(c, s)
    p['root'] = rz(sp) * move(0, -.22 * s, 0); p['hips'] = Pose(i['hips'].q, i['hips'].loc) * move(0, 0, -.20 * c + .04 * s) * rx(-10 * c - 4 * s)
    p['chest'] = Pose(ch.q) * rx(-14 * c + 4 * s) * rz(26 * c); p['head'] = Pose(hd.q) * rx(10 * c); p['moon'] = i['moon'] * ry(10 * s)
    l = track(t, (0, IL), (.22, (.12, -.36, 1.28)), (.34, (.66, -.06, 1.36)), (.66, (.66, -.02, 1.34)), (1, IL)); r = track(t, (0, IR), (.22, (-.16, -.40, 1.14)), (.34, (-.66, -.06, 1.26)), (.66, (-.66, -.02, 1.30)), (1, IR))
    hands(p, l, turn(turn(DL0, ry(-50) * rx(-20), c), ry(92), s), r, turn(turn(DR0, ry(50) * rx(-20), c), ry(-92), s))
    d = m.deltas(p, 'root')['root']
    feet(p, d @ Vector(FL).lerp(Vector((0, 0, 0)), k), d @ Vector(track(t, (0, FR), (.22, (-.14, .16, 0)), (.36, (.02, -.12, .46)), (.62, (.02, -.12, .46)), (.9, FR), (1, FR))), d.to_quaternion())
    if .28 < t < .74: p['arc'] = rz(0) * size(track(t, (.28, .5), (.38, 1), (.6, 1.06), (.74, .2)))
    return p
def fold(t):
    """Crosses her blades, cuts a slit in space, is drawn into it edge-on, and steps out where it opens again."""
    c = bump(t, 0, .24, .5); o = ramp(t, .5, .56) * (1 - ramp(t, .72, 1)); thin = track(t, (0, 1), (.26, 1), (.42, .02), (.54, .02), (.68, 1.12), (.8, 1), (1, 1)); i = idle(0)
    p = blend(i, {**i, **skirt(0, 30, 0), **veils(0, 40), 'chest': rx(-10), 'head': rx(-6), 'hips': move(0, 0, -.12)}, max(c, o * .7)); tall = 1 + .22 * (1 - thin) if thin < 1 else 1
    p['root'] = size(max(thin, .02), max(thin, .02), tall) * rz(track(t, (0, 0), (.26, 0), (.5, 200), (.8, 360), (1, 360)))
    hands(p, tuple(lerp(lerp(a, b, c), d, o) for a, b, d in zip(IL, (-.08, -.40, 1.42), (.60, -.02, 1.58))), turn(turn(DL0, ry(-40), c), ry(50), o), tuple(lerp(lerp(a, b, c), d, o) for a, b, d in zip(IR, (.08, -.44, 1.32), (-.60, -.02, 1.58))), turn(turn(DR0, ry(40), c), ry(-50), o))
    q = dict(p); del q['root']; feet(p, FL, FR) if thin >= .999 else feet(q, FL, FR)
    if thin < .999:
        for b in ('leg_l', 'leg_r', 'shin_l', 'shin_r'): p[b] = q[b]
    r = max(bump(t, .14, .34, .5), bump(t, .44, .56, .76))
    if r > .01: p['rift'] = size(.25 + .75 * r, .5, .2 + .8 * r)
    if t < .001 or t > .999: p['root'] = Pose()
    return p
PIECES = {'hips': ((0, -1, 0), .3, .2, .06, 10), 'head': ((1, 0, 0), .6, .9, .10, -50), 'moon': ((0, -1, 0), 1.0, 1.4, .06, 30), 'veil1': ((0, .9, .42), .7, .5, .10, 170),
          'leg_l': ((0, 1, 0), .6, .2, .02, 70), 'leg_r': ((0, 1, 0), .7, .2, .04, -40), 'shin_l': ((0, 1, 0), .7, .3, 0, 20), 'shin_r': ((0, 1, 0), .6, .3, .02, 110),
          'arm_l': ((0, 1, 0), .8, .8, .06, 30), 'arm_r': ((0, 1, 0), .9, .7, .04, -70), 'fore_l': ((0, 1, 0), 1.0, 1.0, .04, 80), 'fore_r': ((0, 1, 0), 1.0, .9, .03, 15), 'dag_l': ((0, -1, 0), 1.0, 1.8, .02, 140), 'dag_r': ((0, -1, 0), 1.0, 1.4, 0, -30)}
for i in range(6): a = i * pi / 3; PIECES[f'pet{i}'] = ((sin(a) * .42, -cos(a) * .42, .9), .9 + .3 * (i % 2), .5 + .5 * (i % 3), .02 * i, 25 * i)
def death(t):
    c = bump(t, 0, .12, 1); i = idle(0); base = merge(i, {'chest': rx(16 * ramp(t, 0, .1)), 'head': rx(18 * ramp(t, 0, .1))})
    return m.shatter(base, t * 1.4, PIECES, t0=.12)
def spawn(t): return m.gather(idle(0), t, {b: x for b, x in PIECES.items() if b != 'veil1'}, wide=.8) if t < .999 else idle(0)
m.clip('idle', 2.4, idle); m.clip('walk', T, walk, speed=.86 / (.45 * T)); m.clip('attack_a', .8, slash); m.clip('special', 1.0, fold); m.clip('death', 1.4, death); m.clip('spawn', 1.1, spawn)
m.attack('attack_a', 'Pirouette', 'melee', [.30, .44], 1.4, VIOLET, damage='glass', radius=1.2, bone='dag_l', at=(.75, -.04, 1.65))
m.attack('special', 'Step through space', 'leap', .5, 9, LILAC, damage='glass', bone='rift', at=(0, 0, 1.05), about='Gone at the hit, there again right after it.')
m.done()
