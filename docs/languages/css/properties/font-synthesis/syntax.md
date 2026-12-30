# `font-synthesis` CSS property: Syntax

```css
/* none or one or more of the other keyword values */
font-synthesis: none;
font-synthesis: weight;
font-synthesis: style;
font-synthesis: position;
font-synthesis: small-caps style; /* property values can be in any order */
font-synthesis: style small-caps weight position; /* property values can be in any order */

/* Global values */
font-synthesis: inherit;
font-synthesis: initial;
font-synthesis: revert;
font-synthesis: revert-layer;
font-synthesis: unset;
```

### Values

This property is specified as one of the following keyword values:

- `none`
  - : Indicates that no bold, italic, or small-caps typeface may be synthesized by the browser.
- `weight`
  - : Indicates that the missing bold typeface may be synthesized by the browser if needed.
- `style`
  - : Indicates that the italic typeface may be synthesized by the browser if needed.
- `small-caps`
  - : Indicates that the small-caps typeface may be synthesized by the browser if needed.
- `position`
  - : Indicates that the subscript and superscript typeface may be synthesized by the browser, if needed, when using `font-variant-position`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/font-synthesis. Licence: CC BY-SA 2.5, code examples CC0.
