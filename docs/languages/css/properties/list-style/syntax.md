# `list-style` CSS property: Syntax

```css
/* type */
list-style: square;

/* image */
list-style: url("../img/shape.png");

/* position */
list-style: inside;

/* two values */
list-style: georgian outside;
list-style: url("img/pip.svg") inside;

/* three values */
list-style: lower-roman url("img/shape.png") outside;

/* Keyword value */
list-style: none;

/* Global values */
list-style: inherit;
list-style: initial;
list-style: revert;
list-style: revert-layer;
list-style: unset;
```

The `list-style` property is specified as one, two, or three values in any order. If `list-style-type` and `list-style-image` are both set, the `list-style-type` is used as a fallback if the image is unavailable.

### Values

- `list-style-type`
  - : A `<counter-style>`, `string`, or `none`. If omitted in the shorthand, it defaults to `disc`. See `list-style-type`.
- `list-style-image`
  - : An `image` or `none`. If omitted, it defaults to `none`. See `list-style-image`.
- `list-style-position`
  - : Either `inside` or `outside`. If omitted, it defaults to `outside`. See `list-style-position`.
- `none`
  - : No list style is used.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/list-style. Licence: CC BY-SA 2.5, code examples CC0.
