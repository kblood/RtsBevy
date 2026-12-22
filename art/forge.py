"""Creature forge: low-poly, skinned, animated creatures written in Python and built by headless Blender.

Run:  C:/Tools/Blender/blender.exe -b --factory-startup --python art/models/<id>.py -- [options]
  (no option)        build, export the GLB and the JSON, draw the sheet art/previews/<id>/sheet.png
  --clips a,b        draw only these clips on the sheet, with twice the frames (quick look)
  --view front|side|three|back   side seen in the clip rows (default three); --elev 52 looks from the game's camera
  --nosheet          only build and export

Space: Blender's. Z up, the creature faces -Y, its LEFT side is +X, feet on z = 0, 1 unit = 1 m.

A model file:
    import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
    from forge import *
    m = Model('moldling', 'Moldling', height=0.9, side='rig')
    m.bone('root', (0,0,0), (0,0,.2))                      # name, head, tail, parent
    m.bone('hips', (0,0,.3), (0,0,.45), 'root')
    m.ball('hips', (0,0,.4), (.2,.18,.2), '#6b4a3a')       # a shape follows ONE bone ...
    m.tube([(0,0,.4),(0,0,.7)], [.2,.15], '#6b4a3a', ['hips','chest'])   # ... or blends along several
    m.clip('idle', 2.0, lambda t: {'chest': rx(3*wave(t))})
    m.done()

Poses: a pose is a dict bone -> Pose. rx/ry/rz(degrees) turn around the MODEL's axes, at the bone's head, within the
parent's moved frame, whatever way the bone points:
    rx(+a): the top of an upright part tips BACK (+Y), a hanging arm or leg swings FORWARD (-Y); rx(-a) the reverse
    ry(+a): the top leans to +X (creature's left);   rz(+a): turns left, counter-clockwise seen from above
Combine with *, right one first:  rx(20)*rz(10).  move(x,y,z) shifts, size(s) or size(x,y,z) scales:  rx(20)*move(0,0,.1)
"""
import bpy, sys, os, math, json, time, random
from mathutils import Vector, Matrix, Quaternion, noise

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
CLIPS = ['idle', 'walk', 'attack_a', 'attack_b', 'special', 'death', 'work', 'set_idle', 'set_attack', 'spawn', 'build']
TEAM = 'TEAM'      # as a colour: the player's colour. Drawn pale in the file (material `team`), coloured by the game
LOOPS = {'idle', 'walk', 'work', 'set_idle'}
KINDS = {'melee', 'projectile', 'cone', 'area', 'beam', 'self', 'leap'}
FPS = 30
pi, sin, cos = math.pi, math.sin, math.cos


# ---------- small maths ----------
def wave(t, phase=0.0, n=1): return sin(2 * pi * (n * t + phase))
def lerp(a, b, k): return a + (b - a) * k
def clamp(x, a=0.0, b=1.0): return max(a, min(b, x))
def smooth(x): x = clamp(x); return x * x * (3 - 2 * x)
def ramp(t, a, b): return smooth((t - a) / (b - a))                 # 0 before a, 1 after b
def bump(t, a, peak, b): return ramp(t, a, peak) * (1 - ramp(t, peak, b))   # 0 -> 1 at peak -> 0
def track(t, *keys):
    """track(t, (0,0), (.3,-40), (.45,70), (1,0)): eased values between keys (time 0..1, number or tuple)."""
    if t <= keys[0][0]: return keys[0][1]
    for (t0, v0), (t1, v1) in zip(keys, keys[1:]):
        if t <= t1:
            k = smooth((t - t0) / max(t1 - t0, 1e-6))
            return tuple(lerp(a, b, k) for a, b in zip(v0, v1)) if isinstance(v0, (tuple, list)) else lerp(v0, v1, k)
    return keys[-1][1]


class Pose:
    __slots__ = ('q', 'loc', 's')
    def __init__(self, q=None, loc=None, s=None):
        self.q, self.loc, self.s = q or Quaternion(), Vector(loc or (0, 0, 0)), Vector(s or (1, 1, 1))
    def __mul__(self, o):
        return Pose(self.q @ o.q, self.loc + o.loc, (self.s.x * o.s.x, self.s.y * o.s.y, self.s.z * o.s.z))


def rx(a): return Pose(Quaternion((1, 0, 0), math.radians(-a)))
def ry(a): return Pose(Quaternion((0, 1, 0), math.radians(a)))
def rz(a): return Pose(Quaternion((0, 0, 1), math.radians(a)))
def move(x=0, y=0, z=0): return Pose(loc=(x, y, z))
def size(x, y=None, z=None): return Pose(s=(max(x, .001), max(x if y is None else y, .001), max(x if z is None else z, .001)))
def merge(*poses):
    """Joins pose dicts; where two move the same bone, both are applied."""
    out = {}
    for p in poses:
        for b, v in p.items(): out[b] = out[b] * v if b in out else v
    return out
def blend(a, b, k):
    out = {}
    for n in set(a) | set(b):
        p, q = a.get(n, Pose()), b.get(n, Pose())
        out[n] = Pose(p.q.slerp(q.q, k), p.loc.lerp(q.loc, k), p.s.lerp(q.s, k))
    return out


def rgb(c, shade=1.0):
    if c == TEAM: c = '#ffffff'
    if isinstance(c, str):
        c = c.lstrip('#'); c = tuple(int(c[i:i + 2], 16) / 255 for i in (0, 2, 4))
    return tuple(clamp(((x + .055) / 1.055) ** 2.4 if x > .04045 else x / 12.92) * shade for x in c)   # linear


class Model:
    def __init__(self, id, name, height, side, seed=1, body='', about=''):
        self.id, self.name, self.height, self.side, self.about = id, name, height, side, about
        self.bones, self.order = {}, []
        self.v, self.f, self.w, self.c, self.fm = [], [], [], [], []
        self.mats, self.clips, self.attacks, self.info, self.hidden = ['body'], {}, {}, {}, set()
        self.glows = {}
        self.rng = random.Random(seed)

    # ---------- skeleton ----------
    def bone(self, name, head, tail, parent=None, hidden=False):
        """hidden=True: scaled to nothing unless a pose gives it size(..). For effects, trails and props."""
        assert parent is None or parent in self.bones, f'{name}: no parent {parent}'
        self.bones[name] = (Vector(head), Vector(tail), parent); self.order.append(name)
        if hidden: self.hidden.add(name)
        return name

    def bones_lr(self, name, head, tail, parent=None, hidden=False):
        """name_l on +X and name_r mirrored. The parent may be a plain bone or a pair's plain name."""
        for s, k in (('_l', 1), ('_r', -1)):
            p = parent if parent in self.bones or parent is None else parent + s
            self.bone(name + s, (head[0] * k, head[1], head[2]), (tail[0] * k, tail[1], tail[2]), p, hidden)

    # ---------- mesh ----------
    def _mat(self, metal, glow, color):
        if glow:
            key = f'glow_{color.lstrip("#") if isinstance(color, str) else len(self.glows)}_{glow}'
            self.glows[key] = (rgb(color), glow)
        else: key = 'team' if color == TEAM else 'metal' if metal else 'body'
        if key not in self.mats: self.mats.append(key)
        return self.mats.index(key)

    def raw(self, verts, faces, weights, color, metal=False, glow=0, mirror=False, jitter=0, color2=None, shade=.12):
        """weights: a bone name, or one {bone: weight} for each vertex. color2 fades in towards the top.
        mirror: also makes the copy on -X (bones _l become _r). glow: strength of the light (1..6), 0 is none."""
        if isinstance(weights, str): weights = [{weights: 1.0}] * len(verts)
        for w in weights:
            for b in w: assert b in self.bones, f'no bone {b}'
        mi = self._mat(metal, glow, color)
        verts = [Vector(v) for v in verts]
        if jitter:
            verts = [v + noise.noise_vector(v * (2.2 / max(jitter * 8, .08)) + Vector((self.rng.random() * .001, 7, 3))) * jitter for v in verts]
        c1, c2 = rgb(color), rgb(color2 or color)
        z0, z1 = min(v.z for v in verts), max(v.z for v in verts)
        for k in ((1, -1) if mirror else (1,)):
            n = len(self.v)
            for v, w in zip(verts, weights):
                self.v.append(Vector((v.x * k, v.y, v.z)))
                self.w.append({(b[:-2] + ('_r' if b[-2:] == '_l' else '_l') if k < 0 and b[-2:] in ('_l', '_r') else b): x for b, x in w.items()})
                h = (v.z - z0) / max(z1 - z0, 1e-6)
                lit = 1 if glow else (1 - shade) + 2 * shade * h      # a little darker below: cheap baked shade
                self.c.append(tuple(clamp(lerp(a, b, h) * lit) for a, b in zip(c1, c2)))
            for f in faces:
                self.f.append([n + i for i in (f if k > 0 else reversed(f))]); self.fm.append(mi)

    def ball(self, bone, at, r, color, seg=10, rings=7, rot=None, **kw):
        """Ellipsoid. r: number or (x,y,z). rot: a Pose, for example rx(30)."""
        r = Vector((r, r, r)) if isinstance(r, (int, float)) else Vector(r)
        q = rot.q if rot else Quaternion(); at = Vector(at)
        v = [Vector((0, 0, -1))]
        for i in range(1, rings):
            a = pi * i / rings
            v += [Vector((sin(a) * cos(2 * pi * j / seg), sin(a) * sin(2 * pi * j / seg), -cos(a))) for j in range(seg)]
        v.append(Vector((0, 0, 1)))
        self.raw([at + q @ Vector((p.x * r.x, p.y * r.y, p.z * r.z)) for p in v], _skin(rings - 1, seg), bone, color, **kw)

    def tube(self, path, radii, color, bones, seg=8, flat=1.0, cap=True, up=None, blendness=.5, **kw):
        """Tube along points, radii: number, list, or list of (side, depth). bones: one name, or a list spread evenly
        along the path. flat squeezes the depth. For limbs, necks, tails, horns, robes and cloaks."""
        path = [Vector(p) for p in path]; n = len(path)
        radii = [radii] * n if isinstance(radii, (int, float)) else list(radii)
        assert len(radii) == n, f'{n} points but {len(radii)} radii'
        bones = [bones] if isinstance(bones, str) else list(bones)
        ln = [0.0]
        for a, b in zip(path, path[1:]): ln.append(ln[-1] + (b - a).length)
        verts, weights = [], []
        ref = Vector(up) if up else None
        prev = None
        for i, p in enumerate(path):
            d = (path[min(i + 1, n - 1)] - path[max(i - 1, 0)]).normalized()
            if prev is None:
                a = ref or (Vector((1, 0, 0)) if abs(d.x) < .9 else Vector((0, 1, 0)))
                side = (a - d * a.dot(d)).normalized()
            else: side = (prev - d * prev.dot(d)).normalized()
            prev = side; depth = d.cross(side)
            r = radii[i]; rs, rd = r if isinstance(r, (tuple, list)) else (r, r * flat)
            w = _along(bones, ln[i] / max(ln[-1], 1e-6), blendness)
            if i == 0 and cap: verts.append(p); weights.append(w)
            for j in range(seg):
                a = 2 * pi * j / seg
                verts.append(p + side * cos(a) * rs + depth * sin(a) * rd); weights.append(w)
            if i == n - 1 and cap: verts.append(p); weights.append(w)
        faces = _skin(n, seg) if cap else [[i * seg + j, i * seg + (j + 1) % seg, (i + 1) * seg + (j + 1) % seg, (i + 1) * seg + j]
                                           for i in range(n - 1) for j in range(seg)]
        self.raw(verts, faces, weights, color, **kw)

    def lathe(self, bone, at, profile, color, seg=12, rot=None, squash=1.0, **kw):
        """Profile of (radius, height) from low to high, turned around the up axis: hats, bells, helmets, caps, shields."""
        q = rot.q if rot else Quaternion(); at = Vector(at)
        v = [at + q @ Vector((0, 0, profile[0][1]))]
        for r, h in profile: v += [at + q @ Vector((r * cos(2 * pi * j / seg), r * sin(2 * pi * j / seg) * squash, h)) for j in range(seg)]
        v.append(at + q @ Vector((0, 0, profile[-1][1])))
        self.raw(v, _skin(len(profile), seg), bone, color, **kw)

    def box(self, bone, at, size3, color, rot=None, bevel=.18, taper=1.0, **kw):
        """Box with cut edges; size3 is the full size; taper scales the top."""
        q = rot.q if rot else Quaternion(); at = Vector(at); hx, hy, hz = (s / 2 for s in size3)
        b = min(hx, hy, hz) * bevel; v = []
        for z, k, ins in ((-hz, 1, b), (-hz + b, 1, 0), (hz - b, taper, 0), (hz, taper, b)):
            x, y, c = hx * k - ins, hy * k - ins, b
            v += [Vector(p) for p in ((x - c, -y, z), (x, -y + c, z), (x, y - c, z), (x - c, y, z), (-x + c, y, z), (-x, y - c, z), (-x, -y + c, z), (-x + c, -y, z))]
        v = [Vector((0, 0, -hz))] + v + [Vector((0, 0, hz))]
        self.raw([at + q @ p for p in v], _skin(4, 8), bone, color, **kw)

    def spike(self, bone, base, tip, r, color, seg=6, **kw):
        """Cone from base to tip: claws, teeth, thorns, beaks."""
        a, b = Vector(base), Vector(tip)
        self.tube([a, a.lerp(b, .55), b], [r, r * .62, r * .04], color, bone, seg=seg, **kw)

    def plate(self, bone, outline, thick, color, at=(0, 0, 0), rot=None, bones=None, **kw):
        """Flat shape from an outline of (x, z) points, standing in the XZ plane, thick in Y: blades, wings, leaves, flags.
        Outline counter-clockwise seen from the front (-Y). bones: a function (x, z) -> {bone: weight} for soft wings."""
        q = rot.q if rot else Quaternion(); at = Vector(at); n = len(outline)
        cx, cz = sum(p[0] for p in outline) / n, sum(p[1] for p in outline) / n
        pts = [(cx, cz)] + list(outline)
        v = [Vector((x, -thick / 2 if i == 0 else -thick / 6, z)) for i, (x, z) in enumerate(pts)] + \
            [Vector((x, thick / 2 if i == 0 else thick / 6, z)) for i, (x, z) in enumerate(pts)]
        m = n + 1; f = []
        for i in range(1, m):
            j = i % n + 1
            f += [[0, i, j], [m, m + j, m + i], [i, m + i, m + j, j]]
        w = [bones(x, z) for x, z in pts] * 2 if bones else bone
        self.raw([at + q @ p for p in v], f, w, color, **kw)

    # ---------- poses ----------
    def deltas(self, pose, upto=None):
        """Moved frames of all bones (or of `upto` and its parents): D @ rest point = posed point."""
        out = {}
        for b in self.order:
            h, _, par = self.bones[b]; p = pose.get(b)
            if p is None: p = Pose(s=(.001,) * 3) if b in self.hidden else Pose()
            loc = Matrix.Translation(h + p.loc) @ p.q.to_matrix().to_4x4() @ Matrix.Diagonal((*p.s, 1)) @ Matrix.Translation(-h)
            out[b] = (out[par] @ loc) if par else loc
            if b == upto: break
        return out

    def point(self, pose, bone, rest):
        """Where a rest point that follows `bone` is in this pose."""
        return self.deltas(pose, bone)[bone] @ Vector(rest)

    def reach(self, pose, upper, lower, target, bend=(0, -1, 0), end=None, last=None, last_pose=None):
        """Two-bone limb: adds rotations of upper and lower to `pose` so that the lower bone's tail gets to `target`
        (model space). bend: where the knee or elbow points. Set the parents' poses BEFORE calling. last: the foot or
        hand, kept level (or turned by last_pose) in model space."""
        par = self.bones[upper][2]
        d = self.deltas(pose, par)[par] if par else Matrix()
        hu, hl, e = self.bones[upper][0], self.bones[lower][0], Vector(end or self.bones[lower][1])
        t = d.inverted() @ Vector(target); a, b = (hl - hu).length, (e - hl).length
        v = t - hu; L = clamp(v.length, abs(a - b) + 1e-3, (a + b) * .9995); u = v.normalized()
        pole = d.to_3x3().inverted() @ Vector(bend); pole = pole - u * pole.dot(u)
        pole = pole.normalized() if pole.length > 1e-5 else Vector((1, 0, 0))
        x = (a * a - b * b + L * L) / (2 * L); knee = hu + u * x + pole * math.sqrt(max(a * a - x * x, 0))
        qu = (hl - hu).rotation_difference(knee - hu)
        ql = (e - hl).rotation_difference(qu.inverted() @ (hu + u * L - knee))
        pose[upper], pose[lower] = Pose(qu), Pose(ql)
        if last:
            m = self.deltas(pose, lower)[lower].to_quaternion()
            pose[last] = Pose(m.inverted() @ (last_pose.q if last_pose else Quaternion()))
        return pose

    def step(self, pose, t, legs, stride, lift, duty=.6, sway=0.0):
        """Feet of a walk (duty .6) or run (duty .4). legs: list of dict(u=upper, l=lower, f=foot or None, phase=0..1,
        bend=(0,-1,0)). On the ground a foot moves back at even speed, so it does not slide: speed = stride/(duty*length)."""
        for g in legs:
            home = self.bones[g['l']][1]; p = (t + g['phase']) % 1.0
            if p < duty: y, z, tilt = lerp(-stride / 2, stride / 2, p / duty), 0.0, 0.0
            else:
                k = (p - duty) / (1 - duty); y, z = lerp(stride / 2, -stride / 2, smooth(k)), lift * sin(pi * k)
                tilt = -28 * sin(pi * k) * (1 - k)
            self.reach(pose, g['u'], g['l'], home + Vector((sway * home.x, y, z)), g.get('bend', (0, -1, 0)), last=g.get('f'), last_pose=rx(tilt))
        return pose

    def plant(self, pose, legs):
        """Keeps the feet where they stand at rest while the body moves."""
        for g in legs: self.reach(pose, g['u'], g['l'], self.bones[g['l']][1], g.get('bend', (0, -1, 0)), last=g.get('f'))
        return pose

    # ---------- clips and data ----------
    def clip(self, name, seconds, fn, speed=None):
        """fn(t) with t 0..1 gives the pose. Loops must have fn(0) == fn(1). speed: metres per second of walk and run."""
        assert name in CLIPS, name
        self.clips[name] = (seconds, fn); self.info[name] = {'seconds': seconds, 'loop': name in LOOPS}
        if speed: self.info[name]['speed'] = round(speed, 3)

    def attack(self, clip, label, kind, hit_at, reach, color, damage='physical', radius=0.0, effect=None, bone=None, at=(0, 0, 0), about=''):
        """What the game does with a clip. hit_at: seconds into the clip (number or list). reach, radius: metres.
        color: of the effect. effect: slow, root, stun, blind, poison, burn, pull, heal, drain, push, shield, fear, rally or None.
        bone + at (rest point): where projectile, beam or breath comes from."""
        assert kind in KINDS, kind
        self.attacks[clip] = dict(label=label, kind=kind, hit_at=hit_at if isinstance(hit_at, list) else [hit_at], reach=reach, radius=radius,
                                  color=color, damage=damage, effect=effect, bone=bone, at=list(at), about=about)

    def done(self):
        t0 = time.time(); args = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
        for c in LOOPS & set(self.clips):
            a, b = self.deltas(self.clips[c][1](0.0)), self.deltas(self.clips[c][1](1.0))
            gap = max((a[x] @ self.bones[x][1] - b[x] @ self.bones[x][1]).length for x in self.order)
            if gap > .02: print(f'FORGE: loop {c} jumps {gap:.3f} m at its end')
        self._build()
        self._export()
        tris = sum(len(f) - 2 for f in self.f)
        print(f'FORGE: {self.id}: {tris} triangles, {len(self.order)} bones, {len(self.mats)} materials, {len(self.clips)} clips, {time.time() - t0:.1f} s')
        if '--nosheet' not in args:
            _sheet(self, args)
        print(f'FORGE: all done in {time.time() - t0:.1f} s')

    def _build(self):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        sc = bpy.context.scene; sc.render.fps = FPS
        arm = bpy.data.armatures.new(self.id + '_rig'); ob = bpy.data.objects.new(self.id, arm); sc.collection.objects.link(ob)
        bpy.context.view_layer.objects.active = ob; bpy.ops.object.mode_set(mode='EDIT')
        for b in self.order:
            h, t, par = self.bones[b]; e = arm.edit_bones.new(b); e.head, e.tail = h, t if (t - h).length > 1e-3 else h + Vector((0, 0, .05))
            if par: e.parent = arm.edit_bones[par]
        bpy.ops.object.mode_set(mode='OBJECT')
        me = bpy.data.meshes.new(self.id); me.from_pydata([tuple(v) for v in self.v], [], self.f); me.update()
        for k in self.mats:
            m = bpy.data.materials.new(k); m.use_nodes = True; bs = m.node_tree.nodes['Principled BSDF']
            if k in self.glows:
                c, s = self.glows[k]; bs.inputs['Base Color'].default_value = (*c, 1)
                bs.inputs['Emission Color'].default_value = (*c, 1); bs.inputs['Emission Strength'].default_value = s
            else:
                n = m.node_tree.nodes.new('ShaderNodeVertexColor'); n.layer_name = 'Color'
                m.node_tree.links.new(n.outputs['Color'], bs.inputs['Base Color'])
            bs.inputs['Roughness'].default_value = .38 if k == 'metal' else .85
            bs.inputs['Metallic'].default_value = .55 if k == 'metal' else 0
            me.materials.append(m)
        me.polygons.foreach_set('material_index', self.fm)
        col = me.color_attributes.new('Color', 'FLOAT_COLOR', 'POINT')
        for i, c in enumerate(self.c): col.data[i].color = (*c, 1) if self.w else (1, 1, 1, 1)
        me.color_attributes.active_color = col
        mo = bpy.data.objects.new(self.id + '_mesh', me); sc.collection.objects.link(mo)
        groups = {b: mo.vertex_groups.new(name=b) for b in self.order}
        for i, w in enumerate(self.w):
            s = sum(w.values())
            for b, x in w.items():
                if x > 0: groups[b].add([i], x / s, 'REPLACE')
        mo.parent = ob; mo.modifiers.new('rig', 'ARMATURE').object = ob
        self.ob, self.mo = ob, mo
        ob.animation_data_create()
        rest = {b: arm.bones[b].matrix_local.copy() for b in self.order}; inv = {b: m.inverted() for b, m in rest.items()}
        for pb in ob.pose.bones: pb.rotation_mode = 'QUATERNION'
        self.actions = {}
        for name in [c for c in CLIPS if c in self.clips]:
            secs, fn = self.clips[name]; act = bpy.data.actions.new(name); act.use_fake_user = True
            ob.animation_data.action = act; frames = max(2, round(secs * FPS)); last = {}
            marks = sorted(set(list(range(0, frames, 2)) + [frames]))
            for fr in marks:
                pose = fn(fr / frames)
                for b in pose: assert b in self.bones, f'{name}: no bone {b}'
                for b in self.order:
                    h = self.bones[b][0]; p = pose.get(b) or (Pose(s=(.001,) * 3) if b in self.hidden else Pose())
                    mat = inv[b] @ Matrix.Translation(h + p.loc) @ p.q.to_matrix().to_4x4() @ Matrix.Diagonal((*p.s, 1)) @ Matrix.Translation(-h) @ rest[b]
                    pb = ob.pose.bones[b]; l, q, s = mat.decompose()
                    if b in last and q.dot(last[b]) < 0: q.negate()
                    last[b] = q
                    # scale in the bone's own axes; a bone's rest frame is turned, so take lengths of the columns
                    pb.location, pb.rotation_quaternion, pb.scale = l, q, s
                    pb.keyframe_insert('location', frame=fr); pb.keyframe_insert('rotation_quaternion', frame=fr); pb.keyframe_insert('scale', frame=fr)
            self.actions[name] = act

    def _use(self, name):
        ad = self.ob.animation_data; ad.action = self.actions[name]
        if hasattr(ad, 'action_slot') and self.actions[name].slots: ad.action_slot = self.actions[name].slots[0]

    def _export(self):
        out = os.path.join(ROOT, 'assets', 'models'); os.makedirs(out, exist_ok=True)
        self._use('idle' if 'idle' in self.actions else next(iter(self.actions)))
        want = dict(filepath=os.path.join(out, self.id + '.glb'), export_format='GLB', export_animations=True, export_animation_mode='ACTIONS',
                    export_force_sampling=False, export_vertex_color='ACTIVE', export_all_vertex_colors=False, export_yup=True, export_skins=True,
                    export_optimize_animation_size=True, export_active_vertex_color_when_no_material=True)
        have = bpy.ops.export_scene.gltf.get_rna_type().properties.keys()
        bpy.ops.export_scene.gltf(**{k: v for k, v in want.items() if k in have})
        json.dump(dict(id=self.id, name=self.name, side=self.side, height=self.height, about=self.about, clips=self.info, attacks=self.attacks),
                  open(os.path.join(out, self.id + '.json'), 'w', encoding='utf-8', newline='\n'), indent=1, ensure_ascii=False)


def _skin(rows, seg):
    """Faces of a closed shape: bottom point, rows of seg points, top point."""
    f = [[0, 1 + (j + 1) % seg, 1 + j] for j in range(seg)]
    f += [[1 + i * seg + j, 1 + i * seg + (j + 1) % seg, 1 + (i + 1) * seg + (j + 1) % seg, 1 + (i + 1) * seg + j] for i in range(rows - 1) for j in range(seg)]
    t = 1 + rows * seg; b = 1 + (rows - 1) * seg
    return f + [[b + j, b + (j + 1) % seg, t] for j in range(seg)]


def _along(bones, k, soft):
    if len(bones) == 1: return {bones[0]: 1.0}
    x = k * len(bones) - .5; i = int(clamp(math.floor(x), 0, len(bones) - 2)); u = clamp(x - i)
    u = clamp((u - .5) / max(soft, .01) + .5)
    return {bones[i]: 1 - u, bones[i + 1]: u} if 0 < u < 1 else {bones[i + (u >= 1)]: 1.0}


# ---------- pictures ----------
TEAM_SHOWN = rgb('#2f7bff')
def _sheet(m, args):
    """Skins every pose here, draws with art/draw.py in plain Python: no graphics card needed."""
    import numpy as np, subprocess, tempfile
    opt = lambda k, d: args[args.index(k) + 1] if k in args else d
    out = os.path.join(ROOT, 'art', 'previews', m.id); os.makedirs(out, exist_ok=True)
    only = opt('--clips', None); names = [c for c in CLIPS if c in m.clips and (not only or c in only.split(','))]
    angle = {'front': 0, 'three': -38, 'side': -90, 'back': 180}; view = opt('--view', 'three'); n = 16 if only else 8
    vis = [v for v, ww in zip(m.v, m.w) if not (set(ww) & m.hidden)]
    span = max(max(v[k] for v in vis) - min(v[k] for v in vis) for k in range(3))
    ix = {b: i for i, b in enumerate(m.order)}; w = np.zeros((len(m.v), len(ix)))
    for i, ww in enumerate(m.w):
        s = sum(ww.values())
        for b, x in ww.items(): w[i, ix[b]] = x / s
    tri, tc, glow, metal = [], [], [], []
    for f, k in zip(m.f, m.fm):
        mat = m.mats[k]; g = m.glows.get(mat)
        for j in range(1, len(f) - 1):
            tri.append((f[0], f[j], f[j + 1])); tc.append(g[0] if g else [sum(m.c[q][a] for q in f) / len(f) * (TEAM_SHOWN[a] if mat == 'team' else 1) for a in range(3)])
            glow.append(g[1] if g else 0); metal.append(mat == 'metal')
    mats, cells, labels = [], [], []
    def put(clip, t, v, x, y, k=1.0):
        d = m.deltas(m.clips[clip][1](t)); mats.append([[list(r) for r in d[b]] for b in m.order]); cells.append((x, y, math.radians(angle[v]), k))
    y = 0
    if not only:
        for i, v in enumerate(('front', 'three', 'side', 'back')): put('idle' if 'idle' in m.clips else names[0], 0, v, 1 + 2 * i, 1, 2.0)
        labels.append(f'0|{m.name}'); y = 2
    for c in names:
        labels.append(f'{y}|{c}  {m.clips[c][0]} s' + (f"  {m.attacks[c]['label']}, hits at {m.attacks[c]['hit_at']}" if c in m.attacks else ''))
        for i in range(n): put(c, i / (n if c in LOOPS else n - 1), view, .5 + i % 8, y + .5 + i // 8)
        y += n // 8
    tmp = os.path.join(tempfile.gettempdir(), f'forge-{m.id}-{os.getpid()}.npz')
    np.savez(tmp, v=np.array(m.v), w=w, tri=np.array(tri), tc=np.array(tc), glow=np.array(glow, float), metal=np.array(metal), mats=np.array(mats), cells=np.array(cells),
             labels=np.array(labels), px=208 if only else 176, elev=math.radians(float(opt('--elev', 18))), cell=span * 1.6, mid=max(v.z for v in vis) * .5, cols=8, rows=y)
    path = os.path.join(out, 'look.png' if only else 'sheet.png')
    env = {k: v for k, v in os.environ.items() if not k.startswith('PYTHON')}
    r = subprocess.run(['python', os.path.join(ROOT, 'art', 'draw.py'), tmp, path], capture_output=True, text=True, env=env); os.remove(tmp)
    print('FORGE: picture', path, '- time runs left to right' + (', two rows for each clip' if only else '') if r.returncode == 0 else r.stderr[-1500:])
