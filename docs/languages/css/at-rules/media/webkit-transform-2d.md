# `-webkit-transform-2d` CSS media feature

> This is not standard.

> [!NOTE]
> All browsers support the [`transform`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/transform#browser_compatibility) property without vendor prefixes. Only WebKit (Safari), and not Chromium, based browsers supports the `-webkit-transform-2d` media feature. No browsers support `transform`, without the prefix or `2d` extension, as a media query. Use the [`@supports (transform)`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@supports) feature query instead.

The **`-webkit-transform-2d`** Boolean [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [media feature](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media#media_features) is a [WebKit extension](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Webkit_extensions) whose value is `true` if vendor-prefixed CSS 2D `transform`s and non-standard vendor-prefixed media queries are supported.

Apple has [a description in Safari CSS Reference](https://developer.apple.com/library/archive/documentation/AppleApplications/Reference/SafariCSSRef/Articles/OtherStandardCSS3Features.html#//apple_ref/doc/uid/TP40007601-SW3).

## Syntax

`-webkit-transform-2d` is a Boolean [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [media feature](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media#media_features) whose value is `true` if the browser supports `-webkit` prefixed CSS 2D `transform`s.

### Values

- `true`
  - : The browser supports the 2D CSS transforms with the `-webkit` prefix.
- `false`
  - : The 2D CSS transforms prefixed with `-webkit` are not supported by the browser.

## Examples

### Basic example

```css
@media (-webkit-transform-2d) {
  div {
    -webkit-transform: translate(100px, 100px);
  }
}
```

This media feature is only supported by WebKit. The unprefixed `transform` property is supported in all modern browsers. If possible, use an `@supports` feature query instead:

```css
@supports (-webkit-transform: translate(100px, 100px)) {
  div {
    -webkit-transform: translate(100px, 100px);
  }
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/At-rules/@media/-webkit-transform-2d. Licence: CC BY-SA 2.5, code examples CC0.
