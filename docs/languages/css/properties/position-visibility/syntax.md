# `position-visibility` CSS property: Syntax

```css
/* Single values */
position-visibility: always;
position-visibility: anchor-valid;
position-visibility: anchor-visible;
position-visibility: no-overflow;

/* Global values */
position-visibility: inherit;
position-visibility: initial;
position-visibility: revert;
position-visibility: revert-layer;
position-visibility: unset;
```

### Values

This property is specified as one of the following keyword values:

- `always`
  - : The positioned element is always displayed.
- `anchor-valid`
  - : If the positioned element's `position-anchor` value doesn't point to a valid anchor element, the positioned element will be strongly hidden.
- `anchor-visible`
  - : If the anchor is completely hidden, either by overflowing its containing element (or the viewport) or being covered by other elements, the positioned element will be strongly hidden.
- `no-overflow`
  - : If the positioned element starts to overflow its containing element or the viewport, it will be strongly hidden.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/position-visibility. Licence: CC BY-SA 2.5, code examples CC0.
