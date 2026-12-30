# `polygon()` CSS function: Syntax

```css
/* Coordinate list */
polygon(50% 2.4%, 34.5% 33.8%, 0% 38.8%, 25% 63.1%, 19.1% 97.6%)
polygon(0px 0px, 200px 100px, 0px 200px)
polygon(0% 0px, 100% 100px, 0px 100%)
polygon(0 0, 50% 1rem, 100% 2vw, calc(100% - 20px) 100%, 0 100%)

/* Coordinate list with fill-rule and/or round value */
polygon(nonzero, 0% 0%, 50% 50%, 0% 100%)
polygon(round 20px, 0% 0%, 50% 50%, 0% 100%)
polygon(evenodd round 2em, 0% 0%, 50% 50%, 0% 100%)
```

### Parameters

The `polygon()` function accepts an optional first parameter containing values that modify the polygon's appearance — a `fill-rule` keyword, the `round` keyword followed by a `length` value, or both. The first parameter's components are separated by spaces. The other parameters are space-separated x/y coordinate pairs of `length-percentage` values.

- [`<fill-rule>`](https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Attribute/fill-rule) (optional)
  - : A keyword equal to `nonzero` (the default) or `evenodd`, which specifies the algorithm used to fill the polygon shape.
- `round <length>` (optional)
  - : The `round` keyword specifies that the polygon should have rounded corners, and the accompanying `length` value specifies the radius of those corners.
- `length-percentage`
  - : Each vertex, or point, of the polygon is represented by a space-separated pair of `<length-percentage>` values defining the x/y coordinates of the vertex relative to the shape's [reference box](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Shapes/Using_shape-outside#the_reference_box).

### Return value

A `basic-shape` value.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/basic-shape/polygon. Licence: CC BY-SA 2.5, code examples CC0.
