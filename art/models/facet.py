"""Facet: a mirror the size of a cat, with ears. Its lamp slides over the glass like an eye that wants to see everything."""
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


LAMP = YELLOW
MIR, MIR2, MIR3 = '#c3e2f6', '#7fb4dd', '#4a82bd'
BIG = 1.45         # built at .7 m; at that size nobody finds it among the others
m = Glass('facet', 'Facet', height=.7 * BIG, side='vit', about='A curious little mirror. It sees what hides, and shots that pass it bounce on.')
m.bone('root', (0, 0, 0), (0, 0, .1))
m.bone('body', (0, 0, .37), (0, 0, .5), 'root')
for i, (x, z) in enumerate(((.12, .30), (.0, .58), (-.12, .30))): m.bone(f'mir{i}', (x, 0, z), (x, 0, z + .08), 'body')
m.bones_lr('ear', (.17, .02, .57), (.25, .04, .74), 'body')
m.bone('eye', (0, -.07, .40), (0, -.13, .40), 'body')
m.bone('ring', (0, 0, .36), (0, 0, .42), 'root')
for i in range(3): a = i * 2 * pi / 3 + .5; m.bone(f'sh{i}', (.33 * sin(a), -.33 * cos(a), .30), (.33 * sin(a), -.33 * cos(a), .36), 'ring')
m.bone('tail1', (0, .08, .22), (0, .20, .13), 'body')
m.bone('tail2', (0, .20, .13), (0, .38, .09), 'tail1')
m.bone('star', (0, -.16, .40), (0, -.16, .5), 'body', hidden=True)
m.bone('ray', (0, -.14, .40), (0, -.6, .40), 'root', hidden=True)
# ---- the mirror: the table of a cut stone, in three pieces, thick gold round it
OUT = [(0, -.25), (.19, -.09), (.23, .11), (.11, .23), (-.11, .23), (-.23, .11), (-.19, -.09)]
PART = ['mir0', 'mir0', 'mir1', 'mir1', 'mir1', 'mir2', 'mir2']
m.pane(PART, OUT, (0, 0, .39), rim=.05, thick=.075, bulge=.012, back=.10, glass=((MIR3, 0), (MIR2, 0), (MIR, 0), (MIR2, 0), (MIR3, 0), (MIR, 0), (MIR2, 0)), apex=(0, .02), gm=True)
m.lathe('mir1', (0, .085, .42), [(.13, 0), (.10, .05)], TEAM, seg=7, rot=rx(-90))                                         # the seal on its back
m.gem('mir1', (0, .13, .42), (0, .20, .42), .05, LAMP, n=5, mid=.2, glow=2)
for x, w, b, y in ((-.115, .05, 'mir2', .43), (.115, .04, 'mir0', .30)):                                                                   # the light that slides over glass
    m.raw([(x - w / 2 - .03, -.050, y - .06), (x + w / 2 - .03, -.050, y - .06), (x + w / 2 + .03, -.050, y + .06), (x - w / 2 + .03, -.050, y + .06)], [[0, 1, 2, 3]], b, '#ffffff', shade=0)
# ---- ears, eye, shards, ribbon
m.pane('ear_l', [(-.05, -.02), (.055, .0), (.085, .20), (-.03, .11)], (.17, .02, .57), rim=.026, thick=.05, bulge=.012, glass=((MIR, 0), (MIR2, 0)), frame=TEAM, gm=True)
m.pane('ear_r', [(.05, -.02), (.03, .11), (-.085, .20), (-.055, .0)], (-.17, .02, .57), rim=.026, thick=.05, bulge=.012, glass=((MIR, 0), (MIR2, 0)), frame=TEAM, gm=True)
m.ball('eye', (0, -.085, .40), (.066, .040, .066), LAMP, seg=8, rings=4, glow=1.6)
m.lathe('eye', (0, -.050, .40), [(.105, 0), (.10, .018), (.07, .03)], LEAD, seg=8, rot=rx(90))
for i in range(3): a = i * 2 * pi / 3 + .5; c = Vector((.33 * sin(a), -.33 * cos(a), .30)); m.gem(f'sh{i}', c - Vector((0, 0, .075)), c + Vector((0, 0, .095)), .055, (MIR, MIR2, MIR)[i], n=4, mid=.45, metal=True)
m.cloth([[(-w, y, z), (w, y, z + .01)] for w, y, z in ((.035, .06, .235), (.06, .16, .165), (.075, .27, .11), (.085, .41, .075))], lambda i, j: ({'tail1': 1.0}, {'tail1': 1.0}, {'tail1': .3, 'tail2': .7}, {'tail2': 1.0})[i], TEAM, th=.012)
for i in range(8): a = i * pi / 4; r = .34 if i % 2 == 0 else .17; d = Vector((sin(a), 0, cos(a))); m.gem('star', Vector((0, -.16, .40)) - d * .03, Vector((0, -.16, .40)) + d * r, .034, '#fff3c0', n=4, mid=.2, flat=.6, glow=3)

m.gem('ray', (0, -.10, .40), (0, -1.15, .30), .075, '#fff3c0', n=4, mid=.2, glow=3)

# ================= motion =================
def look(x, z): return {'eye': move(.085 * x, .0, .085 * z)}
def hover(t, n=1, rip=1.0):
    return {'body': move(0, 0, .025 * wave(t, 0, n)), 'tail1': rx(10 * rip * wave(t, -.1, n)) * rz(8 * rip * wave(t, .1, n)), 'tail2': rx(16 * rip * wave(t, -.3, n)) * rz(16 * rip * wave(t, -.1, n)),
            **{f'sh{i}': move(0, 0, .04 * wave(t, i / 3, n)) for i in range(3)}}
def idle(t):
    """Looks about like a small bird: the lamp darts first, the mirror follows."""
    x = track(t, (0, 0), (.08, 0), (.14, 1), (.36, 1), (.42, -1), (.66, -1), (.72, 0), (1, 0)); y = track(t, (0, 0), (.12, 0), (.24, 1), (.40, 1), (.54, -1), (.70, -1), (.84, 0), (1, 0)); u = bump(t, .70, .80, .96); e = bump(t, .10, .16, .4) + bump(t, .40, .45, .7)
    return merge(hover(t), look(x, .35 * abs(x) + .5 * u), {'tail1': rx(-34), 'body': rx(30) * move(0, 0, .04) * rz(30 * y) * ry(12 * y), 'ear_l': ry(10 * e + 8 * max(x, 0)), 'ear_r': ry(-10 * e + 8 * min(x, 0)), 'ring': rz(360 * t)})
def walk(t):
    """Skims along like a flat stone, face to the sky, ears laid back, the ribbon streaming."""
    b = wave(t)
    return merge(hover(t, 1, 1.3), look(.5 * b, -.45), {'body': rx(52 + 5 * wave(t, .3)) * ry(10 * b) * move(.03 * wave(t, .25), 0, .03), 'ear_l': rx(22 + 8 * wave(t, .1)) * ry(16), 'ear_r': rx(22 - 8 * wave(t, .1)) * ry(-16), 'ring': rz(360 * t) * rx(-14), 'tail1': rx(-50), 'tail2': rx(-14)})
def flash(t):
    c, s = bump(t, 0, .30, .42), bump(t, .36, .46, .95)
    p = merge(blend(idle(0), idle(0), 0), {'body': move(0, .10 * c - .10 * s, .04 * c) * rx(16 * c - 30 * s), 'eye': move(0, 0, 0) * size(1 - .45 * c + .7 * s), 'ear_l': rx(-26 * c + 36 * s) * ry(16 * s), 'ear_r': rx(-26 * c + 36 * s) * ry(-16 * s), 'ring': rz(360 * ramp(t, .1, .9)) * size(1 - .35 * c + .15 * s), 'tail1': rx(-14 * c + 24 * s), 'tail2': rx(-20 * c + 10 * s)})
    if .36 < t < .72: g = bump(t, .36, .47, .72); p['star'] = ry(100 * t) * size(g); p['ray'] = size(g + .01, ramp(t, .36, .47) + .01, g + .01) * move(0, -.55 * ramp(t, .50, .72), .06)
    return p
def reveal(t):
    """Two quick turns on the spot, then a great glint that shows whoever hides."""
    k = ramp(t, .05, .50); o = bump(t, .48, .60, .98); c = bump(t, 0, .2, .5)
    p = merge(idle(0), {'body': rz(720 * k) * move(0, 0, -.05 * c + .14 * bump(t, .3, .56, 1)) * rx(14 * o), 'ear_l': ry(26 * o) * rx(-10 * c), 'ear_r': ry(-26 * o) * rx(-10 * c), 'ring': rz(-720 * k) * size(1 + .5 * o), 'eye': size(1 + .5 * o), 'tail1': rx(-16 * c), 'tail2': rx(-24 * c)})
    if .46 < t < .96: p['star'] = ry(140 * t) * size(bump(t, .46, .58, .96) * 1.5)
    return p
PIECES = {'mir0': ((0, -1, 0), .35, 1.0, 0, 20), 'mir1': ((0, -1, 0), .15, 1.7, .03, -30), 'mir2': ((0, -1, 0), .4, .9, .02, 70), 'ear_l': ((0, -1, 0), .45, 1.4, 0, 50), 'ear_r': ((0, -1, 0), .5, 1.6, .02, -100), 'eye': ((0, -1, 0), .5, 1.2, .04, 0),
          'sh0': ((1, 0, 0), .5, .4, 0, 30), 'sh1': ((1, 0, 0), .6, .6, .03, 100), 'sh2': ((1, 0, 0), .5, .5, .05, 200), 'tail1': ((0, .3, 1), .2, .3, .1, 25)}
def death(t):
    s = t * 1.0; q = ramp(t, 0, .12) * (1 - ramp(t, .10, .2)); return m.shatter(merge(idle(0), {'body': ry(8 * wave(t, 0, 14)) * size(1 + .08 * q)} if t < .12 else {}), s, PIECES, t0=.12)
def spawn(t): return m.gather(idle(0), t, PIECES, wide=.45) if t < .999 else idle(0)
small = m.bones, m.v
m.bones = {b: (h * BIG, e * BIG, p) for b, (h, e, p) in m.bones.items()}; m.v = [v * BIG for v in m.v]; large = m.bones, m.v
def grown(fn):
    def pose(t):
        m.bones, m.v = small
        try: return {b: Pose(p.q, p.loc * BIG, p.s) for b, p in fn(t).items()}
        finally: m.bones, m.v = large
    return pose
idle, walk, flash, reveal, death, spawn = map(grown, (idle, walk, flash, reveal, death, spawn))
EYE = (0, -.16 * BIG, .40 * BIG)
m.clip('idle', 2.8, idle); m.clip('walk', .7, walk, speed=4.2); m.clip('attack_a', .7, flash); m.clip('special', 1.0, reveal); m.clip('death', 1.0, death); m.clip('spawn', .8, spawn)
m.attack('attack_a', 'Glint', 'beam', .32, 5, '#fff3c0', damage='light', bone='eye', at=EYE)
m.attack('special', 'Reveal', 'self', .58, 9, '#fff3c0', damage='light', radius=9, bone='star', at=EYE, about='A glint that shows hidden things.')
m.done()
