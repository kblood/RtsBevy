"""Sky ray: a sheet of paper with a tail. Flies in flocks high over the shore. `idle` glides, `walk` beats."""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from forge import *

m = Model('life_ray', 'Sky Ray', height=.3, side='brine', about='As thin as paper; the evening wind carries it.')
TOP, EDGE, SPOT = '#efe6f2', '#c7b2dd', '#8f78b8'
Z = .12
m.bone('root', (0, 0, Z), (0, 0, Z + .1))
m.bones_lr('wing', (.1, 0, Z), (.48, .08, Z), 'root')
m.bones_lr('tip', (.48, .08, Z), (.95, .28, Z), 'wing')
m.bone('tail', (0, .38, Z), (0, .8, Z), 'root')
m.bone('tail2', (0, .8, Z), (0, 1.25, Z), 'tail')

def sheet(rows, color, z=0.0, up=.05):
    """Half a wing as strips across: rows of (x, front y, back y). Two sides, a hair apart."""
    v, w = [], []
    for s in (1, -1):
        for x, a, b in rows:
            share = {'root': 1.0} if x < .12 else {'wing_l': 1.0} if x < .5 else {'tip_l': 1.0}
            for k in (0, .4, 1):
                v.append((x, lerp(a, b, k), Z + z + s * .008 + (up * (1 - x) if k == .4 and s > 0 else 0))); w.append(share)
    n, f = len(rows) * 3, []
    for i in range(len(rows) - 1):
        for k in (0, 1):
            a, b, c, d = i * 3 + k, i * 3 + k + 1, i * 3 + k + 4, i * 3 + k + 3
            f += [[a, d, c, b], [n + a, n + b, n + c, n + d]]
    return v, f, w
v, f, w = sheet([(0, -.42, .42), (.1, -.40, .40), (.3, -.24, .36), (.5, -.08, .33), (.75, .1, .36), (.97, .32, .42)], TOP)
m.raw(v, f, w, EDGE, color2=TOP, mirror=True, shade=.05)
m.plate('root', [(-.05, -.3), (.05, -.3), (.12, 0), (0, .3), (-.12, 0)], .05, SPOT, at=(0, .02, Z + .06), rot=rx(90))
m.spike('root', (.07, -.38, Z), (.1, -.58, Z + .02), .035, SPOT, seg=3, mirror=True)
m.ball('root', (.1, -.33, Z + .05), .035, '#2a2036', seg=4, rings=3, mirror=True)
m.tube([(0, .38, Z), (0, .8, Z), (0, 1.25, Z)], [.03, .018, .008], SPOT, ['tail', 'tail2'], seg=3)

def fly(t, beat, n=1):
    a, b = beat * wave(t, 0, n), beat * 1.25 * wave(t, -.16, n)
    return {'root': move(0, 0, -.0022 * beat * wave(t, .02, n)) * rx(2 * wave(t, .3, n)), 'wing_l': ry(-a - 4), 'wing_r': ry(a + 4), 'tip_l': ry(-b), 'tip_r': ry(b),
            'tail': rx(5 * wave(t, .4, n)) * rz(6 * wave(t, .1)), 'tail2': rx(8 * wave(t, .2, n)) * rz(9 * wave(t, 0))}
m.clip('idle', 3.0, lambda t: fly(t, 7))
m.clip('walk', 1.1, lambda t: fly(t, 27), speed=4.5)
m.done()
