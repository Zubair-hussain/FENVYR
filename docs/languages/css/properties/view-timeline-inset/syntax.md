# `view-timeline-inset` CSS property: Syntax

```css
/* Single value */
view-timeline-inset: auto;
view-timeline-inset: 200px;
view-timeline-inset: 20%;

/* Two values */
view-timeline-inset: 20% auto;
view-timeline-inset: auto 200px;
view-timeline-inset: 20% 200px;
```

### Values

Allowed values for `view-timeline-inset` are:

- `auto`
  - : If set, the corresponding `scroll-padding` (or equivalent longhand value) for that edge of the scrollport is used. If this is not set (or set to `auto`), the value will usually be 0, although some user agents may use heuristics to determine a different default value if appropriate.
- `length-percentage`
  - : Any valid `<length-percentage>` value is accepted as an inset/outset value.
    - If the value is positive, the position of the animation's start/end will be moved inside the scrollport by the specified length or percentage.
    - If the value is negative, the position of the animation's start/end will be moved outside the scrollport by the specified length or percentage, i.e., it will start animating before it appears in the scrollport, or finish animating after it leaves the scrollport.

If two values are provided, the first value represents the start inset/outset in the relevant axis (where the animation begins) and the second value represents the end inset/outset (where the animation ends). If only one value is provided, the start and end inset/outset are both set to the same value.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/view-timeline-inset. Licence: CC BY-SA 2.5, code examples CC0.
