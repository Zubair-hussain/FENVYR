# CanvasRenderingContext2D: arcTo() method: Syntax

```js
arcTo(x1, y1, x2, y2, radius)
```

### Parameters

- `x1`
  - : The x-axis coordinate of the first control point.
- `y1`
  - : The y-axis coordinate of the first control point.
- `x2`
  - : The x-axis coordinate of the second control point.
- `y2`
  - : The y-axis coordinate of the second control point.
- `radius`
  - : The arc's radius. Must be non-negative.

#### Usage notes

Assume <em>P<sub>0</sub></em> is the point on the path when `arcTo()` is called, <em>P<sub>1</sub></em> = (`x1`, `y1`) and <em>P<sub>2</sub></em> = (`x2`, `y2`) are the first and second control points, respectively, and _r_ is the `radius` specified in the call:

- If _r_ is negative, an `IndexSizeError` [exception](#exceptions) is raised.
- If _r_ is 0, `arcTo()` behaves as if <em>P<sub>0</sub></em>, <em>P<sub>1</sub></em>, and <em>P<sub>2</sub></em> are collinear (in a line).
- In the case of all of the points being collinear, a line from <em>P<sub>0</sub></em> to <em>P<sub>1</sub></em> is drawn unless the points <em>P<sub>0</sub></em> and <em>P<sub>1</sub></em> are coincident (having the same coordinates), in which case nothing is drawn.

These conditions can be created in the [Constructing an arcTo() path](#constructing_an_arcto_path) example below to see the results.

### Return value

None (`undefined`).

### Exceptions

- `IndexSizeError` `DOMException`
  - : Thrown if `radius` is a negative value.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/arcTo. Licence: CC BY-SA 2.5, code examples CC0.
