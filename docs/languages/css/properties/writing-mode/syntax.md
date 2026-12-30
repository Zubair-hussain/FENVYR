# `writing-mode` CSS property: Syntax

```css
/* Keyword values */
writing-mode: horizontal-tb;
writing-mode: vertical-rl;
writing-mode: vertical-lr;
writing-mode: sideways-rl;
writing-mode: sideways-lr;

/* Global values */
writing-mode: inherit;
writing-mode: initial;
writing-mode: revert;
writing-mode: revert-layer;
writing-mode: unset;
```

### Values

This property is specified as one of the following keywords:

- `horizontal-tb`
  - : For `ltr` scripts, content flows horizontally from left to right. For `rtl` scripts, content flows horizontally from right to left. The next horizontal line is positioned below the previous line.
- `vertical-rl`
  - : For `ltr` scripts, content flows vertically from top to bottom, and the next vertical line is positioned to the left of the previous line. For `rtl` scripts, content flows vertically from bottom to top, and the next vertical line is positioned to the left of the previous line.
- `vertical-lr`
  - : For `ltr` scripts, content flows vertically from top to bottom, and the next vertical line is positioned to the right of the previous line. For `rtl` scripts, content flows vertically from bottom to top, and the next vertical line is positioned to the right of the previous line.
- `sideways-rl`
  - : For `ltr` scripts, content flows vertically from top to bottom. For `rtl` scripts, content flows vertically from bottom to top. All the glyphs, even those in vertical scripts, are set sideways toward the right.
- `sideways-lr`
  - : For `ltr` scripts, content flows vertically from bottom to top. For `rtl` scripts, content flows vertically from top to bottom. All the glyphs, even those in vertical scripts, are set sideways toward the left.
- `lr`
  - : Deprecated except for SVG1 documents. For CSS, use `horizontal-tb` instead.
- `lr-tb`
  - : Deprecated except for SVG1 documents. For CSS, use `horizontal-tb` instead.
- `rl`
  - : Deprecated except for SVG1 documents. For CSS, use `horizontal-tb` instead.
- `tb`
  - : Deprecated except for SVG1 documents. For CSS, use `vertical-lr` instead.
- `tb-lr` (deprecated)
  - : Deprecated except for SVG1 documents. For CSS, use `vertical-lr` instead.
- `tb-rl`
  - : Deprecated except for SVG1 documents. For CSS, use `vertical-rl` instead.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/writing-mode. Licence: CC BY-SA 2.5, code examples CC0.
