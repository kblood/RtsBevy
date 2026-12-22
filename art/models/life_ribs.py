"""Ribs of a sea giant that died before anybody came. Landmark for rock: everything goes on 1.5 m below z = 0."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

m = Model('life_ribs', 'Old Giant', height=4.2, side='brine', about='Even the Brine do not remember its name.')
BONE, BONE2, OLD, MOSS = '#c9b48e', '#fff6df', '#97805f', '#6f8f63'
m.bone('root', (0, 0, 0), (0, 0, 1))
spine = lambda k: Vector((.5 * sin(k * 2.6), lerp(-2.4, 4.6, k), 3.1 * sin(pi * lerp(.36, 1.02, k)) - .1))
m.tube([spine(i / 7) for i in range(8)], [.26, .3, .3, .28, .24, .19, .14, .08], BONE, 'root', seg=5, color2=BONE2)
for i in range(8):
    p = spine(i / 8.6); r = lerp(.5, .2, i / 7)
    m.spike('root', p, p + Vector((0, .25, r + .35)), r * .42, BONE2, seg=4)
for i in range(6):
    p = spine(.05 + i * .125); w = [1.75, 2.1, 2.15, 1.9, 1.5, 1.0][i]
    for s in (1, -1):
        if (i, s) == (4, 1): continue
        foot = -1.4 if (i, s) != (2, -1) else 1.2        # one is broken off
        path = [p, p + Vector((s * w * .72, .1, -.05)), Vector((p.x + s * w, p.y + .25, lerp(p.z, 0, .5))), Vector((p.x + s * w * .82, p.y + .35, foot))]
        if foot > 0: path = path[:2] + [Vector((p.x + s * w * .95, p.y + .2, 1.9))]
        m.tube(path, [.2, .2, .17, .1][:len(path)], BONE, 'root', seg=5, color2=BONE2)
# The skull lies on its jaw, half in the rock, and looks out to sea.
m.tube([(-.1, -2.3, 1.1), (-.15, -2.9, 1.15), (-.2, -3.9, .7), (-.25, -5.0, .25), (-.25, -5.5, .05)], [(.4, .4), (1.0, .85), (.85, .65), (.5, .4), (.22, .2)],
       BONE, 'root', seg=8, color2=BONE2)
for s in (1, -1):
    m.ball('root', (-.18 + s * .72, -3.15, 1.35), (.24, .32, .28), '#3b2c33', seg=6, rings=4)
    m.tube([(-.15 + s * .75, -2.6, .6), (-.2 + s * 1.05, -3.8, .1), (-.25 + s * .5, -5.3, -.35)], [.2, .2, .1], OLD, 'root', seg=5)
    m.spike('root', (-.15 + s * .55, -2.6, 1.7), (-.15 + s * 1.15, -1.9, 2.5), .2, BONE2, seg=4)
for i in range(4): m.spike('root', (-.24 + (.32 - i * .02) * (-1) ** i, -4.0 - i * .35, .3), (-.24 + .34 * (-1) ** i, -4.05 - i * .35, -.5), .1, BONE2, seg=4)
for x, y, r in ((1.9, -1.2, .75), (-1.8, 2.0, .8), (.6, 3.9, .7), (-1.2, -2.0, .7)):
    m.ball('root', (x, y, -.55), (r, r * 1.2, .85), '#b8a486', seg=6, rings=4, jitter=.15, color2=MOSS)
m.clip('idle', 2.0, lambda t: {'root': size(1 + .001 * wave(t))})     # a file needs one clip that moves something
m.done()
