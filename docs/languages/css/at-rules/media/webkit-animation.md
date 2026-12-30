# `-webkit-animation` CSS media feature

> This is not standard.

> [!NOTE]
> All browsers support the [`animation`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/animation#browser_compatibility) property without vendor prefixes. Only WebKit (Safari), and not Chromium, based browsers supports the `-webkit-animation` media feature. No browsers support `animation`, without the prefix, as a media query. Use the [`@supports (animation)`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@supports) feature query instead.

The **`-webkit-animation`** Boolean [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [media feature](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media#media_features) is a [WebKit extension](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Webkit_extensions) whose value is `true` if vendor-prefixed CSS `animation`s are supported.

Apple has [a description in Safari CSS Reference](https://developer.apple.com/library/archive/documentation/AppleApplications/Reference/SafariCSSRef/Articles/OtherStandardCSS3Features.html#//apple_ref/doc/uid/TP40007601-SW3).

> [!NOTE]
> This media feature is only supported by WebKit. If possible, use an `@supports` feature query instead.

## Syntax

The `-webkit-animation` media feature is a Boolean whose value is `true` if the vendor-prefixed CSS animation properties are supported _and_ the browser supports prefixed property media queries.

### Values

- `true`
  - : The browser supports `-webkit` prefixed CSS `animation`.
- `false`
  - : The browser doesn't support these prefixed CSS animations.

## Examples

### Example of -webkit-animation

```css
@media (-webkit-animation) {
  /* CSS to use if -webkit- prefixed animations are supported AND the browser supports prefixed properties as media queries */
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/At-rules/@media/-webkit-animation. Licence: CC BY-SA 2.5, code examples CC0.
