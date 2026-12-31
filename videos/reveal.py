"""Turns the picture of the terminal into a film: python videos/reveal.py
docs/terminal.png shows a real run. Its lines appear in order; the waiting is shortened."""
import pathlib, subprocess
from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parent.parent; ART = ROOT / "site" / "art"
src = Image.open(ROOT / "docs" / "terminal.png").convert("RGB"); W, H = src.width // 2 * 2, src.height // 2 * 2; back = src.getpixel((5, 5)); FPS = 30
steps, t = [(54, .9)], 1.8  # (how far down the picture is shown, when)
for top, end in ((82, 336), (362, 616), (642, 896), (922, 1062), (1090, 1120)):
    y = top
    while y < end: y = min(end, y + 28); steps.append((y, t)); t += .045
    t += .95
total = t + 3
ff = subprocess.Popen(["ffmpeg", "-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{W}x{H}", "-r", str(FPS), "-i", "-", "-c:v", "libx264", "-preset", "slow", "-crf", "24", "-pix_fmt", "yuv420p", "-movflags", "+faststart", str(ART / "terminal-live.mp4")], stdin=subprocess.PIPE)
for f in range(int(total * FPS)):
    now = f / FPS; o = Image.new("RGB", (W, H), back); o.paste(src.crop((0, 1140, W, H)), (0, 1140)); g = ImageDraw.Draw(o)
    if now < .9:  # the command is typed into the box
        g.rectangle((48, 1172, 900, 1202), fill=back); n = min(4, int(now / .16)); x = 52 + n * 12
        if n: o.paste(src.crop((52, 28, x + 1, 50)), (52, 1176)); g.rectangle((52, 1176, 52, 1176), fill=back)
        g.rectangle((x + 2, 1174, x + 12, 1200), fill=(230, 230, 230))
    else:
        shown = max(y for y, when in steps if when <= now); o.paste(src.crop((0, 0, W, shown)), (0, 0))
        if shown < 1090 and int(now * 2) % 2: g.ellipse((29, shown + 40, 39, shown + 50), fill=(217, 119, 60))
    ff.stdin.write(o.tobytes())
ff.stdin.close(); assert ff.wait() == 0; print(f"{total:.1f} s, {(ART / 'terminal-live.mp4').stat().st_size} bytes")
