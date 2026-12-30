# `animation-range-end` CSS property: Syntax

```css
/* Keyword or length percentage value */
animation-range-end: normal;
animation-range-end: 80%;
animation-range-end: 700px;

/* Named timeline range value */
animation-range-end: cover;
animation-range-end: contain;
animation-range-end: cover 80%;
animation-range-end: contain 700px;

/* Multiple values */
animation-range-end:
  cover 80%,
  contain 700px;

/* Global values */
animation-range-end: inherit;
animation-range-end: initial;
animation-range-end: revert;
animation-range-end: revert-layer;
animation-range-end: unset;
```

### Values

This property is specified as a comma-separated list of values. Each value can be one of the following:

- `normal`
  - : Represents the end of the timeline. This is the default value.
- `length-percentage`
  - : Specifies a length or percentage value measured from the beginning of the timeline.
- `timeline-range-name`
  - : Specifies a named timeline range within the overall timeline. The range ends at `100%`.
- `<timeline-range-name> <length-percentage>`
  - : Specifies a length or percentage value measured from the beginning of the specified named timeline range.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/animation-range-end. Licence: CC BY-SA 2.5, code examples CC0.
