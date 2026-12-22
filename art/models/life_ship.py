"""The first lander: broken in two on the rock, long before the Rigfolk came. Goes on below z = 0."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

m = Model('life_ship', 'First Landing', height=4.6, side='rig', about='One lamp still burns. Nobody has found the way in.')
HULL, HULL2, RUST, DARK, STEEL = '#b9b09c', '#eee6d2', '#a4532f', '#2c2a35', '#7d8794'
m.bone('root', (0, 0, 0), (0, 0, 1))
tilt = rx(20) * ry(12)
def at(p): return tilt.q @ Vector(p) + Vector((0, .1, 1.0))
def ring(y, r, squash=.86, seg=10):
    return [at((r * sin(2 * pi * (j + .5) / seg), y, r * squash * cos(2 * pi * (j + .5) / seg))) for j in range(seg)]
def shell(rows, color, color2=None, skip=(), inner=None):
    """Hull of rings from front to back. skip: plates (row, j) that are missing; dark shows through."""
    n = len(rows[0]); v = [p for r in rows for p in r]
    m.raw(v, [[i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j] for i in range(len(rows) - 1) for j in range(n) if (i, j) not in skip],
          'root', color, color2=color2)
front = [ring(y, r) for y, r in ((-4.1, .1), (-3.7, .62), (-2.9, 1.12), (-1.7, 1.42), (-.4, 1.5))]
shell(front, HULL, HULL2, skip={(2, 0), (3, 9), (3, 8)})
shell([ring(y, r * .82) for y, r in ((-3.7, .62), (-2.9, 1.12), (-1.7, 1.42), (-.35, 1.5))], DARK)
shell([ring(-1.95, 1.41), ring(-1.65, 1.46)], RUST)
# Torn edge
for j in range(0, 10, 1):
    a, b = ring(-.4, 1.5)[j], ring(-.4, 1.5)[(j + 1) % 10]; c = ring(.15 + .5 * ((j * 7) % 5) / 5, 1.46 + .15 * (j % 2))[j].lerp(ring(.2, 1.5)[(j + 1) % 10], .4)
    m.raw([a, b, c], [[0, 2, 1], [0, 1, 2]], 'root', RUST if j % 3 == 0 else HULL)
for j in (1, 4, 7): m.tube([ring(-.9, 1.2)[j], ring(.3, 1.22)[j], ring(1.1 + j * .08, 1.05)[j]], [.09, .08, .05], STEEL, 'root', seg=4, metal=True)
# Cockpit, one lamp that still burns, a fin
m.ball('root', at((0, -2.75, .88)), (.5, .75, .36), DARK, seg=8, rings=4, rot=tilt, metal=True)
m.ball('root', at((.98, -2.6, .42)), .17, '#ffd27a', seg=6, rings=4, glow=3)
for y, s in ((-1.05, 1), (-1.05, -1), (-2.2, -1)): m.ball('root', at((1.36 * s, y, .3)), (.1, .22, .22), DARK, seg=6, rings=4, rot=tilt)
m.plate('root', [(-.9, 0), (.7, 0), (1.35, 1.9), (.55, 2.0)], .16, HULL, at=at((0, -1.1, 1.15)), rot=tilt * rz(90), color2=RUST)
m.plate('root', [(-.8, 0), (.8, 0), (.9, 2.3), (.2, 2.3)], .16, HULL, at=at((-1.3, -1.3, -.05)), rot=tilt * ry(-96) * rz(90), color2=HULL2)
# The stern lies apart, on its side, engine to the sky
q = rx(-28) * rz(24)
def stern(p): return q.q @ Vector(p) + Vector((.75, 3.0, .55))
def sr(y, r, seg=9): return [stern((r * sin(2 * pi * j / seg), y, r * .9 * cos(2 * pi * j / seg))) for j in range(seg)]
shell([sr(y, r) for y, r in ((-1.0, 1.36), (.2, 1.42), (1.2, 1.12))], HULL, HULL2, skip={(0, 0), (0, 3)})
shell([sr(y, r) for y, r in ((-.95, 1.1), (.2, 1.14), (1.18, .9), (1.2, .05))], DARK)
shell([sr(y, r) for y, r in ((.75, 1.25), (1.05, 1.2))], RUST)
for x, z in ((.5, .35), (-.5, .35), (0, -.5)):
    m.lathe('root', stern((x, 1.05, z)), [(.18, 0), (.26, .2), (.42, .75)], STEEL, seg=7, rot=q * rx(-90), metal=True)
for x, y, z, sx, a in ((-2.0, .6, .15, 1.2, 30), (2.2, .2, .1, 1.0, -50), (-1.5, 2.8, .1, 1.4, 70)):
    m.box('root', (x, y, z), (sx, .8, .14), RUST, rot=rz(a) * rx(24) * ry(10))
for x, y, r in ((0, -.2, 1.5), (.7, 3.0, 1.3), (-.3, -2.2, 1.0), (1.7, 1.2, .8)):
    m.ball('root', (x, y, -.7), (r, r * 1.1, .95), '#a8967c', seg=7, rings=4, jitter=.18, color2='#d8c8a8')
m.clip('idle', 2.0, lambda t: {'root': size(1 + .001 * wave(t))})     # a file needs one clip that moves something
m.done()
