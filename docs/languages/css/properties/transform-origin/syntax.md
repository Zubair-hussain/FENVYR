# `transform-origin` CSS property: Syntax

```css
/* One-value syntax */
transform-origin: 2px;
transform-origin: bottom;

/* x-offset | y-offset */
transform-origin: 3cm 2px;

/* x-offset-keyword | y-offset */
transform-origin: left 2px;

/* x-offset-keyword | y-offset-keyword */
transform-origin: right top;

/* y-offset-keyword | x-offset-keyword */
transform-origin: top right;

/* x-offset | y-offset | z-offset */
transform-origin: 2px 30% 10px;

/* x-offset-keyword | y-offset | z-offset */
transform-origin: left 5px -3px;

/* x-offset-keyword | y-offset-keyword | z-offset */
transform-origin: right bottom 2cm;

/* y-offset-keyword | x-offset-keyword | z-offset */
transform-origin: bottom right 2cm;

/* Global values */
transform-origin: inherit;
transform-origin: initial;
transform-origin: revert;
transform-origin: revert-layer;
transform-origin: unset;
```

The `transform-origin` property may be specified using one, two, or three values, where each value represents an offset. Offsets that are not explicitly defined are reset to their corresponding [initial values](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Property_value_processing#initial_value).

If a single `&lt;length&gt;` or `&lt;percentage&gt;` value is defined, it represents the horizontal offset.

If two or more values are defined and either no value is a keyword, or the only used keyword is `center`, then the first value represents the horizontal offset and the second represents the vertical offset.

- One-value syntax:
  - The value must be a `&lt;length&gt;`, a `&lt;percentage&gt;`, or one of the keywords `left`, `center`, `right`, `top`, and `bottom`.

- Two-value syntax:
  - One value must be a `&lt;length&gt;`, a `&lt;percentage&gt;`, or one of the keywords `left`, `center`, and `right`.
  - The other value must be a `&lt;length&gt;`, a `&lt;percentage&gt;`, or one of the keywords `top`, `center`, and `bottom`.

- Three-value syntax:
  - The first two values are the same as for the two-value syntax.
  - The third value must be a `&lt;length&gt;`. It always represents the Z offset.

### Values

- _x-offset_
  - : Is a `&lt;length&gt;` or a `&lt;percentage&gt;` describing how far from the left edge of the box the origin of the transform is set.
- _offset-keyword_
  - : Is one of the `left`, `right`, `top`, `bottom`, or `center` keyword describing the corresponding offset.
- _y-offset_
  - : Is a `&lt;length&gt;` or a `&lt;percentage&gt;` describing how far from the top edge of the box the origin of the transform is set.
- _x-offset-keyword_
  - : Is one of the `left`, `right`, or `center` keyword describing how far from the left edge of the box the origin of the transform is set.
- _y-offset-keyword_
  - : Is one of the `top`, `bottom`, or `center` keyword describing how far from the top edge of the box the origin of the transform is set.
- _z-offset_
  - : Is a `&lt;length&gt;` (and never a `&lt;percentage&gt;` which would make the statement invalid) describing how far from the user eye the z=0 origin is set.

The keywords are convenience shorthands and match the following `&lt;percentage&gt;` values:

| Keyword  | Value  |
| -------- | ------ |
| `left`   | `0%`   |
| `center` | `50%`  |
| `right`  | `100%` |
| `top`    | `0%`   |
| `bottom` | `100%` |

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/transform-origin. Licence: CC BY-SA 2.5, code examples CC0.
