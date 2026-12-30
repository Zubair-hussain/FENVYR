# `place-items` CSS property: Syntax

```css
/* Positional alignment */
place-items: center;
place-items: normal start;
place-items: center normal;
place-items: start legacy;
place-items: end normal;
place-items: self-start legacy;
place-items: self-end normal;
place-items: flex-start legacy;
place-items: flex-end normal;
place-items: anchor-center;

/* Baseline alignment */
place-items: baseline normal;
place-items: first baseline legacy;
place-items: last baseline normal;
place-items: stretch legacy;

/* Global values */
place-items: inherit;
place-items: initial;
place-items: revert;
place-items: revert-layer;
place-items: unset;
```

### Values

This property is specified as one or two space-separated values of the following types, in the order listed:

- `align-items`
  - : Specifies the alignment in the block direction.
- `justify-items` (optional)
  - : Specifies the alignment in the inline direction. If omitted, the `align-items` value is used.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/place-items. Licence: CC BY-SA 2.5, code examples CC0.
