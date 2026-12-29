"""Repaints a picture in oil, in the colours of the page: python site/paint.py IN OUT [WIDTH] [--keep]

Large strokes come first and smaller ones only where the picture still differs, the way a painter works
(after Aaron Hertzmann, "Painterly Rendering with Curved Brush Strokes", 1998). --keep leaves the colours alone.
"""
import sys
import cv2
import numpy as np

args = [a for a in sys.argv[1:] if a != "--keep"]
src, out, width = args[0], args[1], int(args[2]) if len(args) > 2 else 1600
im = cv2.imread(src); im = cv2.resize(im, (width, round(im.shape[0] * width / im.shape[1])), interpolation=cv2.INTER_CUBIC if im.shape[1] < width else cv2.INTER_AREA)
H, W = im.shape[:2]; rng = np.random.default_rng(3)

if "--keep" not in sys.argv:
    # Shadows go to deep maroon and sea green, middle tones to rust, lights to amber and cream.
    f = im.astype(np.float32) / 255; b, g, r = cv2.split(f); light = .114 * b + .587 * g + .299 * r; warm = np.clip((r - b) * 1.6 + .5, 0, 1)
    at = [0, .16, .36, .6, .82, 1]
    ramp = lambda c: np.dstack([np.interp(light, at, [x[k] / 255 for x in c]) for k in (2, 1, 0)])
    hot, cold = ramp([(28, 7, 5), (84, 24, 12), (168, 74, 34), (222, 142, 72), (246, 204, 140), (255, 240, 212)]), ramp([(22, 14, 12), (46, 48, 40), (88, 110, 90), (150, 158, 126), (214, 204, 168), (252, 238, 214)])
    m = cv2.GaussianBlur(warm, (0, 0), 3)[..., None]; graded = hot * m + cold * (1 - m)
    im = (np.clip(graded * .68 + f * .32, 0, 1) * 255).astype(np.uint8)

canvas = np.full_like(im, (18, 30, 62)); height = np.zeros((H, W), np.float32); s = width / 1600
for radius, limit, reach in ((26, 0, 11), (13, 20, 11), (6, 24, 10), (3, 30, 8)):
    R = max(2, round(radius * s)); ref = cv2.GaussianBlur(im, (0, 0), R * .5); grey = cv2.cvtColor(ref, cv2.COLOR_BGR2GRAY).astype(np.float32)
    # The strokes follow the shapes: the direction is smoothed so that they flow together.
    gx, gy = cv2.Sobel(grey, cv2.CV_32F, 1, 0), cv2.Sobel(grey, cv2.CV_32F, 0, 1)
    xx, yy, xy = (cv2.GaussianBlur(v, (0, 0), R * 1.6) for v in (gx * gx, gy * gy, gx * gy)); angle = .5 * np.arctan2(2 * xy, xx - yy) + np.pi / 2; tx, ty = np.cos(angle), np.sin(angle)
    diff = cv2.blur(np.linalg.norm(ref.astype(np.float32) - canvas, axis=2), (R, R)); step = max(2, round(R * .9))
    spots = [(x, y) for y in range(0, H, step) for x in range(0, W, step)]; rng.shuffle(spots)
    for x, y in spots:
        if diff[y, x] < limit: continue
        px, py = x + rng.uniform(-R, R) * .6, y + rng.uniform(-R, R) * .6; c = ref[y, x].astype(float); path, dx, dy = [(px, py)], 0., 0.
        for k in range(reach):
            i, j = int(np.clip(py, 0, H - 1)), int(np.clip(px, 0, W - 1))
            if k > 3 and np.abs(ref[i, j] - c).sum() > np.abs(ref[i, j] - canvas[i, j].astype(float)).sum() + 30: break
            nx, ny = tx[i, j], ty[i, j]
            if dx * nx + dy * ny < 0: nx, ny = -nx, -ny
            dx, dy = .5 * dx + .5 * nx, .5 * dy + .5 * ny; l = np.hypot(dx, dy) or 1; px += dx / l * R * .8; py += dy / l * R * .8; path.append((px, py))
        pts = np.round(np.array(path) * 8).astype(np.int32).reshape(-1, 1, 2); tone = c * rng.uniform(.93, 1.07) + rng.uniform(-5, 5, 3)
        cv2.polylines(canvas, [pts], False, tuple(float(v) for v in np.clip(tone, 0, 255)), R * 2 - 1, cv2.LINE_AA, 3)
        cv2.polylines(height, [pts], False, float(rng.uniform(.3, 1)), R * 2 - 1, cv2.LINE_AA, 3)

# Thick paint catches a little light, and the weave of the canvas shows through.
gx, gy = cv2.Sobel(height, cv2.CV_32F, 1, 0), cv2.Sobel(height, cv2.CV_32F, 0, 1); Y, X = np.mgrid[0:H, 0:W]
relief = np.clip((-gx - gy) * .075, -.11, .13) + (np.sin(X * 1.9) + np.sin(Y * 1.9)) * .007
cv2.imwrite(out, np.clip(cv2.GaussianBlur(canvas, (0, 0), .6).astype(np.float32) * (1 + relief[..., None]), 0, 255).astype(np.uint8), [cv2.IMWRITE_JPEG_QUALITY, 86])
