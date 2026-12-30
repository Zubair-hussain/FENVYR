# Using CSS transforms

By modifying the coordinate space, **CSS transforms** change the shape and position of the affected content without disrupting the normal document flow. This guide provides an introduction to using transforms.

CSS transforms are implemented using a set of CSS properties that let you apply affine linear transformations to HTML elements. These transformations include rotation, skewing, scaling, and translation both in the plane and in the 3D space.

> [!WARNING]
> Only transformable elements can be `transform`ed; that is, all elements whose layout is governed by the CSS [box model](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Box_model) except for: [non-replaced inline boxes](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Display/Visual_formatting_model#inline-level_and_block-level_boxes), [table-column boxes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/col), and [table-column-group boxes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/colgroup).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Transforms/Using. Licence: CC BY-SA 2.5, code examples CC0.
