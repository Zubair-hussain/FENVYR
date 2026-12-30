# `font-variation-settings` CSS property

The **`font-variation-settings`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property provides low-level control over [variable font](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Fonts/Variable_fonts) characteristics by letting you specify the four letter axis names of the characteristics you want to vary along with their values.

```css
font-variation-settings: "wght" 50;
```

```css
font-variation-settings: "wght" 850;
```

```css
font-variation-settings: "wdth" 25;
```

```css
font-variation-settings: "wdth" 75;
```

```html
<section id="default-example">
  <p id="example-element">
    ...it would not be wonderful to meet a Megalosaurus, forty feet long or so,
    waddling like an elephantine lizard up Holborn Hill.
  </p>
</section>
```

```css
@font-face {
  src: url("/shared-assets/fonts/variable-fonts/AmstelvarAlpha-VF.woff2");
  font-family: "Amstelvar";
  font-style: normal;
}

p {
  font-size: 1.5rem;
  font-family: "Amstelvar", serif;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/font-variation-settings. Licence: CC BY-SA 2.5, code examples CC0.
