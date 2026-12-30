# Using CSS custom functions: Specifying default values

You can also specify default values for parameters, after a colon at the end of their definition. For example:

```css
@function --transparent(--color <color>, --alpha <number>: 0.8) returns <color> {
  result: oklch(from var(--color) l c h / var(--alpha));
}
```

The `--alpha` parameter's default value is now `0.8`. If you want to use this value, you can omit the second argument when calling the function:

```css
section {
  --base-color: #faa6ff;
  background-color: --transparent(var(--base-color));
}
```

> [!NOTE]
> If an invalid value is passed in as a function argument and a default value is specified in that parameter definition, the invalid value will be ignored, and the default value will be used instead.

### Color adjust functions example

You can see the `--transparent()` function in action in our [color-adjust-functions](https://mdn.github.io/dom-examples/css-custom-functions/color-adjust-functions/) example (see the [source code](https://github.com/mdn/dom-examples/tree/main/css-custom-functions/color-adjust-functions)).

This example also includes functions called `--lighter()` and `--darker()` that work similarly to `--transparent()`, but return lighter and darker variants of a color, respectively:

```css
@function --transparent(--color <color>, --alpha <number>: 0.8) returns <color> {
  result: oklch(from var(--color) l c h / var(--alpha));
}

@function --lighter(--color <color>, --lightness-adjust <number>: 0.2) returns
  <color> {
  result: oklch(from var(--color) calc(l + var(--lightness-adjust)) c h);
}

@function --darker(--color <color>, --lightness-adjust <number>: 0.2) returns
  <color> {
  result: oklch(from var(--color) calc(l - var(--lightness-adjust)) c h);
}
```

A library of functions like these can become very useful for defining color schemes based on a single color:

```css
:root {
  --base-color: #faa6ff;
}

section {
  background-color: --transparent(var(--base-color));
  border: 3px solid --lighter(var(--base-color), 0.1);
  color: --darker(var(--base-color), 0.55);
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Custom_functions_and_mixins/Using_custom_functions. Licence: CC BY-SA 2.5, code examples CC0.
