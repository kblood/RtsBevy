"""Tide wader: a bird on stilts in the basins. `work` is its flight; `special` is the start."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

m = Model('life_wader', 'Tide Wader', height=1.5, side='brine', about='Fishes in the pools at low tide and leaves before the sea does come.')
BACK, PALE, BILL, LEG, DARK = '#d8896f', '#f8e9dc', '#ffb43a', '#d9604a', '#3a2a44'
m.bone('root', (0, 0, 0), (0, 0, .1))
m.bone('body', (0, .02, .86), (0, .3, .92), 'root')
m.bone('neck', (0, -.18, .94), (0, -.26, 1.22), 'body')
m.bone('head', (0, -.26, 1.22), (0, -.26, 1.36), 'neck')
m.bones_lr('thigh', (.08, .02, .82), (.09, .1, .44), 'body')
m.bones_lr('shin', (.09, .1, .44), (.09, 0, .0), 'thigh')
m.bones_lr('wing', (.13, -.08, .95), (.18, .3, .92), 'body')
m.bones_lr('fan', (.18, .3, .92), (.16, .62, .88), 'wing')
m.ball('body', (0, .04, .9), (.15, .28, .14), PALE, seg=7, rings=4, rot=rx(-8))
m.tube([(0, -.16, .93), (0, -.31, 1.06), (0, -.24, 1.24)], [.075, .05, .045], PALE, ['neck', 'neck'], seg=4)
m.ball('head', (0, -.28, 1.29), (.075, .1, .08), PALE, seg=5, rings=4)
m.spike('head', (0, -.35, 1.29), (0, -.72, 1.14), .035, BILL, seg=3)
m.spike('head', (0, -.2, 1.34), (0, .06, 1.46), .035, DARK, seg=3)
m.spike('body', (0, .24, .92), (0, .52, .86), .09, DARK, seg=3)
m.tube([(.08, .02, .82), (.09, .1, .44)], [.035, .024], LEG, 'thigh_l', seg=3, mirror=True)
m.tube([(.09, .1, .44), (.09, 0, .0)], [.024, .03], LEG, 'shin_l', seg=3, mirror=True)
def feather(bone, pts, color):
    """A leaf that lies against the side: points (x, y, z), a second skin a hair inside."""
    n = len(pts); v = pts + [(x - .014, y, z - .01) for x, y, z in pts]
    m.raw(v, [list(range(n)), list(range(2 * n - 1, n - 1, -1))], bone, color, mirror=True, shade=.04)
feather('wing_l', [(.13, -.14, .97), (.17, -.1, .84), (.17, .3, .8), (.18, .32, .94), (.13, .1, 1.02)], BACK)
feather('fan_l', [(.18, .28, .94), (.17, .28, .8), (.16, .64, .82), (.15, .66, .87)], DARK)

LEGS = [dict(u='thigh_l', l='shin_l', phase=0, bend=(0, 1, 0)), dict(u='thigh_r', l='shin_r', phase=.5, bend=(0, 1, 0))]
def idle(t):
    dip = bump(t, .3, .42, .47) * .8 + bump(t, .44, .5, .6); look = bump(t, .68, .74, .95)
    p = {'body': rx(-24 * dip) * move(0, 0, -.04 * dip), 'neck': rx(-88 * dip) * rz(35 * look), 'head': rx(24 * dip) * rz(20 * look)}
    return m.plant(p, LEGS)
def walk(t):
    nod = wave(t, .1, 2)
    p = {'body': rx(2 * nod) * move(0, 0, -.025 + .015 * wave(t, 0, 2)), 'neck': rx(8 * nod), 'head': rx(-8 * nod)}
    return m.step(p, t, LEGS, .5, .2)
def wings(t, open_, beat):
    """The folded wing lies along the body: first out to the side, then it beats."""
    a, b = beat * wave(t), beat * 1.1 * wave(t, -.17)
    p = {}
    for s, k in (('_l', 1), ('_r', -1)):
        p['wing' + s] = ry(-k * (a + 6) * open_) * rz(-k * 78 * open_) * ry(k * -80 * open_) * size(1, 1 + .5 * open_, 1)
        p['fan' + s] = rx(b * open_) * size(1, 1 + .5 * open_, 1)
    return p
def fly(t):
    p = wings(t, 1, 34)
    p |= {'body': rx(-4) * move(0, 0, -.05 * wave(t)), 'neck': rx(-52), 'head': rx(48), 'thigh_l': rx(-72), 'thigh_r': rx(-68), 'shin_l': rx(-16), 'shin_r': rx(-20)}
    return p
def start(t):
    k = ramp(t, .25, 1); low = bump(t, 0, .2, .45)
    f = fly(t * 2 % 1)
    p = blend(m.plant({'body': rx(-10 * low) * move(0, 0, -.16 * low)}, LEGS), f, k)
    p |= {b: q for b, q in wings(t * 2, ramp(t, .1, .4), 40).items()}
    return p
m.clip('idle', 4.0, idle)
m.clip('walk', 1.1, walk, speed=.5 / (.6 * 1.1))
m.clip('work', .7, fly, speed=5.5)
m.clip('special', .7, start)
m.done()
