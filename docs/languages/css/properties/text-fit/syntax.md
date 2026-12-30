# `text-fit` CSS property: Syntax

```css
/* One keyword */
text-fit: none;
text-fit: grow;
text-fit: shrink;

/* Two keywords */
text-fit: grow consistent;
text-fit: shrink per-line-all;

/* Keywords and <percentage> */
text-fit: grow 300%;
text-fit: shrink 80%;
text-fit: grow per-line-all 300%;

/* Global values */
text-fit: inherit;
text-fit: initial;
text-fit: revert;
text-fit: revert-layer;
text-fit: unset;
```

### Values

This property is specified as a space-separated list of one to three values from the following list:

- `none`
  - : The default value. No text scaling is applied.
- `grow`
  - : The text node's rendered font size is scaled up until it exactly fits inside its containing box's inline dimension.
- `shrink`
  - : The text node's rendered font size is scaled down until it exactly fits inside its containing box's inline dimension.
- `consistent`
  - : All of the lines of the text node are scaled using the same scaling factor. This keyword has no effect if `none` is specified as the first keyword. If a second keyword is not specified, `consistent` is assumed.
- `per-line`
  - : All of the lines of the text node are scaled with their own scaling factor. The last line of the text node, and any lines that end in a forced break (for example, due to a `<br>` element) have no text scaling applied. This keyword has no effect if `none` is specified as the first keyword.
- `per-line-all`
  - : All of the lines of the text node are scaled with their own scaling factor, including the last line and lines that end in a forced break. This keyword has no effect if `none` is specified as the first keyword.
- `&lt;percentage&gt;`
  - : Specifies the maximum (when `grow` is specified) or minimum (when `shrink` is specified) scaling factor. This must be `100%` or greater if `grow` is specified, or between `0%` and `100%` inclusive if `shrink` is specified, otherwise the percentage has no effect.

The mandatory first value can be `none`, `grow`, or `shrink`. The optional second value can be `consistent`, `per-line`, or `per-line-all`. The optional `percentage` value is declared last. The components must be specified in this order.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/text-fit. Licence: CC BY-SA 2.5, code examples CC0.
