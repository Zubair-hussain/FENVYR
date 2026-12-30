# Using CSS custom functions: Feature detecting CSS functions

One practical use of CSS functions with no parameters is in feature detection. In all of [the examples we'll be looking at](https://github.com/mdn/dom-examples/tree/main/css-custom-functions) in this article, we define a `--supports()` function that looks like this:

```css
@function --supports() {
  result: none;
}
```

You can then define a "feature not supported" banner, and set its `display` property to `--supports()`:

```html
<p class="support">
  ⚠️ Your browser doesn't currently support CSS custom functions.
</p>
```

```css
.support {
  /* ... */
  display: --supports();
}
```

In browsers that support custom functions, `display` will be set to `none`, and the support banner will be hidden. In non-supporting browsers, the `display: --supports()` declaration will be invalid and therefore ignored; therefore, the banner will be displayed.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Custom_functions_and_mixins/Using_custom_functions. Licence: CC BY-SA 2.5, code examples CC0.
