# `font-family` CSS property

The **`font-family`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property specifies a prioritized list of one or more font family names and/or generic family names for the selected element.

```css
font-family: "Georgia", serif;
```

```css
font-family: "Gill Sans", sans-serif;
```

```css
font-family: sans-serif;
```

```css
font-family: serif;
```

```css
font-family: cursive;
```

```css
font-family: system-ui;
```

```html
<section id="default-example">
  <p id="example-element">
    London. Michaelmas term lately over, and the Lord Chancellor sitting in
    Lincoln's Inn Hall. Implacable November weather. As much mud in the streets
    as if the waters had but newly retired from the face of the earth, and it
    would not be wonderful to meet a Megalosaurus, forty feet long or so,
    waddling like an elephantine lizard up Holborn Hill.
  </p>
</section>
```

```css
section {
  font-size: 1.2em;
}
```

Values are separated by commas to indicate that they are alternatives. The browser will select the first font in the list that is installed or that can be downloaded using a `@font-face` at-rule.

It is often convenient to use the shorthand property `font` to set `font-size` and other font related properties all at once.

You should always include at least one generic family name in a `font-family` list, since there's no guarantee that any given font is available. This lets the browser select an acceptable fallback font when necessary.

The `font-family` property specifies a list of fonts, from highest priority to lowest. Font selection _does not_ stop at the first font in the list that is on the user's system. Rather, font selection is done _one character at a time_, so that if an available font does not have a glyph for a needed character, the latter fonts are tried. When a font is only available in some [styles](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/font-style), [variants](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/font-variant), or [sizes](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/font-size), those properties may also influence which font family is chosen.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/font-family. Licence: CC BY-SA 2.5, code examples CC0.
