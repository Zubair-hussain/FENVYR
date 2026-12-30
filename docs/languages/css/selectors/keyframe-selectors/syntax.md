# Keyframe selectors: Syntax

```css
/* Keywords */
from {
}
to {
}

/* <percentage> values */
0% {
}
50% {
}
100% {
}

/* With <timeline-range-name> */
entry 20% {
}
exit 80% {
}

/* Selector lists */
0%,
50%,
100% {
}
from,
to {
}
```

### Values

- `from`
  - : Represents the start of the animation sequence. It is equivalent to `0%`.
- `to`
  - : Represents the end of the animation sequence. It is equivalent to `100%`.
- `<percentage>`
  - : A `percentage` between `0%` and `100%`, inclusive, representing the total progression through the animation sequence.
- `<timeline-range-name> <percentage>`
  - : A `timeline-range-name` preceding a `<percentage>` component represents a specific progress point within the named timeline range.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/Keyframe_selectors. Licence: CC BY-SA 2.5, code examples CC0.
