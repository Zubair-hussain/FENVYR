"""Draws junk.svg, the pile of old machines behind the missing page. Run: python site/art/junk.py"""
import pathlib
import random

INK, FILLS, GLASS = "#265c5f", ["#fbfaf7", "#c4dbd9", "#f2f0ec", "#d5d6d1"], "#265c5f"
random.seed(404)


def rect(x, y, w, h, fill, r=4):
    return f'<rect x="{x:.0f}" y="{y:.0f}" width="{w:.0f}" height="{h:.0f}" rx="{r}" fill="{fill}"/>'


def circle(x, y, r, fill):
    return f'<circle cx="{x:.0f}" cy="{y:.0f}" r="{r:.0f}" fill="{fill}"/>'


def box(w, h, d, fill):
    """A case seen from the front, with its top and right side."""
    x, y = -w / 2, -h / 2
    return (f'<path d="M{x:.0f} {y:.0f}l{d} {-d}h{w:.0f}l{-d} {d}z" fill="{fill}"/>'
            f'<path d="M{x + w:.0f} {y:.0f}l{d} {-d}v{h:.0f}l{-d} {d}z" fill="#b7c2bf"/>' + rect(x, y, w, h, fill))


def monitor(f):
    return (box(130, 108, 26, f) + rect(-52, -42, 104, 74, f, 8) + rect(-44, -35, 88, 60, GLASS, 10)
            + rect(22, 40, 26, 6, INK, 1) + circle(-44, 43, 4, f))


def keyboard(f):
    keys = "".join(rect(-84 + c * 17 + r * 4, -18 + r * 13, 14, 10, "#fbfaf7", 2) for r in range(3) for c in range(9))
    return box(190, 52, 16, f) + keys + rect(-50, 20, 92, 5, "#fbfaf7", 2)


def tower(f):
    vents = "".join(f'<path d="M-30 {y}h60"/>' for y in range(10, 62, 8))
    return box(84, 150, 22, f) + rect(-32, -62, 64, 16, f) + rect(-32, -38, 64, 16, f) + circle(20, -10, 6, INK) + vents


def speaker(f):
    return box(96, 120, 20, f) + circle(0, 18, 34, f) + circle(0, 18, 22, GLASS) + circle(0, -36, 13, f) + circle(0, -36, 6, INK)


def deck(f):
    dials = "".join(circle(20 + i * 22, 6, 8, f) for i in range(3))
    return box(170, 62, 20, f) + rect(-74, -18, 70, 22, GLASS) + rect(-74, 12, 70, 6, f, 2) + dials + rect(10, -20, 62, 8, f, 2)


def fridge(f):
    return box(100, 170, 24, f) + '<path d="M-50 -30h100M-36 -68v26M-36 -18v44"/>'


def hand(x, y):
    fingers = "".join(f'<path d="M{a} {b}L{c} {d}"/>' for a, b, c, d in
                      [(-20, -8, -66, -38), (-14, -22, -38, -96), (0, -26, -2, -112), (14, -22, 30, -100), (22, -6, 56, -68)])
    arm = '<path d="M-17 4C-20 60-8 130-4 190H34C30 130 24 60 24 0z" stroke="none"/>'
    return (f'<g transform="translate({x} {y})" fill="{INK}" stroke="{INK}" stroke-width="17" stroke-linecap="round">'
            f'{fingers}{arm}<ellipse cx="3" cy="-6" rx="28" ry="26"/></g>')


def main():
    kinds = [monitor, keyboard, tower, speaker, deck, fridge]
    pile = []
    for row, y in enumerate(range(400, 900, 62)):
        for x in range(-40 + row % 2 * 55, 1700, 118):
            # The pile dips in the middle so the calculator has room.
            lift = -70 if (x < 330 or x > 1270) else 0
            item = random.choice(kinds)(random.choice(FILLS))
            pile.append((row, f'<g transform="translate({x + random.randint(-30, 30)} {y + lift + random.randint(-26, 26)}) '
                              f'rotate({random.randint(-34, 34)}) scale({random.uniform(.82, 1.12):.2f})">{item}</g>'))
    back = "".join(s for row, s in pile if row < 2)
    front = "".join(s for row, s in pile if row >= 2)
    svg = ('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 900" preserveAspectRatio="xMidYMax slice">'
           f'<g stroke="{INK}" stroke-width="2.5" stroke-linejoin="round">{back}</g>{hand(250, 215)}'
           f'<g stroke="{INK}" stroke-width="2.5" stroke-linejoin="round">{front}</g></svg>\n')
    pathlib.Path(__file__).with_name("junk.svg").write_text(svg, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
