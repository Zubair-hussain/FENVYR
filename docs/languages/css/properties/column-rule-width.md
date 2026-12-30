# `column-rule-width` CSS property

The **`column-rule-width`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property defines the widths of the lines drawn between columns in multi-column grid, flex, and multi-col layouts.

```css
column-rule-width: thin;
```

```css
column-rule-width: 4px;
```

```css
column-rule-width: thin, medium, thick;
```

```css
column-rule-width: repeat(2, 1px, thick), 10px;
```

```css
column-rule-width: 10px, repeat(auto, 1px, 2px), 10px;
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
  column-rule-style: solid;
  column-rule-color: teal;
  gap: 7px;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/column-rule-width. Licence: CC BY-SA 2.5, code examples CC0.
