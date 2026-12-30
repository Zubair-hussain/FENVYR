# `row-rule-inset` CSS property

> This is experimental.

The **`row-rule-inset`** [shorthand](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Shorthand_properties) [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property can be used to offset all row rule segment cap and junction endpoints to the same or different values.

```css
row-rule-inset: -10px / 10px;
```

```css
row-rule-inset: 2px 5px / -2px -5px;
```

```css
row-rule-inset: 0.5em;
```

```css
row-rule-inset: 0.25em / 25%;
```

```css
row-rule-inset: 0.1em / overlap-join;
```

```html
<section id="default-example">
  <div id="example-element">
    <i>A</i>
    <i>B</i>
    <i>C</i>
    <i>D</i>
    <i>E</i>
    <i>F</i>
    <i>G</i>
    <i>H</i>
    <i>I</i>
    <i>J</i>
    <i>K</i>
    <i>L</i>
    <i>M</i>
    <i>N</i>
    <i>O</i>
    <i>P</i>
    <i>Q</i>

    <i id="x">X</i>
    <i id="y">Y</i>
    <i id="z">Z</i>
  </div>
</section>
```

```css
#example-element {
  display: grid;
  grid-template-columns: repeat(7, 1fr);
  rule: solid thick rebeccapurple;
  row-rule-color: magenta;
  gap: 1em;
  rule-overlap: row-over-column;
  rule-visibility-items: between;
  border: 1px solid rebeccapurple;
  rule-break: intersection;
  overflow: visible;
  margin: 1em;
}
#example-element i {
  padding: 8px;
  border: 1px dashed;
}
#x {
  grid-column: 3 / 4;
  grid-row: 4 / 5;
}
#y {
  grid-column: 4 / 5;
  grid-row: 4 / 5;
}
#z {
  grid-column: 5 / 6;
  grid-row: 4 / 5;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/row-rule-inset. Licence: CC BY-SA 2.5, code examples CC0.
