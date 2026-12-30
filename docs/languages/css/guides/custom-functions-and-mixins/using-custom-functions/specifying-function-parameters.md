# Using CSS custom functions: Specifying function parameters

CSS function parameters are specified as comma-separated custom properties inside the parentheses following the function name. For example:

```css
@function --transparent(--color, --alpha) {
  result: oklch(from var(--color) l c h / var(--alpha));
}
```

This function has a name of `--transparent` and takes two custom properties as parameters, `--color` and `--alpha`, which can be used locally inside the function body. The body contains a `result` descriptor, which uses [CSS relative color syntax](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Colors/Using_relative_colors) to convert the input `--color` value into an [`oklch()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/color_value/oklch) color with an alpha channel value as specified in the input `--alpha` value.

You can then call this function anywhere you want to produce a semi-transparent version of an existing color.

For example:

```css
section {
  --base-color: #faa6ff;
  background-color: --transparent(var(--base-color), 0.8);
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Custom_functions_and_mixins/Using_custom_functions. Licence: CC BY-SA 2.5, code examples CC0.
