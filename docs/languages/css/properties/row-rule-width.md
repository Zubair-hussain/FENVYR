# `row-rule-width` CSS property

> This is experimental.

The **`row-rule-width`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property defines the widths of the lines drawn between rows in multi-row grid, flex, and multi-col layouts.

```css
row-rule-width: thin;
```

```css
row-rule-width: thin, thick;
```

```css
row-rule-width: repeat(2, thin, thick), 10px;
```

```css
row-rule-width: thick, repeat(auto, 1px, 2px), thick;
```

```css
row-rule-width: medium;
```

```html
<section id="default-example">
  <ul id="example-element">
    <li>One fish</li>
    <li>Two fish</li>
    <li>Red fish</li>
    <li>Blue fish</li>
  </ul>
</section>
```

```css
#example-element {
  display: flex;
  flex-flow: column;
  row-rule-style: solid;
  row-rule-color: magenta;
  gap: 5px;
  text-align: left;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/row-rule-width. Licence: CC BY-SA 2.5, code examples CC0.
