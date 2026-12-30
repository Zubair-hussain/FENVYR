# `-webkit-transform-3d` CSS media feature

The **`-webkit-transform-3d`** Boolean [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [media feature](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media#media_features) is a [WebKit extension](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Webkit_extensions) whose value is `true` if vendor-prefixed CSS 3D `transform`s are supported.

> [!NOTE]
> While this media feature is currently [supported by most browsers](#browser_compatibility). If possible, use an `@supports` feature query instead.

## Syntax

`-webkit-transform-3d` is a Boolean [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [media feature](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media#media_features) whose value is `true` if the browser supports `-webkit` prefixed CSS 3D `transform`s.

### Values

- `true`
  - : The browser supports the 3D CSS transforms with the `-webkit` prefix and supports non-standard, prefixed media queries.
- `false`
  - : The 3D CSS transforms prefixed with `-webkit` are not supported by the browser.

## Examples

### Examples of media queries with -webkit-transform-3d

```css
@media (-webkit-transform-3d) {
  .foo {
    transform-style: preserve-3d;
  }
}
```

A better method for checking for browser support is using a feature query:

```css
@supports (transform-style) {
  .foo {
    transform-style: preserve-3d;
  }
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/At-rules/@media/-webkit-transform-3d. Licence: CC BY-SA 2.5, code examples CC0.
