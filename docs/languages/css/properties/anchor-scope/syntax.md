# `anchor-scope` CSS property: Syntax

```css
/* Single values */
anchor-scope: none;
anchor-scope: all;
anchor-scope: --anchor-name;

/* Multiple <dashed-ident> values */
anchor-scope: --anchor-name, --another-name;

/* Global values */
anchor-scope: inherit;
anchor-scope: initial;
anchor-scope: revert;
anchor-scope: revert-layer;
anchor-scope: unset;
```

### Values

This property is specified as the keyword `none` or `all` or a comma-separated list of `<dashed-ident>` values:

- `none`
  - : No anchor scope limiting happens on an element. This is the default value.
- `all`
  - : Sets the scope so that _any_ `anchor-name` values set in the subtree can only be bound to by positioned elements in the same subtree.
- `&lt;dashed-ident&gt;#`
  - : One or more comma-separated `dashed-ident`s representing anchor names. Sets the scope so that the specified `anchor-name` values, when set in the subtree, can only be bound to by positioned elements in the same subtree.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/anchor-scope. Licence: CC BY-SA 2.5, code examples CC0.
