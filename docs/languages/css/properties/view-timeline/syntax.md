# `view-timeline` CSS property: Syntax

```css
/* One component */
view-timeline: none;
view-timeline: --custom_name_for_timeline;

/* Two components */
view-timeline: --custom_name_for_timeline block;
view-timeline: --custom_name_for_timeline y;
view-timeline: none inline;
view-timeline: none x;

/* Three components */
view-timeline: --custom_name_for_timeline block auto;
view-timeline: --custom_name_for_timeline block 20% 200px;

/* Global values */
view-timeline: inherit;
view-timeline: initial;
view-timeline: revert;
view-timeline: revert-layer;
view-timeline: unset;
```

### Values

- `<view-timeline-name>`
  - : See `view-timeline-name`. The default value is `none`.
- `<view-timeline-inset>`
  - : See `view-timeline-inset`. The default value is `auto`.
- `<view-timeline-axis>`
  - : See `view-timeline-axis`. The default value is `block`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/view-timeline. Licence: CC BY-SA 2.5, code examples CC0.
