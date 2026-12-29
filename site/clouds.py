"""Paints the cloud layers of the page: python site/clouds.py  (writes site/clouds.webp)"""
import pathlib
import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter, map_coordinates, zoom

W, H, rng = 1800, 675, np.random.default_rng(11)
Y, X = np.mgrid[0:H, 0:W].astype(np.float32)


def noise(size, seed, octaves=5):
    """Soft random texture between -1 and 1."""
    r, out = np.random.default_rng(seed), np.zeros((H, W), np.float32)
    for o in range(octaves):
        s = max(2, size / 2**o); n = r.standard_normal((int(H / s) + 4, int(W / s) + 4))
        out += zoom(n, (H / (n.shape[0] - 3), W / (n.shape[1] - 3)), order=3)[:H, :W] * 0.55**o
    return out / np.abs(out).max()


# The heads of the clouds: high at both sides, low in the middle, so a title can stand between them.
def crest(x):
    u = x / W
    return H * (.7 - .5 * np.abs(2 * u - 1) ** 1.6 + .045 * np.sin(u * 13 + 1) + .03 * np.sin(u * 29))


colour, alpha = np.zeros((H, W, 3), np.float32), np.zeros((H, W), np.float32)
warp, fine = (noise(130, 1), noise(130, 2)), (noise(34, 3, 4), noise(34, 4, 4))
wx, wy = X + warp[0] * 26 + fine[0] * 12, Y + warp[1] * 26 + fine[1] * 12
ramp_at = np.array([0, .25, .48, .68, .86, 1])
ramp = np.array([[47, 8, 5], [66, 17, 9], [104, 38, 20], [156, 74, 42], [207, 124, 80], [240, 182, 136]], np.float32)


def puff(x, y, r, bright, soft):
    x0, x1, y0, y1 = max(0, int(x - r * 1.3 - 40)), min(W, int(x + r * 1.3 + 40)), max(0, int(y - r * 1.3 - 40)), min(H, int(y + r * 1.3 + 40))
    if x0 >= x1 or y0 >= y1: return
    s = np.s_[y0:y1, x0:x1]; dx, dy = (wx[s] - x) / r, (wy[s] - y) / r; d = np.sqrt(dx * dx + dy * dy)
    side = np.clip((W / 2 - x) / (W / 2) * 1.2, -.7, .7)  # lit from the sunset in the middle
    light = .5 + .5 * (dx * side - dy * .8) / np.maximum(d, .3) * np.clip(d, 0, 1) ** .8
    t = np.clip(np.clip(light, 0, 1) ** 1.7 * bright + warp[0][s] * .16 + fine[1][s] * .07, 0, 1)
    c = np.stack([np.interp(t, ramp_at, ramp[:, k]) for k in range(3)], -1)
    a = np.clip((1 - d) * r / soft, 0, 1); a = a * a * (3 - 2 * a) * np.clip(1.3 - np.clip(dy + .1, 0, 2) * 1.5, 0, 1); a = a[..., None]
    colour[s] = colour[s] * (1 - a) + c * a; alpha[s] = alpha[s] + (1 - alpha[s]) * a[..., 0]


# Three banks from the back to the front. Each cloud is a big body with small heads round its top.
for bank in range(3):
    xs = np.linspace(-60, W + 60, 11 - bank) + rng.uniform(-50, 50, 11 - bank); rng.shuffle(xs)
    for x in xs:
        r = rng.uniform(100, 175); y = crest(np.clip(x, 0, W)) + r * .85 + bank * 95 + rng.uniform(-20, 20); bright = 1.02 - .2 * bank
        heads = [(x + np.cos(a) * r * .8, y + np.sin(a) * r * .72, r * rng.uniform(.3, .55)) for a in rng.uniform(-np.pi * 1.02, .02 * np.pi, 13)]
        for hx, hy, hr in sorted(heads, key=lambda h: h[1]): puff(hx, hy, hr, bright * rng.uniform(.82, 1.02), 16)
        puff(x, y + r * .14, r * .92, bright * .74, 70)
        for a in rng.uniform(-np.pi * .95, -.05 * np.pi, 5): puff(x + np.cos(a) * r * .45, y + np.sin(a) * r * .3, r * rng.uniform(.22, .38), bright * .8, 30)

# Below the heads the layer is solid, and ends in the colour of the page.
floor = np.clip((Y - crest(X) - 110) / 120, 0, 1); floor = floor * floor * (3 - 2 * floor)
base = np.array([47, 8, 5], np.float32); k = np.maximum(alpha, 1e-4)[..., None]
colour = np.where(alpha[..., None] > 0, colour / np.maximum(k, .001), base) * alpha[..., None] + base * (1 - alpha[..., None])
alpha = np.maximum(alpha, floor)
end = np.clip((Y - H * .6) / (H * .36), 0, 1)[..., None]; end = end * end * (3 - 2 * end); colour = colour * (1 - end) + base * end

# Brush strokes: every point takes its colour from a short walk along the flow of the paint.
g = gaussian_filter(colour.mean(-1), 6); gy, gx = np.gradient(g); l = np.hypot(gx, gy) + 1e-3; fx, fy = -gy / l, gx / l
fx, fy = gaussian_filter(fx, 5), gaussian_filter(fy, 5); grain = np.random.default_rng(5).standard_normal((H, W)).astype(np.float32)
total, strokes, px, py = np.zeros_like(colour), np.zeros((H, W), np.float32), X.copy(), Y.copy()
for i in range(12):
    at = [py, px]; total += np.stack([map_coordinates(colour[..., k], at, order=1, mode="nearest") for k in range(3)], -1); strokes += map_coordinates(grain, at, order=1, mode="nearest")
    px += 1.5 * map_coordinates(fx, at, order=1, mode="nearest"); py += 1.5 * map_coordinates(fy, at, order=1, mode="nearest")
colour = total / 12; strokes = gaussian_filter(strokes / 12, .8)
colour = np.clip(colour * (1 + strokes[..., None] * .22 * (1 - end)), 0, 255)
out = np.dstack([colour, alpha * 255]).round().astype(np.uint8)
Image.fromarray(out, "RGBA").save(pathlib.Path(__file__).with_name("clouds.webp"), quality=86, method=5)
