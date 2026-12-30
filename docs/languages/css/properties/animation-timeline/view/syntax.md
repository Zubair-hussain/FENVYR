# `view()` CSS function: Syntax

```css
/* No parameters */
animation-timeline: view();

/* Axis parameter */
animation-timeline: view(block);
animation-timeline: view(x);

/* Inset parameter */
animation-timeline: view(auto);
animation-timeline: view(20%);
animation-timeline: view(200px);
animation-timeline: view(20% 40%);
animation-timeline: view(20% 200px);
animation-timeline: view(100px 200px);
animation-timeline: view(auto 200px);

/* Axis and inset parameters */
animation-timeline: view(block auto);
animation-timeline: view(inline 20%);
animation-timeline: view(x 200px auto);
```

### Parameters

- `<axis>`
  - : Specifies the scroll direction used by the view progress timeline. The value can be one of the `axis` keywords: `block`, `inline`, `x`, or `y`. The default value is `block`.
- `<view-timeline-inset>`
  - : Specifies the inset area that defines when an element is considered "in view". The value can be the keyword `auto` or up to two `length-percentage` values.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/animation-timeline/view. Licence: CC BY-SA 2.5, code examples CC0.
