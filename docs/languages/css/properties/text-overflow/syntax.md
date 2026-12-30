# `text-overflow` CSS property: Syntax

```css
text-overflow: clip;
text-overflow: ellipsis ellipsis;
text-overflow: ellipsis " [..]";

/* Global values */
text-overflow: inherit;
text-overflow: initial;
text-overflow: revert;
text-overflow: revert-layer;
text-overflow: unset;
```

### Values

This property is specified as one or two space-separated values, including:

- `clip`
  - : The default for this property. This keyword value will truncate the text at the limit of the [content area](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Box_model/Introduction), therefore the truncation can happen in the middle of a character. To clip at the transition between characters you can specify `text-overflow` as an empty string, if that is supported in your target browsers: `text-overflow: '';`.
- `ellipsis`
  - : This keyword value will display an ellipsis (`'…'`, `U+2026 HORIZONTAL ELLIPSIS`) to represent clipped text. The ellipsis is displayed inside the [content area](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Box_model/Introduction), decreasing the amount of text displayed. If there is not enough space to display the ellipsis, it is clipped.
- `<string>`
  - : The `&lt;string&gt;` to be used to represent clipped text. The string is displayed inside the [content area](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Box_model/Introduction), shortening the size of the displayed text. If there is not enough space to display the string itself, it is clipped.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/text-overflow. Licence: CC BY-SA 2.5, code examples CC0.
