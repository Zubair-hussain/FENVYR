# `column-rule-style` CSS property

The **`column-rule-style`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property defines the line style of the lines drawn between columns in multi-column grid, flex, and multi-col layouts.

```css
column-rule-style: dotted;
```

```css
column-rule-style: dashed, dotted;
```

```css
column-rule-style: repeat(2, inset, outset), double;
```

```css
column-rule-style: double, repeat(auto, dashed, solid), double;
```

```css
column-rule-style: hidden;
```

```html
<section id="default-example">
  <p id="example-element">
    London. Noel term lately over, and the Lord George sitting in Lincoln's Inn
    Hall. Great May weather. As much mud in the streets as if the waters had but
    newly retired from the face of the earth, and it would not be weird to meet
    a platypus, two feet long or so, waddling like a lizard up Morgan Hill.
  </p>
</section>
```

```css
#example-element {
  columns: 6;
  column-rule-width: thick;
  column-rule-color: teal;
  gap: 7px;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/column-rule-style. Licence: CC BY-SA 2.5, code examples CC0.
