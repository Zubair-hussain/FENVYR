# `row-rule-color` CSS property

> This is experimental.

The **`row-rule-color`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property defines the colors of the lines drawn between rows in multi-row grid, flex, and multi-col layouts.

```css
row-rule-color: magenta;
```

```css
row-rule-color: magenta, goldenrod;
```

```css
row-rule-color: repeat(2, magenta), goldenrod;
```

```css
row-rule-color: goldenrod, repeat(auto, magenta), goldenrod;
```

```css
row-rule-color: currentColor;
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
  row-rule-width: 5px;
  gap: 5px;
  text-align: left;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/row-rule-color. Licence: CC BY-SA 2.5, code examples CC0.
