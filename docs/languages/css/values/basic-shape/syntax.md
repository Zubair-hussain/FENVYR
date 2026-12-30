# `<basic-shape>` CSS type: Syntax

```plain
<basic-shape> = <basic-shape-rect> | <circle()> | <ellipse()> |  <polygon()> | <path()> | <shape()>
```

### Values

The `<basic-shape>` data type is defined using a data type or function chosen from the following list:

- `<basic-shape-rect>`
  - : One of three rectangle functions: `inset()`, `rect()`, or `xywh()`.

- `circle()`
  - : A circle specified as a `<radial-size>` defining the circle's radius and an optional `<position>` defining the center of the circle.

- `ellipse()`
  - : An ellipse specified by two `<radial-size>` values defining the horizontal and vertical radii and an optional `<position>` defining the center of the ellipse.

- `polygon()`
  - : A polygon specified by a set of comma-separated coordinate pairs, optionally preceded by a `fill-rule`, a corner-rounding parameter, or both.

- `path()`
  - : A custom shape specified by a quoted SVG path definition, optionally preceded by a `fill-rule`.

- `shape()`
  - : A custom shape starting `from` a coordinate pair, followed by a series of shape commands, optionally preceded by a `fill-rule`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/basic-shape. Licence: CC BY-SA 2.5, code examples CC0.
