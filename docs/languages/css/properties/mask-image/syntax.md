# `mask-image` CSS property: Syntax

```css
/* Keyword value */
mask-image: none;

/* <mask-source> value */
mask-image: url("masks.svg#mask1");

/* <image> values */
mask-image: linear-gradient(black, transparent);
mask-image: image(url("mask.png"), skyblue);

/* Multiple values */
mask-image: url("mask.png"), linear-gradient(black 25%, transparent 35%);

/* Global values */
mask-image: inherit;
mask-image: initial;
mask-image: revert;
mask-image: revert-layer;
mask-image: unset;
```

### Values

- `none`
  - : This keyword is interpreted as a transparent black image layer.

- `<mask-source>`
  - : A `&lt;url&gt;` reference to a `<mask>` or to a CSS image.

- `image`
  - : An image value used as a mask image layer.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/mask-image. Licence: CC BY-SA 2.5, code examples CC0.
