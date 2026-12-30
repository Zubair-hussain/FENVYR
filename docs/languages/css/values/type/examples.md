# `type()` CSS function: Examples

You can find several other examples in the `attr()` and `@function` documentation.

### Basic `@function` data type definition

This example defines a CSS custom function that combines multiple strings.

#### HTML

The HTML contains a single `<section>` element with some text content.

```html
<section>What you gonna say?</section>
```

#### CSS

In the CSS, we start by specifying a `@function` called `--combine-strings`. This has a parameter called `--strings`, the data type of which is specified as one or more space-separated `<string>` values. It returns the string values with a space and a heart emoji appended onto the end.

```css
@function --combine-strings(--strings type(<string>+)) {
  result: var(--strings) " ❤️";
}
```

We then specify some basic styles for the `<section>` element and use the `--combine-strings()` function to specify the value of its `content` property, including two space-separated strings as the argument.

```css
section {
  font-family: system-ui;
  background-color: lime;
  padding: 20px;
}

section::after {
  content: --combine-strings("hello" "goodbye");
}
```

#### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/type. Licence: CC BY-SA 2.5, code examples CC0.
