# `fill` CSS property: Syntax

```css
/* Keyword values */
fill: none;
fill: context-fill;
fill: context-stroke;

/* <color> values */
fill: red;
fill: hsl(120deg 75% 25% / 60%);

/* <url> values */
fill: url("#gradientElementID");
fill: url("star.png");

/* <url> with fallback */
fill: url("#gradientElementID") blue;
fill: url("star.png") none;

/* Global values */
fill: inherit;
fill: initial;
fill: revert;
fill: revert-layer;
fill: unset;
```

### Values

This property is specified as a single value from the following list or as two values when using `<url>`:

- `none`
  - : No `fill` is painted; the areas inside the stroke, if any, are transparent.

- `context-fill`
  - : Uses the paint value of `fill` from a context element.

- `context-stroke`
  - : Uses the paint value of `stroke` from a context element.

- `&lt;color>`
  - : The color of the fill as any valid CSS `&lt;color>` value.

- `<url>`
  - : A URL reference to an SVG paint server element, such as a `<linearGradient>`, `<radialGradient>`, or `<pattern>`. The resource reference can optionally be followed by a `<color>` or `none`, which will be used as a fallback if the referenced paint server doesn't resolve.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/fill. Licence: CC BY-SA 2.5, code examples CC0.
