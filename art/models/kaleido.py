"""Kaleido: a kaleidoscope that balances on its point like a spinning top, in a ring with three tall mirrors: a conjurer."""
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


m = Glass('kaleido', 'Kaleido', height=2.4, side='vit', about='A spinning top of a conjurer: whatever its three mirrors catch walks out of them twice.')
m.bone('root', (0, 0, 0), (0, 0, .2))
m.bone('body', (0, 0, .95), (0, 0, 1.3), 'root')                    # tips the tube
m.bone('barrel', (0, 0, 1.0), (0, 0, 1.5), 'body')                  # turns round its own axis
m.bone('cup', (0, 0, .75), (0, 0, .2), 'body')
m.bone('rim', (0, 0, 1.72), (0, 0, 1.85), 'body')
m.bone('star', (0, 0, 1.80), (0, 0, 1.95), 'rim')
m.bone('halo', (0, 0, 1.12), (0, 0, 1.3), 'root')                   # carries the mirrors round
for i in range(3): a = i * 2 * pi / 3; m.bone(f'mir{i}', (.98 * sin(a), -.98 * cos(a), 1.12), (.98 * sin(a), -.98 * cos(a), 1.6), 'halo')
for i in range(3): a = i * 2 * pi / 3; m.bone(f'gho{i}', (.98 * sin(a), -.98 * cos(a), 1.0), (.98 * sin(a), -.98 * cos(a), 1.5), None, hidden=True)
m.bone('ray', (0, 0, 1.95), (0, 0, 2.2), 'rim', hidden=True)

def ringp(r, z, n, off=0): return [Vector((r * sin(2 * pi * (i + off) / n), -r * cos(2 * pi * (i + off) / n), z)) for i in range(n)]
# ---- the tube: porcelain with six windows, gold hoops
N = 6
m.lathe('barrel', (0, 0, 0), [(.33, .80), (.44, 1.70)], PORC, seg=N, shade=.10)
lo, hi = ringp(1, 0, N, .25 + .25), None
for i in range(N):
    a0, a1 = 2 * pi * i / N, 2 * pi * (i + 1) / N; c = lambda r, a, z: Vector((r * cos(a), r * sin(a), z))
    A, B = c(.345, a0, .92), c(.345, a1, .92); C, D = c(.435, a1, 1.60), c(.435, a0, 1.60); w = .17
    m.raw([A.lerp(B, w), A.lerp(B, 1 - w), D.lerp(C, 1 - w), D.lerp(C, w)], [[0, 1, 2, 3]], 'barrel', (RED, YELLOW, BLUE)[i % 3], glow=1.3)
m.lathe('barrel', (0, 0, 0), [(.40, 1.14), (.45, 1.18), (.46, 1.29), (.42, 1.33)], TEAM, seg=12)
m.lathe('cup', (0, 0, 0), [(.035, .10), (.09, .24), (.07, .30), (.20, .46), (.37, .74), (.38, .86), (.33, .88)], GOLD, seg=10, metal=True)
m.lathe('cup', (0, 0, 0), [(.292, .60), (.33, .62), (.41, .74), (.385, .78)], PORC, seg=10)
m.lathe('rim', (0, 0, 0), [(.40, 1.66), (.56, 1.76), (.60, 1.86), (.54, 1.92), (.47, 1.82)], GOLD, seg=12, metal=True)
# ---- what one sees in it: a star that never looks the same twice
z = 1.86; I, S, Q = ringp(.21, z + .05, 6, .5), ringp(.52, z, 6), ringp(.52, z, 6, .5); top = Vector((0, 0, z + .09))
m.lathe('star', (0, 0, 0), [(.54, z - .06), (.53, z - .035), (.10, z + .05)], LEAD, seg=12)
def lead(pts, k=.86):                                     # a pane, a little smaller than its place: the lead shows round it
    c = sum(pts, Vector()) / len(pts); return [c + (p - c) * k + Vector((0, 0, .012)) for p in pts]
for i in range(6):
    j = (i + 1) % 6; h = (i - 1) % 6
    m.raw(lead([top, I[h], S[i], I[i]], .88), [[0, 1, 2], [0, 2, 3]], 'star', (RED, YELLOW, BLUE)[i % 3], glow=1.3)
    m.raw(lead([I[i], S[i], Q[i], S[j]], .84), [[0, 1, 2], [0, 2, 3]], 'star', (GREEN, VIOLET, ORANGE)[i % 3])
m.gem('star', (0, 0, z + .04), (0, 0, z + .24), .085, '#fff6e0', n=6, mid=.4, glow=2)
# ---- the ring and its three mirrors, pointed like church windows
n = 18; v, f = [], []
for i in range(n):
    a = 2 * pi * i / n
    for r, h in ((.76, 1.12), (.80, 1.165), (.84, 1.12), (.80, 1.075)): v.append((r * sin(a), -r * cos(a), h))
f = [[4 * i + j, 4 * i + (j + 1) % 4, 4 * ((i + 1) % n) + (j + 1) % 4, 4 * ((i + 1) % n) + j] for i in range(n) for j in range(4)]
m.raw(v, [list(reversed(x)) for x in f], 'halo', GOLD, metal=True)
W = [(0, -.66), (.27, -.42), (.33, .30), (0, .80), (-.33, .30), (-.27, -.42)]
for i in range(3):
    a = i * 120; at = Vector((.98 * sin(math.radians(a)), -.98 * cos(math.radians(a)), 1.12)); q = Pose(rz(a).q @ rx(-14).q); X = lambda x, y, zz: at + q.q @ Vector((x, y, zz))
    m.pane(f'mir{i}', W, at, rot=q, rim=.075, thick=.09, bulge=.03, glass=((MIR3, 0), (MIR2, 0), (MIR, 0), (MIR2, 0), (MIR, 0), (MIR3, 0)), frame=TEAM, apex=(0, .05), gm=True,
           inner=(('#ffd0c8', 0), ('#ffeeb0', 0), (MIR, 0), ('#c9f5d8', 0), ('#d3e2ff', 0), ('#ead0ff', 0)))
    for x, w, s in ((-.09, .09, 1), (.05, .04, 1)):
        for y in (-.082, .082):
            c = [X(x - w / 2 - .06, y, -.18), X(x + w / 2 - .06, y, -.18), X(x + w / 2 + .06, y, .26), X(x - w / 2 + .06, y, .26)]; m.raw(c, [[0, 1, 2, 3] if y < 0 else [3, 2, 1, 0]], f'mir{i}', '#ffffff', shade=0)
    m.gem(f'mir{i}', X(0, 0, .74), X(0, 0, 1.02), .085, GOLD, n=5, mid=.35, metal=True); m.gem(f'mir{i}', X(0, 0, -.60), X(0, 0, -.84), .07, GOLD, n=5, mid=.35, metal=True)
    # ghosts: a pale fighter of light, whoever it may be
    g = Vector((.98 * sin(math.radians(a)), -.98 * cos(math.radians(a)), 0)); col = '#9cc4ff'
    m.gem(f'gho{i}', g + Vector((0, 0, .35)), g + Vector((0, 0, 1.35)), .20, col, n=5, mid=.72, glow=.8); m.gem(f'gho{i}', g + Vector((0, 0, 1.36)), g + Vector((0, 0, 1.72)), .12, col, n=5, glow=.8)
    for k in (1, -1): m.gem(f'gho{i}', g + Vector((.18 * k, 0, 1.25)), g + Vector((.46 * k, 0, .85)), .07, col, n=4, glow=.8)
for i in range(6): a = i * pi / 3; d = Vector((sin(a), -cos(a), 0)); m.gem('ray', Vector((0, 0, 1.98)) + d * .05, Vector((0, 0, 2.15)) + d * .75, .07, '#fff6e0', n=4, mid=.3, glow=2)

# ================= motion =================
TIP = 34
def rest(t, n=1):
    return {'body': move(0, 0, .04 * wave(t, 0, n)), **{f'mir{i}': move(0, 0, .05 * wave(t, i / 3, n)) for i in range(3)}}
def idle(t):
    s = wave(t)
    return merge(rest(t), {'body': rx(-TIP + 4 * wave(t, .1)) * ry(7 * s), 'barrel': rz(360 * t), 'star': rz(-360 * t), 'cup': rz(0), 'halo': rz(60 + 16 * wave(t, .1))})
def walk(t):
    """Leans into it like a top that runs away, its mirrors swinging behind."""
    s = wave(t); p = merge(rest(t), {'root': ry(5 * s) * rx(-7), 'body': rx(-TIP - 4) * rz(0) * move(0, -.05, .04), 'barrel': rz(720 * t), 'star': rz(-360 * t), 'halo': rz(60 + 12 * wave(t, -.12)) * rx(-4 + 4 * wave(t, .2)) * ry(-6 * s)})
    for i in range(3): a = i * 2 * pi / 3; p[f'mir{i}'] = p[f'mir{i}'] * rx(-6 * cos(a)) * ry(-6 * sin(a))
    return p
def shoot(t):
    """Draws itself together, the mirrors close in, and a ray of every colour comes out."""
    c, s = bump(t, 0, .36, .48), bump(t, .42, .52, .96); i = idle(0)
    p = merge(i, {'body': rx(20 * c - 40 * s) * move(0, .22 * c - .02 * s, .06 * c), 'barrel': rz(360 * ramp(t, .05, .95)), 'star': rz(-360 * ramp(t, 0, .9)) * size(1 - .2 * c + .15 * s), 'halo': rz(120 * ramp(t, .0, .44) + 240 * ramp(t, .60, 1)) * size(1 - .14 * c + .16 * s), 'rim': size(1 + .08 * s)})
    if .42 < t < .8: p['ray'] = rz(200 * t) * size(bump(t, .42, .52, .8))
    return p
def conjure(t):
    """The trick: the tube stands up, the mirrors whirl round, and out of each steps a false one."""
    c, o = bump(t, 0, .22, .4), ramp(t, .30, .44) * (1 - ramp(t, .78, 1)); i = idle(0); p = merge(i, {'body': rx(TIP * max(c, o)) * move(0, 0, -.12 * c + .20 * o), 'barrel': rz(720 * ramp(t, .1, .9)), 'star': rz(-360 * ramp(t, .1, .9)) * size(1 + .2 * o), 'halo': rz(360 * ramp(t, .06, .56)) * size(1 - .12 * c + .10 * o)})
    for k in range(3): a = k * 2 * pi / 3; p[f'mir{k}'] = p[f'mir{k}'] * rx(-14 * o * cos(a)) * ry(-14 * o * sin(a)) * move(0, 0, .10 * o)
    if .40 < t < .97:
        g = (t - .40) / .57
        for k in range(3): a = k * 2 * pi / 3 + math.radians(-60); r = lerp(-.1, .85, smooth(g)); p[f'gho{k}'] = rz(-60) * size(track(g, (0, .15), (.35, 1.1), (.75, 1), (1, .02)), None, None); h = m.bones[f'gho{k}'][0]; w = Vector((sin(a), -cos(a), 0)); p[f'gho{k}'].loc = Vector((w.x * (.98 + r) - h.x, w.y * (.98 + r) - h.y, 0))
    if .36 < t < .8: p['ray'] = rz(200 * t) * size(bump(t, .36, .48, .8) * .8)
    return p
PIECES = {'barrel': ((1, 0, 0), .2, .3, .10, 60), 'cup': ((1, 0, 0), .5, .2, .02, -30), 'rim': ((0, 0, 1), .7, .8, .06, 20), 'halo': ((0, 0, 1), 0, .0, .04, 10)}
for i in range(3): a = i * 2 * pi / 3; PIECES[f'mir{i}'] = ((sin(a), -cos(a), .25), .45 + .15 * i, .6 + .3 * i, .03 * i, 40 * i - 30)
def death(t):
    w = ramp(t, 0, .14); return m.shatter(merge(idle(0), {'body': ry(14 * w) * rx(-10 * w), 'halo': ry(8 * w)}), t * 1.5, PIECES, t0=.18)
def spawn(t): return m.gather(idle(0), t, PIECES, wide=1.0, turn=260) if t < .999 else idle(0)
m.clip('idle', 3.0, idle); m.clip('walk', 1.2, walk, speed=2.2); m.clip('attack_a', 1.0, shoot); m.clip('special', 1.6, conjure); m.clip('death', 1.5, death); m.clip('spawn', 1.2, spawn)
m.attack('attack_a', 'Prism ray', 'beam', .5, 8, '#fff6e0', damage='light', bone='star', at=(0, 0, 2.05))
m.attack('special', 'False images', 'self', .75, 9, '#cfe6ff', damage='light', radius=1.8, bone='body', at=(0, 0, 1.3), about='Three false ones step out of the mirrors.')
m.done()
