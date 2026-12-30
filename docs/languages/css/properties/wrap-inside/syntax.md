# `wrap-inside` CSS property: Syntax

```css
/* Keyword values */
wrap-inside: auto;
wrap-inside: avoid;

/* Global values */
wrap-inside: inherit;
wrap-inside: initial;
wrap-inside: revert;
wrap-inside: revert-layer;
wrap-inside: unset;
```

### Values

- `auto`
  - : Lines can break at any allowed break point inside the box, as determined by the line-breaking rules in effect. This is the default.
- `avoid`
  - : Line breaks inside the box are avoided. The browser only breaks a line inside the box if there are no other valid break points in the line. If the text does break inside the box, the same line-breaking rules apply as for `auto`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/wrap-inside. Licence: CC BY-SA 2.5, code examples CC0.
