# `scroll-snap-type` CSS property: Syntax

```css
/* No snapping */
scroll-snap-type: none;

/* Keyword values for snap axes */
scroll-snap-type: x;
scroll-snap-type: y;
scroll-snap-type: block;
scroll-snap-type: inline;
scroll-snap-type: both;

/* Optional keyword values for snap strictness */
/* mandatory | proximity */
scroll-snap-type: x mandatory;
scroll-snap-type: y proximity;
scroll-snap-type: both mandatory;

/* Global values */
scroll-snap-type: inherit;
scroll-snap-type: initial;
scroll-snap-type: revert;
scroll-snap-type: revert-layer;
scroll-snap-type: unset;
```

### Values

This property is specified as one or two of the following keyword values:

- `none`
  - : When the visual viewport of this scroll container is scrolled, it must ignore snap points.
- `x`
  - : The scroll container snaps to snap positions in its horizontal axis only.
- `y`
  - : The scroll container snaps to snap positions in its vertical axis only.
- `block`
  - : The scroll container snaps to snap positions in its block axis only.
- `inline`
  - : The scroll container snaps to snap positions in its inline axis only.
- `both`
  - : The scroll container snaps to snap positions in both of its axes independently (potentially snapping to different elements in each axis).
- `mandatory`
  - : The visual viewport of this scroll container must snap to a snap position if it isn't currently scrolled.
- `proximity`
  - : The visual viewport of this scroll container may snap to a snap position if it isn't currently scrolled. The user agent decides if it snaps or not based on scroll parameters. This is the default snap strictness if any snap axis is specified.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/scroll-snap-type. Licence: CC BY-SA 2.5, code examples CC0.
