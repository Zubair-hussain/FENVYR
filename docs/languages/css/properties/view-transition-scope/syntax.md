# `view-transition-scope` CSS property: Syntax

```css
/* Keyword values */
view-transition-scope: none;
view-transition-scope: all;

/* Global values */
view-transition-scope: inherit;
view-transition-scope: initial;
view-transition-scope: revert;
view-transition-scope: revert-layer;
view-transition-scope: unset;
```

### Values

This property is specified as one of the following keyword values:

- `none`
  - : The initial value. Discoverability of elements to snapshot during a view transition is not limited to any specific subtree.
- `all`
  - : Limits the discoverability of elements to snapshot during a view transition to the subtree of the element on which this property is set. Only elements with a non-`none` `view-transition-name` are considered.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/view-transition-scope. Licence: CC BY-SA 2.5, code examples CC0.
