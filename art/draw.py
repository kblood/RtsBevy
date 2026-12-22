"""Draws a forge sheet on the CPU: every pose skinned, sorted from back to front and filled. Called by forge.py."""
import sys, numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont, ImageChops

def main(src, dst):
    d = np.load(src, allow_pickle=False)
    v = np.c_[d['v'], np.ones(len(d['v']))]; w, tri, tc, glow, metal = d['w'], d['tri'], d['tc'], d['glow'], d['metal']
    mats, cells, labels = d['mats'], d['cells'], d['labels']           # cells: x, y, angle, scale, in cells
    px, elev, cell, mid = int(d['px']) * 2, float(d['elev']), float(d['cell']), float(d['mid'])
    W, H = int(d['cols'] * px), int(d['rows'] * px); unit = px / cell
    img = Image.new('RGB', (W, H), (30, 28, 38)); dr = ImageDraw.Draw(img)
    light = Image.new('RGB', (W, H)); dl = ImageDraw.Draw(light); any_glow = bool(glow.any())
    sun = np.array([-.45, -.62, .64]); sun /= np.linalg.norm(sun); rim = np.array([.55, .7, .45]); rim /= np.linalg.norm(rim)
    ce, se = np.cos(elev), np.sin(elev); eye = np.array([0, -ce, se])
    srgb = lambda c: (255 * np.clip(np.where(c <= .0031308, c * 12.92, 1.055 * np.clip(c, 1e-6, None) ** (1 / 2.4) - .055), 0, 1)).astype(int)
    for m, (cx, cy, ang, k) in zip(mats, cells):
        p = np.einsum('vb,bij,vj->vi', w, m, v, optimize=True)[:, :3]; p[:, 2] -= mid; p *= k
        c, s = np.cos(ang), np.sin(ang); p[:, :2] = p[:, :2] @ np.array([[c, s], [-s, c]])
        def scr(q): return np.stack([cx * px + q[:, 0] * unit, cy * px - (q[:, 2] * ce + q[:, 1] * se) * unit], 1)
        fz = -mid * k; r = .46 * cell * k * unit; ox, oy = cx * px, cy * px - fz * ce * unit
        r = min(r, .47 * px * (2 if k > 1.5 else 1)); dr.ellipse((ox - r, oy - r * se, ox + r, oy + r * se), fill=(43, 40, 52))
        t = p[tri]; n = np.cross(t[:, 1] - t[:, 0], t[:, 2] - t[:, 0]); ln = np.linalg.norm(n, axis=1); n /= np.maximum(ln, 1e-12)[:, None]
        up = np.maximum(p[:, 2] - fz, 0); sh = p.copy(); sh[:, :2] -= sun[:2] / sun[2] * up[:, None] * .55; sh[:, 2] = fz
        big = (ln > 1e-9) & (t[:, :, 2].max(1) > fz - .01 * cell); s2 = scr(sh)[tri[big & (n @ sun > 0)]].reshape(-1, 6).tolist()
        for q in s2: dr.polygon(q, fill=(24, 22, 31))
        keep = np.nonzero(big & (n @ eye > 0))[0]; keep = keep[np.argsort(t[keep].mean(1) @ eye)]
        N = n[keep]; dif = np.clip(N @ sun, 0, 1); back = np.clip(N @ rim, 0, 1); sky = .5 + .5 * N[:, 2]
        half = sun + eye; half /= np.linalg.norm(half); spec = np.where(metal[keep], .55 * np.clip(N @ half, 0, 1) ** 14, 0)
        base = tc[keep]; col = base * (np.outer(sky, (.30, .30, .42)) + np.outer(dif, (1.25, 1.08, .85)) + np.outer(back, (.22, .30, .55))) + spec[:, None]
        g = glow[keep] > 0; col[g] = np.clip(base[g] * 1.15 + .04 * glow[keep][g][:, None], 0, 1)
        S = scr(p)[tri[keep]].reshape(-1, 6).tolist(); C = [tuple(x) for x in srgb(col).tolist()]
        for q, co, gl in zip(S, C, g.tolist()):
            dr.polygon(q, fill=co, outline=co)
            if any_glow: dl.polygon(q, fill=co if gl else (0, 0, 0))
    img = img.resize((W // 2, H // 2), Image.LANCZOS)
    if any_glow:
        light = light.resize((W // 2, H // 2)); a = light.filter(ImageFilter.GaussianBlur(px / 26)); img = ImageChops.add(img, a)
        img = ImageChops.add(img, light.filter(ImageFilter.GaussianBlur(px / 9)))
    dr = ImageDraw.Draw(img); f = ImageFont.load_default(13)
    for s in labels:
        y, text = str(s).split('|'); dr.text((5, float(y) * px / 2 + 3), text, fill=(240, 225, 170), font=f, stroke_width=1, stroke_fill=(0, 0, 0))
    img.save(dst, optimize=True)
main(sys.argv[1], sys.argv[2])
