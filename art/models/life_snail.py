"""Hermit snail: carries a lost brass kettle for a shell. `special`: draws in and lets the lid down."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

m = Model('life_snail', 'Hermit Snail', height=.7, side='brine', about='Lives in whatever the first ships lost.')
FOOT, FOOT2, POT, POT2, DARK = '#5f8f7c', '#8fbf9c', '#a8692c', '#e0ab55', '#4a3328'
m.bone('root', (0, 0, 0), (0, 0, .1))
m.bone('tail', (0, .15, .06), (0, .5, .05), 'root')
m.bone('neck', (0, -.15, .08), (0, -.42, .14), 'root')
m.bone('head', (0, -.42, .14), (0, -.52, .3), 'neck')
m.bones_lr('eye', (.05, -.5, .24), (.12, -.58, .46), 'head')
m.bone('pot', (0, .06, .12), (0, .06, .6), 'root')
m.tube([(0, .58, .02), (0, .3, .07), (0, -.1, .09), (0, -.38, .12), (0, -.55, .2)], [(.03, .02), (.15, .07), (.19, .09), (.12, .09), (.09, .08)],
       FOOT, ['tail', 'root', 'neck', 'head'], seg=6, color2=FOOT2)
m.tube([(.05, -.5, .22), (.12, -.58, .46)], [.028, .02], FOOT2, 'eye_l', seg=3, mirror=True)
m.ball('eye_l', (.12, -.58, .48), .05, '#fff3d0', seg=4, rings=3, mirror=True)
m.lathe('pot', (0, .06, .1), [(.17, 0), (.3, .12), (.27, .32), (.17, .42), (.05, .5)], POT, seg=7, color2=POT2, rot=rx(14), metal=True)
m.tube([(0, .3, .28), (0, .47, .34), (0, .53, .52)], [.06, .045, .055], POT2, 'pot', seg=4, metal=True)
m.ball('pot', (.02, .17, .64), .055, DARK, seg=4, rings=3)
m.tube([(-.24, .1, .42), (-.17, .14, .72), (.17, .14, .72), (.24, .1, .42)], .022, DARK, 'pot', seg=3)

def crawl(t, k=1.0):
    return {'neck': rz(6 * k * wave(t)), 'head': rx(5 * wave(t, .25)), 'tail': rz(-6 * k * wave(t, .2)) * size(1, 1 + .1 * k * wave(t), 1),
            'pot': ry(5 * k * wave(t, .1)) * rx(3 * k * wave(t, .35)), 'eye_l': ry(8 * wave(t, .3)), 'eye_r': ry(8 * wave(t, .55))}
def hide(t):
    k = ramp(t, 0, .7); shut = ramp(t, .5, 1)
    return {'neck': move(0, .34 * k, 0) * size(1 - .35 * k), 'head': size(1 - .5 * k), 'tail': move(0, -.3 * k, 0) * size(1 - .4 * k),
            'eye_l': size(1 - .9 * ramp(t, 0, .3)), 'eye_r': size(1 - .9 * ramp(t, .05, .35)), 'pot': move(0, 0, -.07 * shut) * rx(-8 * shut) * ry(6 * bump(t, .6, .75, .95))}
m.clip('idle', 3.6, lambda t: crawl(t, .35))
m.clip('walk', 1.8, crawl, speed=.18)
m.clip('special', .7, hide)
m.done()
