"""A stone arch that the sea has cut, in beds of chalk like the cliffs, with grass on top. Goes on below z = 0."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

m = Model('life_arch', 'Sea Gate', height=4.8, side='brine', about='Cut by a sea that once stood higher.')
BEDS = ['#9c7c62', '#d8c4a2', '#b98f70', '#eadfc8', '#c9a588', '#f1eadb', '#d6b79a']
m.bone('root', (0, 0, 0), (0, 0, 1))
def slab(cx, cy, z, h, rx_, ry_, color, seg=9, turn=0.0, cut=.93):
    """One bed: a broken disc. Every second one stands out."""
    v = [Vector((cx, cy, z))]
    for dz, k in ((0, cut), (h * .3, 1), (h, cut)):
        for j in range(seg):
            a = 2 * pi * j / seg + turn; r = k * (1 + .16 * sin(j * 2.4 + turn * 9 + cx))
            v.append(Vector((cx + rx_ * r * cos(a), cy + ry_ * r * sin(a), z + dz)))
    v.append(Vector((cx, cy, z + h)))
    n = seg; f = [[0, 1 + (j + 1) % n, 1 + j] for j in range(n)]
    f += [[1 + i * n + j, 1 + i * n + (j + 1) % n, 1 + (i + 1) * n + (j + 1) % n, 1 + (i + 1) * n + j] for i in range(2) for j in range(n)]
    f += [[1 + 2 * n + j, 1 + 2 * n + (j + 1) % n, 1 + 3 * n] for j in range(n)]
    m.raw(v, f, 'root', color)
# (height, thickness, middle and half width of the left pier, the same of the right one)
rows = [(-1.4, 1.0, -2.35, 1.35, 2.45, 1.6), (-.4, .7, -2.4, 1.15, 2.5, 1.35), (.3, .6, -2.35, .95, 2.45, 1.2), (.9, .6, -2.3, 1.05, 2.4, 1.15),
        (1.5, .55, -2.15, .95, 2.3, 1.3), (2.05, .55, -1.95, 1.15, 2.05, 1.35), (2.6, .5, -1.6, 1.3, 1.6, 1.5)]
for i, (z, h, lx, lw, r_x, rw) in enumerate(rows):
    out = 1.07 if i % 2 else .95
    slab(lx, .1, z, h, lw * out, .95 * out, BEDS[i], turn=i * .7); slab(r_x, -.1, z, h, rw * out, 1.1 * out, BEDS[i], turn=i * 1.1 + .4)
slab(-.1, 0, 3.08, .5, 3.05, 1.1, BEDS[5], seg=12, turn=.2)
slab(.15, 0, 3.55, .42, 2.75, .95, BEDS[6], seg=11, turn=.5)
slab(.35, .05, 3.95, .3, 2.2, .85, '#8c9a6a', seg=10, turn=.1)
slab(1.0, .1, 4.22, .34, 1.1, .6, BEDS[3], seg=7, turn=.3)
for x, y, z, r in ((-.9, -.1, 4.2, .45), (.2, -.35, 4.2, .4), (-1.5, .3, 4.1, .35)):
    for k in range(3): m.spike('root', (x + .12 * k - .1, y, z - .05), (x + (k - 1) * .35, y - .15, z + r + .1 * k), .06, '#a5b06f', seg=3)
for x, y, r in ((.3, -.9, .6), (-.7, .9, .5), (3.7, -1.1, .7), (-3.4, 1.0, .6)):
    m.ball('root', (x, y, -.25), (r, r * .9, r * .8), BEDS[2], seg=6, rings=4, jitter=.12, color2=BEDS[3])
# Kelp left by the last high tide
for x, z in ((-1.35, 1.9), (1.0, 2.2), (.75, 2.3)): m.tube([(x, -.75, z + .7), (x + .05, -.95, z), (x - .08, -.85, z - .8)], [(.09, .03), (.13, .03), (.03, .02)], '#4e7a5c', 'root', seg=4)
m.clip('idle', 2.0, lambda t: {'root': size(1 + .001 * wave(t))})     # a file needs one clip that moves something
m.done()
