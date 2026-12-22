"""A bell as large as a house, sunk aslant into the rock, with a piece of its yoke. Goes on below z = 0."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

m = Model('life_bell', 'Drowned Bell', height=4.4, side='brine', about='At the highest tides one hears it, very low.')
BRASS, BRASS2, GREEN, GREEN2, WOOD, DARK = '#8a6330', '#e0ae58', '#3f7d6c', '#86c0a4', '#6b4a3a', '#231e2a'
m.bone('root', (0, 0, 0), (0, 0, 1))
tilt = rx(24) * ry(-20); base = Vector((0, .2, -.85))
def at(x, y, z): return base + tilt.q @ Vector((x, y, z))
N = 14; prof = [(2.35, 0), (2.42, .28), (2.0, .75), (1.62, 1.5), (1.42, 2.4), (1.3, 3.1), (.95, 3.55), (.35, 3.75)]
rows = [[at(r * cos(2 * pi * j / N), r * sin(2 * pi * j / N), z) for j in range(N)] for r, z in prof]
def crack(i, j): return i < 4 and j == [10, 10, 11, 11][i]         # a crack up the front
v = [p for r in rows for p in r]
def band(lo, hi, color, color2, **k):
    m.raw(v[lo * N:(hi + 1) * N], [[i * N + j, i * N + (j + 1) % N, (i + 1) * N + (j + 1) % N, (i + 1) * N + j]
                                   for i in range(hi - lo) for j in range(N) if not crack(i + lo, j)], 'root', color, color2=color2, **k)
band(0, 2, BRASS, BRASS2, metal=True); band(2, 5, GREEN, GREEN2); band(5, 7, GREEN2, BRASS2)
m.raw([at(r * .8 * cos(2 * pi * j / 8), r * .8 * sin(2 * pi * j / 8), z + .02) for r, z in ((2.2, .02), (1.6, 1.4), (1.2, 3.1)) for j in range(8)],
      [[i * 8 + j, i * 8 + (j + 1) % 8, (i + 1) * 8 + (j + 1) % 8, (i + 1) * 8 + j] for i in range(2) for j in range(8)], 'root', DARK)
for z, r in ((1.62, 1.66), (2.9, 1.42)): m.lathe('root', at(0, 0, z), [(r - .06, -.09), (r + .05, 0), (r - .08, .1)], BRASS2, seg=N, rot=tilt, metal=True)
# Waves and moons cast into it
for j in range(7):
    a = 2 * pi * (j + .5) / 7
    m.ball('root', at(1.52 * cos(a), 1.52 * sin(a), 2.22), .2, BRASS2, seg=6, rings=4, metal=True)
# Crown and a piece of the yoke
for s in (1, -1): m.tube([at(s * .3, 0, 3.6), at(s * .5, 0, 4.0), at(s * .2, 0, 4.35)], .12, BRASS2, 'root', seg=5, metal=True)
m.box('root', at(.35, 0, 4.3), (2.7, .42, .42), WOOD, rot=tilt * ry(8), color2='#a07a58')
m.spike('root', at(1.6, 0, 4.12), at(2.3, .05, 4.2), .2, '#a07a58', seg=4)
for x in (-.35, .75): m.box('root', at(x, 0, 4.32 - x * .13), (.16, .5, .5), '#3f4756', rot=tilt * ry(8), metal=True)
m.tube([(1.5, -1.6, 1.15), (2.1, -1.95, .4), (2.6, -2.3, -.3)], .09, '#3f4756', 'root', seg=4, metal=True)
for x, y, r, h in ((0, 1.7, 1.3, 1.0), (1.8, .9, 1.1, .8), (-1.9, .6, 1.0, .75), (-1.3, -1.7, .9, .6), (1.2, -2.0, .8, .5), (0, 0, 2.1, .5)):
    m.ball('root', (x, y, -.75), (r, r, h), '#a8967c', seg=7, rings=4, jitter=.18, color2='#dccdb0')
for x, y in ((-1.9, -1.5), (2.2, .3), (-2.4, .9)):
    for k in range(3): m.spike('root', (x + k * .16, y, -.4), (x + k * .3 - .2, y - .1, .55 + .2 * (k % 2)), .1, '#ff9f8a' if k % 2 else '#e5746a', seg=4)
m.clip('idle', 2.0, lambda t: {'root': size(1 + .001 * wave(t))})     # a file needs one clip that moves something
m.done()
