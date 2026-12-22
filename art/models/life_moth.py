"""Glow moth: gathers round the lamps of buildings. Only one clip: it is always in the air."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

m = Model('life_moth', 'Glow Moth', height=.35, side='brine', about='Drinks light.')
WING, HEM, FUR = '#ffe9b8', '#c98a5a', '#6d4a46'
Z = .18
m.bone('root', (0, 0, Z), (0, 0, Z + .1))
m.bones_lr('wing', (.03, -.02, Z + .02), (.4, -.06, Z + .02), 'root')
m.bones_lr('hind', (.03, .05, Z + .01), (.26, .24, Z + .01), 'root')
m.ball('root', (0, -.05, Z), (.055, .09, .055), FUR, seg=5, rings=4)
m.ball('root', (0, .1, Z - .02), (.05, .12, .05), '#ffd27a', seg=5, rings=4, glow=3)
def wing(bone, pts, z):
    n = len(pts)
    v = [(x, y, z + .006) for x, y in pts] + [(x, y, z - .006) for x, y in pts]
    m.raw(v, [list(range(n)), list(range(2 * n - 1, n - 1, -1))], bone, WING, mirror=True, shade=0)
wing('wing_l', [(.02, .03), (.05, -.06), (.24, -.2), (.42, -.2), (.4, -.02), (.22, .07)], Z + .02)
wing('hind_l', [(.02, .03), (.2, .05), (.3, .16), (.24, .3), (.12, .24)], Z + .005)
m.ball('wing_l', (.29, -.09, Z + .036), (.05, .05, .012), HEM, seg=5, rings=3, mirror=True)
m.spike('root', (.02, -.12, Z + .03), (.09, -.25, Z + .08), .012, FUR, seg=3, mirror=True)
def flutter(t):
    a, b = 46 * wave(t, 0, 4), 34 * wave(t, -.1, 4)
    return {'root': move(.02 * wave(t), 0, -.03 * wave(t, 0, 4)) * rx(8 + 5 * wave(t, .2)), 'wing_l': ry(-a - 14), 'wing_r': ry(a + 14), 'hind_l': ry(-b - 8), 'hind_r': ry(b + 8)}
m.clip('idle', .9, flutter)
m.done()
