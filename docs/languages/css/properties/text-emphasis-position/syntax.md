# `text-emphasis-position` CSS property: Syntax

```css
/* Initial value */
text-emphasis-position: auto;

/* Keyword values */
text-emphasis-position: over;
text-emphasis-position: under;

text-emphasis-position: over right;
text-emphasis-position: over left;
text-emphasis-position: under right;
text-emphasis-position: under left;

text-emphasis-position: left over;
text-emphasis-position: right over;
text-emphasis-position: right under;
text-emphasis-position: left under;

/* Global values */
text-emphasis-position: inherit;
text-emphasis-position: initial;
text-emphasis-position: revert;
text-emphasis-position: revert-layer;
text-emphasis-position: unset;
```

### Values

The property accepts one or two values:

- If only one value is provided, it can be `auto`, `over`, or `under`. When only `over` or `under` is used, `right` is assumed as the default position.
- If two values are provided, they must include one of `over` or `under` and one of `right` or `left`. Their order does not matter.

The values include:

- `auto`
  - : Draws marks over the text in horizontal writing mode and to the right of the text in vertical writing mode.
- `over`
  - : Draws marks over the text in horizontal writing mode.
- `under`
  - : Draws marks under the text in horizontal writing mode.
- `right`
  - : Draws marks to the right of the text in vertical writing mode.
- `left`
  - : Draws marks to the left of the text in vertical writing mode.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/text-emphasis-position. Licence: CC BY-SA 2.5, code examples CC0.
