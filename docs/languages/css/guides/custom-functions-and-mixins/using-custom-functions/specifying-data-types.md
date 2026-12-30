# Using CSS custom functions: Specifying data types

It is possible to specify permitted data types for the function parameters and return value. When you don't specify these, the function will accept any type for these values.

Let's modify our previous function to provide data types:

```css
@function --transparent(--color type(<color>), --alpha type(<number>)) returns
  type(<color>) {
  result: oklch(from var(--color) l c h / var(--alpha));
}
```

The data type of each parameter is specified after the parameter name, and the data type of the `result` is specified just before the opening curly brace, preceded by the `returns` keyword. The `type()` function is used to specify a data type.

Note that, in cases where you are only specifying a single data type, you can omit the `type()` syntax and just write the type as a shorthand:

```css
@function --transparent(--color <color>, --alpha <number>) returns <color> {
  result: oklch(from var(--color) l c h / var(--alpha));
}
```

Now the function will only produce a valid value if the input arguments are a `&lt;color>` and a `&lt;number>`, respectively, and the `result` is a `&lt;color>`. If not, for example:

```css
section {
  --base-color: #faa6ff;
  background-color: --transparent(var(--base-color), 50%);
}
```

then the value will become invalid at computed-value time (since `50%` is not a `<number>` but a `<percentage>`) and the `background-color` will end up being set to `transparent`.

### Specifying multiple permitted types

You can specify multiple accepted data types using the `|` symbol as a separator, for example:

```css
@function --transparent(--color <color>, --alpha type(<number> | <percentage>))
  returns <color> {
  result: oklch(from var(--color) l c h / var(--alpha));
}
```

In such cases, the full `type()` syntax must be used.

With this adjustment, the `--transparent(var(--base-color), 50%)` function call is now valid.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Custom_functions_and_mixins/Using_custom_functions. Licence: CC BY-SA 2.5, code examples CC0.
