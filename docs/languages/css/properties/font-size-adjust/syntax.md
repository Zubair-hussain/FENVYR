# `font-size-adjust` CSS property: Syntax

```css
/* Keyword value */
font-size-adjust: none;

/* One value: <number> or from-font */
font-size-adjust: 0.5;
font-size-adjust: from-font;

/* Two values */
font-size-adjust: ex-height 0.5;
font-size-adjust: ch-width from-font;

/* Global values */
font-size-adjust: inherit;
font-size-adjust: initial;
font-size-adjust: revert;
font-size-adjust: revert-layer;
font-size-adjust: unset;
```

### Values

This property is specified as the keyword `none`, or one (`<number>` or `from-font`) or two (`<font-metric>` and either `<number>` or `from-font`) values.

- `none`
  - : No font size adjustment is applied.
- `<font-metric>` (optional)
  - : Defines the font metric to use for adjusting the font size. Defaulting to `ex-height`, this parameter is specified as one of the following keywords:
    - `ex-height`
      - : Uses the ratio of x-height (height of lowercase "x" in a font) to font size (aspect value) to adjust the font size. This keyword value is used to normalize lowercase letters across fonts.
    - `cap-height`
      - : Uses the ratio of cap-height (height of uppercase letters) to font size to adjust the font size. This keyword value is used to normalize uppercase letters across fonts.
    - `ch-width`
      - : Uses the ratio of the advance width (horizontal space taken up by a character in a font) of the character "0" (ZERO, U+0030) to font size. This keyword value is used to normalize horizontal narrow pitch of fonts.
    - `ic-width`
      - : Uses the ratio of the advance width of the character "水" (CJK water ideograph, U+6C34) to font size. This keyword value is used to normalize horizontal wide pitch of fonts, particularly those that include CJK (Chinese, Japanese, Korean) characters.
    - `ic-height`
      - : Uses the ratio of the advance height (vertical space taken up by a character in a font) of the character "水" (CJK water ideograph, U+6C34) to font size. This keyword value is used to normalize vertical wide pitch of fonts, particularly those that include CJK characters.

- `&lt;number&gt;`
  - : The proportion to adjust the font size used, depending on the specified `<font-metric>`.

    When a `<font-metric>` value is specified, the `<number>` value adjusts the font size as per the chosen `<font-metric>` to maintain a consistent appearance for the specified font metric across different fonts.

    The `<number>` value accepts any number from `0` to infinity. `0` yields text of zero height (that is, the text is hidden). Negative values are invalid.

- `from-font`
  - : Uses the `<number>` value for the specified `<font-metric>` from the first available font.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/font-size-adjust. Licence: CC BY-SA 2.5, code examples CC0.
