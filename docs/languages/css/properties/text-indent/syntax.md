# `text-indent` CSS property: Syntax

```css
/* <length-percentage> values */
text-indent: 3mm;
text-indent: 40px;
text-indent: 15%;

/* with keyword values */
text-indent: 5em each-line;
text-indent: 5vb hanging;
text-indent: 5% hanging each-line;

/* Global values */
text-indent: inherit;
text-indent: initial;
text-indent: revert;
text-indent: revert-layer;
text-indent: unset;
```

### Values

- `&lt;length&gt;`
  - : Indentation is specified as an absolute `&lt;length&gt;`. Negative values are allowed. See `&lt;length&gt;` values for possible units.
- `&lt;percentage&gt;`
  - : Indentation is a `&lt;percentage&gt;`. The percentage is relative to the container's own inner inline size.
- `each-line`
  - : Indentation affects the first line of the block container as well as each line after a _forced line break_, but does not affect lines after a _soft wrap break_.
- `hanging`
  - : Inverts which lines are indented. All lines _except_ the first line will be indented.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/text-indent. Licence: CC BY-SA 2.5, code examples CC0.
