# `reading-flow` CSS property: Syntax

```css
/* Keyword values */
reading-flow: normal;
reading-flow: flex-visual;
reading-flow: flex-flow;
reading-flow: grid-columns;
reading-flow: grid-rows;
reading-flow: grid-order;
reading-flow: source-order;

/* Global values */
reading-flow: inherit;
reading-flow: initial;
reading-flow: revert;
reading-flow: revert-layer;
reading-flow: unset;
```

### Value

The `reading-flow` property takes one of the following keywords as its value:

- `normal`
  - : The default value. The reading order follows the order of elements in the DOM.

- `flex-visual`
  - : Only affects flex containers. The reading order follows the visual order of the `flex` items, taking the `writing-mode` into account. Therefore, a document in English with `flex-direction: row-reverse` and `reading-flow: flex-visual` set would have a reading order of left-to-right.

- `flex-flow`
  - : Only affects flex containers. The reading order follows the `flex-flow` direction.

- `grid-columns`
  - : Only affects grid containers. The reading order follows the visual order of grid items, column by column, taking the writing mode into account.

- `grid-rows`
  - : Only affects grid containers. The reading order follows the visual order of grid items, row by row, taking the writing mode into account.

- `grid-order`
  - : Only affects grid containers. if the `order` property is applied to any of the container's children, the reading order follows the modified item order. If the `order` property is not applied to the grid items, `grid-order` behaves as `normal`.

- `source-order`
  - : Affects grid, flex, and block containers. Has no effect on its own — the container's reading order continues to follow the order of elements in the DOM — but allows the reading order to be modified by setting the `reading-order` property on the container's children.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/reading-flow. Licence: CC BY-SA 2.5, code examples CC0.
