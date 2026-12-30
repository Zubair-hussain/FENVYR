# `object-view-box` CSS property: Syntax

```css
/* Keyword value */
object-view-box: none;

/* <basic-shape-rect> functions */
object-view-box: inset(20%);
object-view-box: inset(20% 30%);
object-view-box: inset(10px 0 25px 33px);
object-view-box: xywh(95px 20px 60px 60px);
object-view-box: rect(10px 30px 30px 10px);

/* Global values */
object-view-box: inherit;
object-view-box: initial;
object-view-box: revert;
object-view-box: revert-layer;
object-view-box: unset;
```

### Values

- `none`
  - : The element does not have a view box. This is the default.

- [`<basic-shape-rect>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/basic-shape#syntax_for_rectangles_basic-shape-rect)
  - : An `inset()`, `xywh()`, or `rect()` function specifying a view box for an element with natural dimensions (replaced elements). Resolves to `none` otherwise.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/object-view-box. Licence: CC BY-SA 2.5, code examples CC0.
