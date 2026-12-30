# `corner-shape` CSS property: Description

The `corner-shape` property is used to modify the shape of rounded corners created by the `border-radius` property and its associated longhands. Already-rounded corners can be further customized in terms of the degree of rounding applied to them, allowing the creation of, for example, beveled, notched, and squircle corners. Borders, outlines, shadows, and background effects applied to the container will follow the defined corner shape.

If a `border-radius` is not applied to a container, or the `border-radius` resolves to `0`, `corner-shape` will have no effect.

The `corner-shape` shorthand property and its associated [`corner-*-shape` shorthands and longhands](#corner--shape_shorthands_and_longhands) accept one to four `&lt;corner-shape-value>` values. Each is specified directly as a `superellipse()` function or a keyword describing a common shape. Each keyword is equivalent to a specific `superellipse()` value.

The default (initial) value of `corner-shape` is `round`, which gives the same effect as using `border-radius` on its own, without `corner-shape`. There is also a keyword value `square`, which gives the same effect as default square corners, effectively removing any `border-radius` applied. The `bevel` value has the effect of drawing a straight line between the two ends of a `border-radius`.

Different `corner-shape` values can be smoothly animated between, as the `superellipse()` equivalents of the keyword values are used as interpolation values.

The `corner-shape` shorthand is especially useful when you want all four borders to be the same, or you want to set different values using a single declaration. To set only one or two corner shapes at a time, use the `corner-*-shape` shorthands and longhands.

### `corner-*-shape` shorthands and longhands

The `corner-shape` shorthand defines the shapes of all four corners in one declaration.

To set only one corner shape at a time, use the corner shape longhands:

- Physical longhand corner shape properties:
  - `corner-bottom-left-shape`
  - `corner-bottom-right-shape`
  - `corner-top-left-shape`
  - `corner-top-right-shape`
- Logical longhand corner shape properties:
  - `corner-start-start-shape`
  - `corner-start-end-shape`
  - `corner-end-start-shape`
  - `corner-end-end-shape`

To set two corner shapes at a time, use the side shorthands:

- Physical side shorthand properties:
  - `corner-top-shape`
  - `corner-right-shape`
  - `corner-bottom-shape`
  - `corner-left-shape`
- Logical side shorthand properties:
  - `corner-block-start-shape`
  - `corner-block-end-shape`
  - `corner-inline-start-shape`
  - `corner-inline-end-shape`

### Constraining opposite corner shape radii

When opposite corners have `border-radius` and `corner-shape` values set that would cause the shapes to overlap, the browser constrains the values to prevent the overlap.

For example, the following values would cause the top-left and bottom-right corners to overlap, therefore the browser adjusts the first `border-radius` component to a value that avoids this.

```css
div {
  width: 480px;
  height: 200px;
  background-color: goldenrod;
  border-radius: 80% 20px;
  corner-shape: scoop;
}
```

### Properties that follow `corner-shape`

The following properties all follow the shape of the corner when set on the container:

- `background-color`
- `background-image`
- `border`
- `outline`
- `box-shadow`
- `overflow`
- `backdrop-filter`

See [Demonstration of properties that follow the `corner-shape`](#demonstration_of_properties_that_follow_the_corner-shape) for some examples.

### Interaction with `border-shape`

The `corner-shape` property has no effect when the `border-shape` property is set on an element. This is because `border-shape` is incompatible with `border-radius`: when `border-shape` is set, any specified `border-radius` is ignored; `corner-shape` depends on `border-radius` and therefore has no effect either.

If you want to use shaped corners in a `border-shape`, you will have to draw them directly as part of the shape.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/corner-shape. Licence: CC BY-SA 2.5, code examples CC0.
