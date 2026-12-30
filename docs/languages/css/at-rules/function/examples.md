# `@function` CSS at-rule: Examples

For more examples, see our [Using CSS custom functions](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Custom_functions_and_mixins/Using_custom_functions) guide.

### Basic `@function` usage

This example shows a basic function that doubles the value passed into it.

#### HTML

The markup features a `<p>` element containing some text content:

```html
<p>Some content</p>
```

#### CSS

In our styles, we first define the CSS custom function. The function is called `--double`, and accepts a single parameter of any type, which we've called `--value`. Inside the function body, we include a `result` descriptor that uses the `calc()` function to double the passed argument:

```css
@function --double(--value) {
  result: calc(var(--value) * 2);
}
```

Next, we define a `--base-spacing` custom property with a value of `10px`. We assign that property to the `border-radius` value, but then double it for the `padding` value using the `--double()` custom function.

```css
html,
body {
  height: 100%;
}

body {
  margin: 0;
  display: grid;
  place-items: center;
  font-family: system-ui;
}
```

```css
p {
  --base-spacing: 10px;
  border-radius: var(--base-spacing);
  padding: --double(var(--base-spacing));
  width: 50%;
  background-color: wheat;
}
```

#### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/At-rules/@function. Licence: CC BY-SA 2.5, code examples CC0.
