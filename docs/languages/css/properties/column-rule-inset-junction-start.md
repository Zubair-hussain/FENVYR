# `column-rule-inset-junction-start` CSS property

> This is experimental.

The **`column-rule-inset-junction-start`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property can be used to offset the top endpoints of column rule segments that are [junction endpoints](#understanding_junction_endpoints); that is, endpoints at gap junctions where rule segments intersect.

```css
column-rule-inset-junction-start: 0;
```

```css
column-rule-inset-junction-start: 0.5em;
```

```css
column-rule-inset-junction-start: 10px;
```

```css
column-rule-inset-junction-start: -100%;
```

```css
column-rule-inset-junction-start: overlap-join;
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
  </div>
</section>
```

```css
#example-element {
  display: grid;
  grid-template-columns: repeat(5, 1fr);
  rule: solid thick lightpink;
  column-rule-color: magenta;
  column-rule-break: intersection;
  gap: 1.5em;
  rule-overlap: column-over-row;
  border: 1px solid rebeccapurple;
  margin: auto;
  rule-visibility-items: around;
}
#example-element i {
  background-color: #efefef;
  color: #333333;
  padding: 1em;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/column-rule-inset-junction-start. Licence: CC BY-SA 2.5, code examples CC0.
