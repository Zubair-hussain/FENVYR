# Using CSS custom functions: Including complex logic

You can include more complex logic in functions using constructs such as `@media` at-rules and `if()` functions.

Our [responsive-narrow-wide](https://mdn.github.io/dom-examples/css-custom-functions/responsive-narrow-wide/) example (see the [source code](https://github.com/mdn/dom-examples/tree/main/css-custom-functions/responsive-narrow-wide)) features a function called `--narrow-wide()`, which can be used to provide two value options for any property. One will be set if the viewport is below a specific breakpoint, and the other will be set if it is above.

The `--narrow-wide()` function accepts two parameters, `--narrow` and `--wide`. The returned `result` is the `--wide` property, unless the viewport is less than `700px` wide, in which case `--narrow` is returned.

```css
@function --narrow-wide(--narrow, --wide) {
  result: var(--wide);
  @media (width < 700px) {
    result: var(--narrow);
  }
}
```

This function can be used to provide responsive value options in multiple contexts:

```css
body {
  display: grid;
  grid-template-columns: repeat(--narrow-wide(1, 3), 1fr);
  gap: --narrow-wide(0, 20px);
  padding: 0 20px;
}

h2 {
  font-size: --narrow-wide(2.5rem, 2rem);
}

p {
  font-size: --narrow-wide(1.4rem, 1rem);
  line-height: 1.5;
}
```

### Using an `if()` function

We could rewrite the `--narrow-wide()` function to use an `if()` function instead:

```css
@function --narrow-wide(--narrow, --wide) {
  result: if(media(width < 700px): var(--narrow) ; else: var(--wide));
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Custom_functions_and_mixins/Using_custom_functions. Licence: CC BY-SA 2.5, code examples CC0.
