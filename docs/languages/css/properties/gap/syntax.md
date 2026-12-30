# `gap` CSS property: Syntax

```css
/* One value */
gap: normal;
gap: 20px;
gap: 1em;
gap: 3vmin;
gap: 0.5cm;
gap: 16%;
gap: 100%;
gap: thick;
gap: calc(10% + 20px);

/* Two values */
gap: 20px 10px;
gap: 1em 0.5em;
gap: 3vmin 2vmax;
gap: 0.5cm 2mm;
gap: 16% 100%;
gap: 21px 82%;
gap: normal thin;
gap: thin thick;
gap: calc(20px + 10%) calc(10% - 5px);
gap: calc(20px + 10%) medium;

/* Global values */
gap: inherit;
gap: initial;
gap: revert;
gap: revert-layer;
gap: unset;
```

### Values

This property is specified as one or two values from the following list:

- `normal`
  - : Sets the gap to `1em` in multi-column layouts and to `0` in all other contexts. This is the default value.
- `&lt;line-width&gt;`
  - : Sets the size of the gap using the keywords `thin`, `medium`, or `thick`, or a positive `length` value.
- `length-percentage`
  - : Sets the gap to a non-negative `&lt;length&gt;` or `&lt;percentage&gt;` value.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/gap. Licence: CC BY-SA 2.5, code examples CC0.
