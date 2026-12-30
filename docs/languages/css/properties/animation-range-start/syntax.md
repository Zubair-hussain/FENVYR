# `animation-range-start` CSS property: Syntax

```css
/* Keyword or length percentage value */
animation-range-start: normal;
animation-range-start: 20%;
animation-range-start: 100px;

/* Named timeline range value */
animation-range-start: cover;
animation-range-start: contain;
animation-range-start: cover 20%;
animation-range-start: contain 100px;

/* Multiple values */
animation-range-start:
  cover 20%,
  contain 100px;

/* Global values */
animation-range-start: inherit;
animation-range-start: initial;
animation-range-start: revert;
animation-range-start: revert-layer;
animation-range-start: unset;
```

### Values

This property is specified as a comma-separated list of values. Each value can be one of the following:

- `normal`
  - : Represents the start of the timeline. This is the default value.
- `length-percentage`
  - : Specifies a length or percentage value measured from the beginning of the timeline.
- `timeline-range-name`
  - : Specifies a named timeline range within the overall timeline. The range starts at `0%`.
- `<timeline-range-name> <length-percentage>`
  - : Specifies a length or percentage value measured from the beginning of the specified named timeline range.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/animation-range-start. Licence: CC BY-SA 2.5, code examples CC0.
