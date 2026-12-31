"""Draws the landscape of the footer, the tree and the print dots: python site/landscape.py"""
import math
import pathlib
import cv2
import numpy as np

here = pathlib.Path(__file__).parent / "art"; rng = np.random.default_rng(11); W = 2400
CREAM, CORAL, GREEN, BLUE, INK = (252, 239, 222), (243, 126, 92), (158, 175, 112), (92, 146, 208), (29, 34, 33)


def noise(h, w, size):
    """Smooth random values around 0, with spots of about the given size."""
    small = rng.standard_normal((h // size + 3, w // size + 3)).astype(np.float32)
    return cv2.resize(small, (w + 2 * size, h + 2 * size), interpolation=cv2.INTER_CUBIC)[size:size + h, size:size + w]


def cut(mask, wobble=5, dry=.16, soft=False):
    """Turns a clean shape into one that looks printed: uneven edges, and paper showing through."""
    h, w = mask.shape; y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    m = cv2.remap(mask.astype(np.float32), x + noise(h, w, 150 if soft else 46) * wobble + noise(h, w, 9) * (.5 if soft else 1.6), y + noise(h, w, 130 if soft else 40) * wobble + noise(h, w, 8) * (.5 if soft else 1.6), cv2.INTER_LINEAR)
    edge = cv2.GaussianBlur(m, (0, 0), 7); grain = noise(h, w, 3) * .5 + noise(h, w, 2) * .5
    m = m * (edge + grain * dry > .52)
    return cv2.GaussianBlur(m.astype(np.float32), (0, 0), .7)


def save(name, layers, h, quality=82):
    rgb, alpha = np.zeros((h, W, 3), np.float32), np.zeros((h, W), np.float32)
    for m, colour in layers:
        tone = np.array(colour[::-1], np.float32) + (noise(h, W, 2) * 3 + noise(h, W, 60) * 2)[..., None]
        rgb = rgb * (1 - m[..., None]) + tone * m[..., None]; alpha = m + alpha * (1 - m)
    rgb = np.where(alpha[..., None] > .02, rgb / np.maximum(alpha, .02)[..., None], np.array(layers[0][1][::-1], np.float32))
    cv2.imwrite(str(here / name), np.dstack([np.clip(rgb, 0, 255), alpha * 255]).astype(np.uint8), [cv2.IMWRITE_WEBP_QUALITY, quality])


def clouds(name, h, puffs, base, bars=()):
    m = np.zeros((h, W), np.uint8)
    for x, y, r in puffs: cv2.circle(m, (x, y), r, 1, -1)
    for x0, x1, y, t in base: cv2.line(m, (x0, y), (x1, y), 1, t, cv2.LINE_AA)
    for x0, x1, y, t in bars: cv2.line(m, (x0, y), (x1, y + 8), 0, t, cv2.LINE_AA)
    save(name, [(cut(m, 9, .1, True), CREAM)], h)


def leaves(m, x, y, r, n, size, lift=1.0):
    """A clump of short brush marks that point away from its middle."""
    for _ in range(n):
        a, d = rng.uniform(0, math.tau), r * math.sqrt(rng.uniform(0, 1)); px, py = x + math.cos(a) * d, y + math.sin(a) * d * lift; t = a + rng.normal(0, .7); s = size * rng.uniform(.6, 1.5)
        cv2.ellipse(m, (int(px), int(py)), (max(2, int(s)), max(1, int(s * .42))), math.degrees(t), 0, 360, 1, -1, cv2.LINE_AA)


def branch(m, x, y, a, length, thick, depth, ends):
    for _ in range(6):
        a += rng.normal(0, .09); nx, ny = x + math.cos(a) * length / 6, y - math.sin(a) * length / 6
        cv2.line(m, (int(x), int(y)), (int(nx), int(ny)), 1, max(1, int(thick)), cv2.LINE_AA); x, y, thick = nx, ny, thick * .95
    if depth == 0: ends.append((x, y)); return
    for k in ((-1, 1) if rng.random() < .75 else (-1, .1, 1)): branch(m, x, y, a + k * rng.uniform(.28, .62), length * rng.uniform(.68, .86), thick * .68, depth - 1, ends)


if __name__ == "__main__":
    clouds("clouds-far.webp", 700, [(1560, 470, 96), (1690, 520, 120), (1850, 560, 130), (2010, 600, 120), (2190, 640, 110), (2370, 640, 90)], [(1290, 1680, 520, 46), (1500, 2400, 660, 130), (1420, 1500, 400, 20)], [(1330, 1700, 566, 22)])
    clouds("clouds-near.webp", 760, [(60, 330, 150), (230, 300, 170), (400, 330, 150), (560, 470, 60), (820, 560, 70), (1000, 640, 90), (1240, 660, 80), (1500, 640, 110), (1760, 640, 90), (2050, 640, 110), (2320, 610, 140)],
           [(0, 640, 460, 80), (0, 960, 590, 90), (0, 2400, 720, 150), (300, 560, 70, 34), (720, 790, 210, 40)], [(410, 700, 480, 24), (880, 1120, 612, 20)])
    h = 620; coral, tree = np.zeros((h, W), np.uint8), np.zeros((h, W), np.uint8)
    for x in range(0, W, 26):
        big = 20 + 60 * max(0, math.sin((x - 1450) / 950 * math.pi / 1.6)) ** 1.5 if x > 1450 else 14 + 12 * abs(math.sin(x / 190)) * (x < 900 or x > 1000)
        leaves(coral, x, 545 - big * .75, big, int(12 + big * .75), 8, .85); cv2.ellipse(coral, (x, 566), (22, 16), 0, 0, 360, 1, -1)
    cv2.fillPoly(tree, [np.array([(398, 600), (408, 420), (330, 330), (346, 322), (418, 390), (424, 250), (438, 250), (440, 385), (520, 316), (534, 326), (452, 424), (470, 600)], np.int32)], 1)
    for _ in range(46):  # Round clumps make the crown, wider than it is high.
        a, d = rng.uniform(0, math.tau), math.sqrt(rng.uniform(0, 1)); leaves(tree, 430 + math.cos(a) * d * 210, 235 + math.sin(a) * d * 150, 44, 50, 10)
    save("trees.webp", [(cut(coral, 2, .3), CORAL), (cut(tree, 2, .3), BLUE)], h)
    h = 520; ground, rows = np.zeros((h, W), np.uint8), np.zeros((h, W), np.uint8); xs = np.arange(0, W + 1, 20); top = 70 + 34 * np.sin(xs / 520 + 1.2) + 22 * np.sin(xs / 1300)
    cv2.fillPoly(ground, [np.array([*zip(xs, top), (W, h), (0, h)], np.int32)], 1)
    for k in range(-16, 17):  # The furrows run to one far point on each side.
        for vx, vy, side in ((900, 96, -1), (1500, 90, 1)):
            x1 = vx + side * (260 + abs(k) * 210) if k * side > 0 or k == 0 else None
            if x1 is None: continue
            cv2.fillPoly(rows, [np.array([(vx + side * abs(k) * 26, vy + 22), (x1, h), (x1 + side * (46 + abs(k) * 5), h)], np.int32)], 1)
    save("ground.webp", [(cut(ground, 4), GREEN), (cut(rows * ground, 3, .34), CREAM)], h)
    # The bare tree behind the slips of paper, in grainy grey.
    m = np.zeros((1500, W), np.uint8); branch(m, 1250, 1500, math.pi / 2 + .02, 400, 170, 7, []); grey = cut(m, 6, .2); speck = (noise(1500, W, 2) > -.9)
    cv2.imwrite(str(here / "tree.webp"), np.dstack([np.full((1500, W, 3), (196, 200, 199), np.uint8), (grey * (.62 + .38 * speck) * 255).astype(np.uint8)]), [cv2.IMWRITE_WEBP_QUALITY, 60])
    # Print dots: a mask that starts sparse and ends solid. Any colour can shine through it.
    cell, h = 8, 480; ny, nx = h // cell, W // cell; img = np.zeros((h, W), np.uint8)
    hill = noise(ny, nx, 40) * .07 + noise(ny, nx, 90) * .07 + noise(ny, nx, 3) * .06
    for j in range(ny):
        for i in range(nx):
            v = np.clip(((j + .5) / ny - .08) * 1.12 + hill[j, i], 0, 1) ** 1.25; s = int(round(v * cell))
            if s: x, y = i * cell + (cell - s) // 2, j * cell + (cell - s) // 2; img[y:y + s, x:x + s] = 255
    a = (img > 0).astype(np.uint8); from PIL import Image
    pic = Image.fromarray(a, "P"); pic.putpalette([0, 0, 0, 0, 0, 0]); pic.save(here / "dots.png", transparency=0, optimize=True, bits=1)
    cv2.imwrite(str(here / "grain.webp"), np.dstack([np.zeros((256, 256, 3), np.uint8), np.clip(rng.normal(9, 9, (256, 256)), 0, 40).astype(np.uint8)]), [cv2.IMWRITE_WEBP_QUALITY, 70])
