# `clip-path` CSS property: Syntax

```css
/* Keyword value */
clip-path: none;

/* <clip-source> values */
clip-path: url("resources.svg#c1");

/* <geometry-box> values */
clip-path: margin-box;
clip-path: border-box;
clip-path: padding-box;
clip-path: content-box;
clip-path: fill-box;
clip-path: stroke-box;
clip-path: view-box;

/* <basic-shape> values */
clip-path: inset(100px 50px);
clip-path: circle(50px at 0 100px);
clip-path: ellipse(50px 60px at 10% 20%);
clip-path: polygon(50% 0%, 100% 50%, 50% 100%, 0% 50%);
clip-path: path(
  "M0.5,1 C0.5,1,0,0.7,0,0.3 A0.25,0.25,1,1,1,0.5,0.3 A0.25,0.25,1,1,1,1,0.3 C1,0.7,0.5,1,0.5,1 Z"
);
clip-path: rect(5px 5px 160px 145px round 20%);
clip-path: shape(from 0% 0%, line to 100% 0%, line to 50% 100%, close);
clip-path: xywh(0 5px 100% 75% round 15% 0);

/* Box and shape values combined */
clip-path: padding-box circle(50px at 0 100px);

/* Global values */
clip-path: inherit;
clip-path: initial;
clip-path: revert;
clip-path: revert-layer;
clip-path: unset;
```

The `clip-path` property is specified as one or a combination of the values listed below.

### Values

- `<clip-source>`
  - : A `&lt;url&gt;` referencing an [SVG](https://developer.mozilla.org/en-US/docs/Web/SVG) `<clipPath>` element.
- `basic-shape`
  - : A shape whose size and position is defined by the `<geometry-box>` value. If no geometry box is specified, the `border-box` will be used as the reference box. One of:
    - `inset()`
      - : Defines an inset rectangle.
    - `circle()`
      - : Defines a circle using a radius and a position.
    - `ellipse()`
      - : Defines an ellipse using two radii and a position.
    - `polygon()`
      - : Defines a polygon using an SVG filling rule and a set of vertices.
    - `path()`
      - : Defines a shape using an optional SVG filling rule and an SVG path definition.
    - `rect()`
      - : Defines a rectangle using the specified distances from the edges of the reference box.
    - `shape()`
      - : Defines a shape using an optional SVG filling rule and shape commands for lines, curves, and arcs.
    - `xywh()`
      - : Defines a rectangle using the specified distances from the top and left edges of the reference box and the specified width and height of the rectangle.

- `<geometry-box>`
  - : If specified in combination with a `<basic-shape>`, this value defines the reference box for the basic shape. If specified by itself, it causes the edges of the specified box, including any corner shaping (such as a `border-radius`), to be the clipping path. The geometry box can be one of the following values:
    - `margin-box`
      - : Uses the [margin box](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Shapes/From_box_values#margin-box) as the reference box.
    - `border-box`
      - : Uses the [border box](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Shapes/From_box_values#border-box) as the reference box.
    - `padding-box`
      - : Uses the [padding box](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Shapes/From_box_values#padding-box) as the reference box.
    - `content-box`
      - : Uses the [content box](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Shapes/From_box_values#content-box) as the reference box.
    - `fill-box`
      - : Uses the object bounding box as the reference box.
    - `stroke-box`
      - : Uses the stroke bounding box as the reference box.
    - `view-box`
      - : Uses the nearest SVG viewport as the reference box. If a `viewBox` attribute is specified for the element creating the SVG viewport, the reference box is positioned at the origin of the coordinate system established by the `viewBox` attribute and the dimension of the size of the reference box is set to the width and height values of the `viewBox` attribute.

- `none`
  - : No clipping path is created.

> [!NOTE]
> A computed value other than **`none`** results in the creation of a new [stacking context](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Positioned_layout/Stacking_context) the same way that CSS `opacity` does for values other than `1`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/clip-path. Licence: CC BY-SA 2.5, code examples CC0.
