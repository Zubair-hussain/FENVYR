# `mask` CSS property: Syntax

```css
/* Keyword value */
mask: none;

/* Image values */
mask: url("mask.png"); /* Raster image used as mask */
mask: url("masks.svg#star"); /* SVG used as mask */

/* Combined values */
mask: url("masks.svg#star") luminance; /* Luminance mask */
mask: url("masks.svg#star") 40px 20px; /* Mask positioned 40px from the top and 20px from the left */
mask: url("masks.svg#star") 0 0/50px 50px; /* Mask with a width and height of 50px */
mask: url("masks.svg#star") repeat-x; /* Horizontally-repeated mask */
mask: url("masks.svg#star") stroke-box; /* Mask extends to the inside edge of the stroke box */
mask: url("masks.svg#star") exclude; /* Mask combined with background using non-overlapping parts */

/* Multiple masks */
mask:
  url("masks.svg#star") left / 16px repeat-y,
  /* 16px-wide mask on the left side */ url("masks.svg#circle") right / 16px
    repeat-y; /* 16px-wide mask against right side */

/* Global values */
mask: inherit;
mask: initial;
mask: revert;
mask: revert-layer;
mask: unset;
```

### Values

- `<mask-layer>`
  - : One or more comma-separated mask layers, consisting of the following components:
    - `<mask-reference>`
      - : Sets the mask image source. See `mask-image`.
    - `<masking-mode>`
      - : Sets the masking mode of the mask image. See `mask-mode`.
    - `<position>`
      - : Sets the position of the mask image. See `mask-position`.
    - `<bg-size>`
      - : Sets the size of the mask image. See `mask-size`.
    - `<repeat-style>`
      - : Sets the repetition of the mask image. See `mask-repeat`.
    - `<geometry-box>`
      - : If only one `<geometry-box>` value is given, it sets both the `mask-origin` and `mask-clip` property values. If two `<geometry-box>` values are present, the first defines the `mask-origin` and the second defines the `mask-clip`.
    - `<geometry-box> | no-clip`
      - : Sets the area affected by the mask image. See `mask-clip`.
    - `<compositing-operator>`
      - : Sets the compositing operation used on the current mask layer. See `mask-composite`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/mask. Licence: CC BY-SA 2.5, code examples CC0.
