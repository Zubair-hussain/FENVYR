# `!important` CSS keyword: Impact on custom properties

When the `!important` flag is added to a custom property value declaration, it makes the value assignment important. The `!important` flag is then stripped from the custom property value. The `!important` flag is not passed as part of the custom property value to the [`var()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/var) function.

```css
:root {
  --my-color: red !important;
  --my-color: blue;
}
p {
  color: var(--my-color);
}
blockquote {
  color: var(--my-color);
  color: purple;
}
```

```html
<p>This is a paragraph</p>
<blockquote>This is a blockquote</blockquote>
```

In this example, the paragraph will be red, not blue, as the custom property value assignment is important. The blockquote will be purple, because the purple normal declaration comes after the normal red declaration.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/important. Licence: CC BY-SA 2.5, code examples CC0.
