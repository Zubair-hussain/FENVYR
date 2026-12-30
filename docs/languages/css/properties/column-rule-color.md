# `column-rule-color` CSS property

The **`column-rule-color`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property defines the colors of the lines drawn between columns in multi-column grid, flex, and multi-col layouts.

```css
column-rule-color: purple;
```

```css
column-rule-color: rgb(48 125 222), rgb(222 48 125);
```

```css
column-rule-color: rgb(48 125 222), repeat(3, rgb(222 48 125));
```

```css
column-rule-color: purple, repeat(auto, orange, yellow);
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
#example-element {
  columns: 7;
  column-rule: solid thick;
  gap: 7px;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/column-rule-color. Licence: CC BY-SA 2.5, code examples CC0.
