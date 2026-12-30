# `opacity` CSS property: Syntax

```css
opacity: 0.9;
opacity: 90%;

/* Global values */
opacity: inherit;
opacity: initial;
opacity: revert;
opacity: revert-layer;
opacity: unset;
```

### Values

- `<alpha-value>`
  - : A `number` in the range `0.0` to `1.0`, inclusive, or a `percentage` in the range `0%` to `100%`, inclusive, representing the opacity of the channel (that is, the value of its alpha channel). Any value outside the interval, though valid, is clamped to the nearest limit in the range.

    | Value                                                  | Meaning                                                                       |
    | ------------------------------------------------------ | ----------------------------------------------------------------------------- |
    | `0`                                                    | The element is fully transparent (that is, invisible).                        |
    | Any `number` strictly between `0` and `1` | The element is translucent (that is, content behind the element can be seen). |
    | `1` (default value)                                    | The element is fully opaque (visually solid).                                 |

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/opacity. Licence: CC BY-SA 2.5, code examples CC0.
