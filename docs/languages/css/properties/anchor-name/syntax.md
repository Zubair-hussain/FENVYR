# `anchor-name` CSS property: Syntax

```css
/* Single values */
anchor-name: none;
anchor-name: --name;

/* Multiple values */
anchor-name: --name, --another-name;

/* Global values */
anchor-name: inherit;
anchor-name: initial;
anchor-name: revert;
anchor-name: revert-layer;
anchor-name: unset;
```

### Values

This property is specified as a single value from the following list:

- `none`
  - : The default value. Setting `anchor-name: none` on an element means that it is not defined as an anchor element. If the element was previously defined as an anchor and associated with a positioned element, setting `anchor-name: none` disassociates the two.

- `dashed-ident`
  - : One or more comma-separated arbitrary custom identifiers defining the name or names of the anchor, which can then be referenced in a `position-anchor` property.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/anchor-name. Licence: CC BY-SA 2.5, code examples CC0.
