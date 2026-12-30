# `row-rule-style` CSS property

> This is experimental.

The **`row-rule-style`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property defines the line style of the lines drawn between rows in multi-row grid, flex, and multi-col layouts.

```css
row-rule-style: solid;
```

```css
row-rule-style: inset, outset;
```

```css
row-rule-style: repeat(2, dashed, dotted), solid;
```

```css
row-rule-style: solid, repeat(auto, dashed, dotted), solid;
```

```css
row-rule-style: hidden;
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
  row-rule-width: thick;
  row-rule-color: magenta;
  gap: 7px;
  text-align: left;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/row-rule-style. Licence: CC BY-SA 2.5, code examples CC0.
