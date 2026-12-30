# Variable fonts: Working with older browsers

Variable font support can be checked with CSS Feature Queries (see `@supports`), so it's possible to use variable fonts in production and scope the CSS calling the variable fonts inside a feature query block.

```css
h1 {
  font-family: some-non-variable-font-family;
}

@supports (font-variation-settings: "wdth" 115) {
  h1 {
    font-family: some-variable-font-family;
  }
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Fonts/Variable_fonts. Licence: CC BY-SA 2.5, code examples CC0.
