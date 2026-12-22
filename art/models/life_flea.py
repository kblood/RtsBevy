"""Salt flea: a round, salt-crusted hopper. Scenery: no player's colour, few triangles."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

m = Model('life_flea', 'Salt Flea', height=.6, side='brine', about='Hops round the rocks and is gone when somebody comes.')
SKIN, BELLY, SALT, LEG = '#e58c78', '#c96a60', '#fff1ec', '#a8504e'
m.bone('root', (0, 0, 0), (0, 0, .1))
m.bone('body', (0, .02, .3), (0, .02, .5), 'root')
m.bones_lr('thigh', (.14, .1, .3), (.24, .26, .46), 'body')
m.bones_lr('shin', (.24, .26, .46), (.2, .02, .03), 'thigh')
m.bones_lr('front', (.09, -.16, .24), (.14, -.24, .02), 'body')
m.ball('body', (0, 0, .33), (.2, .27, .2), BELLY, seg=8, rings=5, color2=SKIN)
for x, y, h, r in ((0, .1, .3, .1), (.09, -.02, .2, .07), (-.08, .0, .24, .07)):
    m.spike('body', (x, y, .42), (x * 2, y + .1, .48 + h * .75), r, SALT, seg=4)
m.ball('body', (.1, -.21, .42), (.065, .065, .075), '#241a2c', seg=5, rings=3, mirror=True)
m.tube([(.14, .1, .3), (.24, .26, .46)], [.075, .05], SKIN, 'thigh_l', seg=4, mirror=True)
m.tube([(.24, .26, .46), (.2, .02, .03)], [.045, .03], LEG, 'shin_l', seg=4, mirror=True)
m.spike('front_l', (.09, -.16, .24), (.14, -.24, .0), .04, LEG, seg=3, mirror=True)

LEGS = [dict(u='thigh_l', l='shin_l', bend=(0, 1, .4)), dict(u='thigh_r', l='shin_r', bend=(0, 1, .4))]
def idle(t):
    k = bump(t, .55, .6, .66) + bump(t, .66, .71, .78)
    return m.plant({'body': rx(4 * wave(t)) * rz(14 * (ramp(t, .2, .28) - ramp(t, .8, .9))) * move(0, 0, -.02 + .012 * wave(t, 0, 2) - .03 * k)}, LEGS)
def hop(t):
    """One hop: crouch, off, high, down. The game moves it on evenly; the feet hold for the first and last fifth."""
    air = clamp((t - .2) / .6); up = 4 * air * (1 - air); out = bump(t, .16, .3, .62)
    p = {'root': move(0, 0, .42 * up), 'body': rx(16 * bump(t, .14, .3, .55) - 14 * bump(t, .55, .74, .9)) * move(0, 0, -.09 * bump(t, -.1, .1, .22) - .1 * bump(t, .78, .88, 1.1))}
    for s in ('_l', '_r'):
        p['thigh' + s] = rx(-50 * out); p['shin' + s] = rx(-75 * out)
        p['front' + s] = rx(40 * up)
    return p
m.clip('idle', 2.6, idle)
m.clip('walk', .6, hop, speed=1.6)
m.done()
