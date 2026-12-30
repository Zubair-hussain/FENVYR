# `polygon()` CSS function: Description

You can create almost any shape with the `polygon()` function by specifying the x/y coordinates of its vertices, or points, as comma-separated pairs of `length-percentage` values:

<code>polygon(x<sub>1</sub> y<sub>1</sub>, x<sub>2</sub> y<sub>2</sub>, x<sub>3</sub> y<sub>3</sub>, x<sub>4</sub> y<sub>4</sub>, x<sub>n</sub> y<sub>n</sub>)</code>

Although only a single point is required to create a valid `polygon()` function value, at least 3 points are required to create a shape (a triangle). There is no upper limit on the number of points that can be specified. The shape is drawn through the specified points in the order they appear in the function, with a final line automatically being drawn between the last and first points to close the shape.

We could define the coordinates of a triangle shape like this:

| axis | point 1 | point 2 | point 3 |
| ---- | ------- | ------- | ------- |
| x    | 0%      | 100%    | 100%    |
| y    | 0%      | 0%      | 100%    |

We can apply those coordinates to the CSS `clip-path` property in a `polygon()` function as follows:

```css
clip-path: polygon(0% 0%, 100% 0%, 100% 100%);
```

This creates a triangle shape that covers half the area of its parent container by specifying the coordinates of three of its four corners: top-left (`0% 0%`), top-right (`100% 0%`), and bottom-right (`100% 100%`). If we assume a 200x200px container with a green background:

```html
<div class="box"></div>
```

```css
.box {
  width: 200px;
  height: 200px;
  background-color: green;
  clip-path: polygon(0% 0%, 100% 0%, 100% 100%);
}
```

### The effect of point order

The order in which you define the points can result in different shapes. For example, the following two `clip-path` declarations both use a `polygon()` function with X/Y coordinate pairs for the container's four corners, but in a different order.

```css
clip-path: polygon(0% 0%, 100% 0%, 100% 100%, 0% 100%);
clip-path: polygon(0% 0%, 100% 0%, 0% 100%, 100% 100%);
```

```html
<div class="box"></div>
<div class="box box2"></div>
```

```css
body {
  display: flex;
  gap: 20px;
}

.box {
  width: 200px;
  height: 200px;
  background-color: purple;
  clip-path: polygon(0% 0%, 100% 0%, 100% 100%, 0% 100%);
}

.box2 {
  clip-path: polygon(0% 0%, 100% 0%, 0% 100%, 100% 100%);
}
```

The first function draws a square, while the second draws an hourglass shape.

### Specifying polygon modifiers

The `polygon()` function accepts an optional first parameter modifying the rendering of the resulting shape. The parameter value can include either or both of the following, separated by spaces:

- A [`<fill-rule>`](https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Attribute/fill-rule) keyword equal to `nonzero` (the default) or `evenodd`, which specifies the algorithm used to fill the polygon shape. This only has an effect when the lines drawn between coordinate values overlap.
- The `round` keyword followed by a `length` value. This specifies that the polygon should have rounded corners, with the `<length>` value specifying the radius of those corners.

For example, we could expand upon the previous triangle example and add rounded corners:

```css
clip-path: polygon(round 20px, 0% 0%, 100% 0%, 100% 100%);
```

```html
<div class="box"></div>
```

```css
.box {
  width: 200px;
  height: 200px;
  background-color: green;
  clip-path: polygon(round 20px, 0% 0%, 100% 0%, 100% 100%);
}
```

This results in the same triangle shape, but with `20px` radius rounded corners:

> [!NOTE]
> In each case, the corner radius is clamped to ensure it is never larger than half of any line segment length. The maximum corner radius is clamped to the smaller of `tan(corner-angle/2) * (segment-length / 2)` evaluated against both line segments forming the corner. [The specification](https://drafts.csswg.org/css-shapes-1/#funcdef-basic-shape-polygon) contains further details for those interested.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/basic-shape/polygon. Licence: CC BY-SA 2.5, code examples CC0.
