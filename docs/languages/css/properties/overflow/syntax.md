# `overflow` CSS property: Syntax

```css
/* Keyword values */
overflow: visible;
overflow: hidden;
overflow: clip;
overflow: scroll;
overflow: auto;

/* Two-value syntax: horizontal | vertical */
overflow: hidden visible;

/* Global values */
overflow: inherit;
overflow: initial;
overflow: revert;
overflow: revert-layer;
overflow: unset;
```

### Values

This property is specified as one or two space-separated `&lt;overflow&gt;` keyword values:

- `visible`
  - : Overflow content is not clipped and may be visible outside the element's padding box. The element box is not a scroll container. This is the default value.
- `hidden`
  - : Overflow content is clipped at the element's padding box, hiding the clipped content. When overflowing, the element box is a scroll container with no scroll bars; scrolling is still possible via other methods including tabbing to hidden focusable elements, properties such as `scrollLeft` property, and methods like `scrollTo()`.
- `clip`
  - : Overflow content is clipped at the element's _overflow clip edge_ defined by the `overflow-clip-margin` property. The element box is not a scroll container, clipped content is not visible, and programmatic scrolling is not supported.
- `scroll`
  - : Overflow content is clipped at the element's padding box. Whether overflowing or not, the element box is always a scroll container displaying scroll bars.
- `auto`
  - : Overflow content is clipped at the element's padding box. When overflowing, the element box is a scroll container displaying scroll bars.

#### Non-standard values

Some non-standard values are also supported in some browsers:

- `overlay`
  - : A legacy alias for `auto`, defined in the specification for web compatibility. Originally implemented as a non-standard value to render scrollbars on top of content rather than taking up space. Its use in new code is discouraged.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/overflow. Licence: CC BY-SA 2.5, code examples CC0.
