# `border-image` CSS property: Syntax

```css
/* source | slice */
border-image: linear-gradient(red, blue) 27;

/* source | slice | repeat */
border-image: url("/images/border.png") 27 space;

/* source | slice | width */
border-image: linear-gradient(red, blue) 27 / 35px;

/* source | slice | width | outset | repeat */
border-image: url("/images/border.png") 27 23 / 50px 30px / 1rem round space;

/* Global values */
border-image: inherit;
border-image: initial;
border-image: revert;
border-image: revert-layer;
border-image: unset;
```

The `border-image` property may be specified with anywhere from one to five of the values listed below.

> [!NOTE]
> If the [computed value](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Property_value_processing#computed_value) of `border-image-source` is `none`, or if the image cannot be displayed, the `border-style` will be displayed instead.

### Values

- `<'border-image-source'>`
  - : The source image. See `border-image-source`.
- `<'border-image-slice'>`
  - : The dimensions for slicing the source image into regions. Up to four values may be specified. See `border-image-slice`.
- `<'border-image-width'>`
  - : The width of the border image. Up to four values may be specified. See `border-image-width`.
- `<'border-image-outset'>`
  - : The distance of the border image from the element's outside edge. Up to four values may be specified. See `border-image-outset`.
- `<'border-image-repeat'>`
  - : Defines how the edge regions of the source image are adjusted to fit the dimensions of the border image. Up to two values may be specified. See `border-image-repeat`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/border-image. Licence: CC BY-SA 2.5, code examples CC0.
