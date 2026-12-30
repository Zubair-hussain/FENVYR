# `font-size` CSS property: Syntax

```css
/* <absolute-size> values */
font-size: xx-small;
font-size: x-small;
font-size: small;
font-size: medium;
font-size: large;
font-size: x-large;
font-size: xx-large;
font-size: xxx-large;

/* <relative-size> values */
font-size: smaller;
font-size: larger;

/* <length> values */
font-size: 12px;
font-size: 0.8em;

/* <percentage> values */
font-size: 80%;

/* math value */
font-size: math;

/* Global values */
font-size: inherit;
font-size: initial;
font-size: revert;
font-size: revert-layer;
font-size: unset;
```

### Values

This property is specified as a single value from the following list:

- `xx-small`, `x-small`, `small`, `medium`, `large`, `x-large`, `xx-large`, `xxx-large`
  - : [Absolute-size](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/absolute-size) keywords, based on the user's default font size (which is `medium`).

- `larger`, `smaller`
  - : [Relative-size](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/relative-size) keywords. The font will be larger or smaller relative to the parent element's font size, roughly by the ratio used to separate the absolute-size keywords above.

- `&lt;length&gt;`
  - : A positive `&lt;length&gt;` value. For most font-relative units (such as `em` and `ex`), the font size is relative to the parent element's font size.

    For font-relative units that are root-based (such as `rem`), the font size is relative to the size of the font used by the `<html>` (root) element.

- `&lt;percentage&gt;`
  - : A positive `&lt;percentage&gt;` value, relative to the parent element's font size.
    > [!NOTE]
    > To maximize accessibility, it is generally best to use values that are relative to the user's default font size.

- `math`
  - : [Scaling rules](https://w3c.github.io/mathml-core/#the-math-script-level-property) are applied when determining the computed value of the `font-size` property for math elements relative to the `font-size` of the containing parent.
    See the [math-depth](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/math-depth) property for more information.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/font-size. Licence: CC BY-SA 2.5, code examples CC0.
