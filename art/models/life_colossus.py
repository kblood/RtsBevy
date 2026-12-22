"""A colossus of the Vitrine, older than the Vitrine themselves say. Sunk to the chest, one hand up. Goes on below z = 0."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

m = Model('life_colossus', 'Broken Colossus', height=5.2, side='vit', about='Something in its chest is still warm.')
PORC, PORC2, GOLD, LEAD, GLASS, GLASS2 = '#b9b8c2', '#f4f1ea', '#c9973a', '#2b2e3c', '#5f7fa6', '#b9d8ea'
m.bone('root', (0, 0, 0), (0, 0, 1))
lean = rx(-10) * ry(9)
def at(x, y, z): return lean.q @ Vector((x, y, z))
def lath(p, prof, c, seg=8, r=None, **k): m.lathe('root', at(*p), prof, c, seg=seg, rot=lean * r if r else lean, **k)
# Chest of glass panes in lead, collar, neck
lath((0, 0, 0), [(.95, -1.5), (1.15, -.4), (1.45, .7), (1.35, 1.5), (.5, 1.95)], GLASS, seg=8, squash=.62, color2=GLASS2)
for j in range(8):
    a = 2 * pi * j / 8; c, s = cos(a), sin(a) * .62
    m.tube([at(1.0 * c, 1.0 * s, -1.2), at(1.19 * c, 1.19 * s, -.4), at(1.49 * c, 1.49 * s, .7), at(1.39 * c, 1.39 * s, 1.5), at(.5 * c, .5 * s, 1.98)], .06, LEAD, 'root', seg=3)
lath((0, 0, 0), [(1.44, .62), (1.53, .7), (1.44, .8)], GOLD, seg=10, squash=.64, metal=True)
m.ball('root', at(0, -.86, 1.12), (.24, .12, .3), '#ff8a2a', seg=6, rings=4, rot=lean, glow=2)
lath((0, 0, 1.85), [(.55, 0), (.62, .12), (.42, .24)], GOLD, seg=8, metal=True)
lath((0, 0, 1.95), [(.3, 0), (.26, .6)], PORC, seg=6)
# The head has no face, only a dark niche where the lamp was; bent forward
hd = lean * rx(-14)
hp = at(0, -.05, 3.05)
def h(x, y, z): return hp + hd.q @ Vector((x, y, z))
m.lathe('root', hp, [(.3, -.7), (.62, -.35), (.7, .15), (.52, .62), (.15, .85)], PORC, seg=8, rot=hd, squash=.95, color2=PORC2)
m.ball('root', h(0, -.55, -.02), (.34, .18, .46), LEAD, seg=6, rings=4, rot=hd)
# Three quarters of a halo
arc = [math.radians(a) for a in range(-35, 171, 23)]
m.tube([h(1.25 * cos(a), .5, 1.25 * sin(a) + .2) for a in arc], [(.13, .06)] * len(arc), GOLD, 'root', seg=4, metal=True)
for a in arc[1:-1:2]: m.spike('root', h(1.3 * cos(a), .5, 1.3 * sin(a) + .2), h(1.78 * cos(a), .52, 1.78 * sin(a) + .2), .11, GOLD, seg=4, metal=True)
# Left shoulder whole, right one broken off in points
m.ball('root', at(1.5, 0, 1.4), (.55, .5, .5), PORC, seg=7, rings=5, rot=lean, color2=PORC2)
for k, (x, z, dx, dz) in enumerate(((-1.25, 1.5, -.7, .5), (-1.35, 1.15, -.85, -.05), (-1.25, .85, -.5, -.6))):
    m.spike('root', at(x, 0, z), at(x + dx, -.1 + .1 * k, z + dz), .27, GLASS2, seg=4)
m.tube([at(1.6, 0, 1.3), at(2.05, -.2, .3), at(2.0, -.35, -1.3)], [.36, .33, .28], PORC, 'root', seg=6, color2=PORC2)
# The other arm stands by itself: forearm and open hand out of the rock
m.tube([(-2.1, -1.2, -1.4), (-2.2, -1.3, .9), (-2.15, -1.35, 1.55)], [.4, .34, .26], PORC, 'root', seg=7, color2=PORC2)
m.lathe('root', (-2.17, -1.32, 1.05), [(.38, -.1), (.42, 0), (.36, .12)], GOLD, seg=8, metal=True)
m.box('root', (-2.13, -1.35, 1.95), (.75, .3, .8), PORC2, bevel=.4)
for x, l, b in ((-2.42, .55, .1), (-2.22, .85, .0), (-2.03, .75, -.08), (-1.84, .5, -.22)):
    m.tube([(x, -1.35, 2.25), (x - b * .4, -1.42, 2.3 + l * .55), (x - b, -1.62, 2.25 + l)], [.11, .1, .07], PORC2, 'root', seg=4)
m.tube([(-1.78, -1.38, 1.8), (-1.45, -1.55, 2.0), (-1.35, -1.65, 2.3)], [.13, .11, .08], PORC2, 'root', seg=4)
# Shards that fell, and rock
for x, y, r, a in ((-1.2, .9, .9, 25), (.9, -1.5, .8, -30), (-.7, -1.6, .6, 50), (2.7, .8, .8, 12)):
    m.spike('root', (x, y, -.5), (x + sin(math.radians(a)) * r, y - .2, .3 + r), .3, GLASS2 if a > 0 else GLASS, seg=4)
for x, y, r in ((0, .2, 1.7), (-2.1, -1.2, .85), (2.0, -.2, .9)):
    m.ball('root', (x, y, -.7), (r, r * .95, .85), '#b3a48c', seg=7, rings=4, jitter=.18, color2='#e4d8c0')
m.clip('idle', 2.0, lambda t: {'root': size(1 + .001 * wave(t))})     # a file needs one clip that moves something
m.done()
