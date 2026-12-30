# `@font-palette-values` CSS at-rule

The **`@font-palette-values`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [at-rule](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Syntax/At-rules) allows you to customize the default values of [font-palette](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/font-palette) created by the font-maker.

## Syntax

```css
@font-palette-values --identifier {
  font-family: "Bixa";
}
.my-class {
  font-palette: --identifier;
}
```

The [&lt;dashed-ident&gt;](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/dashed-ident) is a user-defined identifier, that while it looks like a [CSS custom property](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascading_variables/Using_custom_properties) behaves in a different way and is not wrapped in a [CSS var() function](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/var).

### Descriptors

- `base-palette`
  - : Specifies the name or index of the base-palette, created by the font-maker, to use.
- `font-family`
  - : Specifies the name of the font family that this palette can be applied to. A `font-family` name is required for the `@font-palette-values` rule to be valid.
- `override-colors`
  - : Specifies the colors in the base palette to override.

## Formal syntax

## Examples

### Overriding colors in an existing palette

This example shows how you can change some or all of the colors in a color font.

#### HTML

```html
<p>default colors</p>
<p class="alternate">alternate colors</p>
```

#### CSS

```css
@import "https://fonts.googleapis.com/css2?family=Bungee+Spice";
p {
  font-family: "Bungee Spice", fantasy;
  font-size: 2rem;
}
@font-palette-values --Alternate {
  font-family: "Bungee Spice";
  override-colors:
    0 #00ffbb,
    1 #007744;
}
.alternate {
  font-palette: --Alternate;
}
```

#### Result

When overriding colors of the normal or base-palette at index 0 you do not need to declare which base-palette to use. This should only be done when overriding a different base-palette. If you are overriding all the colors then there is also no need to specify the base-palette to use.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/At-rules/@font-palette-values. Licence: CC BY-SA 2.5, code examples CC0.
