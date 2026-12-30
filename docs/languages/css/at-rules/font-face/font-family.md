# `font-family` CSS at-rule descriptor

The **`font-family`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) descriptor sets the font family for a font specified in an `@font-face` at-rule.

The value is used for name matching against a particular `@font-face` when styling elements using the `font-family` property.
Any name may be used, and this overrides any name specified in the underlying font data.

## Syntax

```css
/* <string> values */
font-family: "font family";
font-family: "another font family";

/* <custom-ident> value */
font-family: example-font;
```

### Values

- `<family-name>`
  - : Specifies the name of the font family.

## Formal definition

## Formal syntax

## Examples

### Setting the font family name

```css
@font-face {
  font-family: "Some font family";
  src: url("some_font_name.ttf");
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/At-rules/@font-face/font-family. Licence: CC BY-SA 2.5, code examples CC0.
