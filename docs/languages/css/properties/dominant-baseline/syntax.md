# `dominant-baseline` CSS property: Syntax

```css
/* Initial value */
dominant-baseline: auto;

/* Keyword values */
dominant-baseline: alphabetic;
dominant-baseline: central;
dominant-baseline: hanging;
dominant-baseline: ideographic;
dominant-baseline: mathematical;
dominant-baseline: middle;
dominant-baseline: text-bottom;
dominant-baseline: text-top;

/* Global values */
dominant-baseline: inherit;
dominant-baseline: initial;
dominant-baseline: revert;
dominant-baseline: revert-layer;
dominant-baseline: unset;
```

### Values

This property is specified as one of the following keyword values:

- `auto`
  - : If this property is applied to a `<text>` element, then the computed value depends on the value of the `writing-mode` attribute.

    If the `writing-mode` is horizontal, then the value of the dominant-baseline component is `alphabetic`. Otherwise, if the `writing-mode` is vertical, then the value of the dominant-baseline component is `central`.

    If this property is applied to a `<tspan>`, or `<textPath>` element, then the dominant-baseline and the baseline-table components remain the same as those of the parent text content element.

    If the computed `baseline-shift` value actually shifts the baseline, then the baseline-table font-size component is set to the value of the `font-size` attribute on the element on which the `dominant-baseline` attribute occurs, otherwise the baseline-table font-size remains the same as that of the element.

    If there is no parent text content element, the scaled-baseline-table value is constructed as for `<text>` elements.

- `alphabetic`
  - : The baseline-identifier for the dominant-baseline is set to be `alphabetic`, the derived baseline-table is constructed using the `alphabetic` baseline-table in the font, and the baseline-table font-size is changed to the value of the element's `font-size` SVG attribute or the CSS `font-size`, if set.
- `central`
  - : The baseline-identifier for the dominant-baseline is set to be `central`. The derived baseline-table is constructed from the defined baselines in the font's baseline-table. That font baseline-table is chosen using the following priority order of baseline-table names: `ideographic`, `alphabetic`, `hanging`, `mathematical`. The baseline-table font-size is changed to the value of the element's `font-size` SVG attribute or the CSS `font-size`, if set.
- `hanging`
  - : The baseline-identifier for the dominant-baseline is set to be `hanging`, the derived baseline-table is constructed using the `hanging` baseline-table in the font, and the baseline-table font-size is changed to the value of the `font-size` SVG attribute of `font-size` CSS property on this element.
- `ideographic`
  - : The baseline-identifier for the dominant-baseline is set to be `ideographic`, the derived baseline-table is constructed using the `ideographic` baseline-table in the font, and the baseline-table font-size is changed to the value of the value of the element's `font-size` SVG attribute or the CSS `font-size`, if set.
- `mathematical`
  - : The baseline-identifier for the dominant-baseline is set to be `mathematical`, the derived baseline-table is constructed using the `mathematical` baseline-table in the font, and the baseline-table font-size is changed to the value of the value of the element's `font-size` SVG attribute or the CSS `font-size`, if set.
- `middle`
  - : The baseline-identifier for the dominant-baseline is set to be `middle`. The derived baseline-table is constructed from the defined baselines in a baseline-table in the font. That font baseline-table is chosen using the following priority order of baseline-table names: `ideographic`, `alphabetic`, `hanging`, `mathematical`. The baseline-table font-size is changed to the value of the element's `font-size` SVG attribute or the CSS `font-size`, if set.
- `text-bottom`
  - : The _line-under_ edge is used as the baseline, which is usually the bottom edge of the font's em box.
- `text-top`
  - : The _line-over_ edge is used as the baseline, which is usually the top edge of the font's em box.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/dominant-baseline. Licence: CC BY-SA 2.5, code examples CC0.
