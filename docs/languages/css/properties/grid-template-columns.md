# `grid-template-columns` CSS property

The **`grid-template-columns`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property defines the line names and track sizing functions of the grid columns.

```css
grid-template-columns: 60px 60px;
```

```css
grid-template-columns: 1fr 60px;
```

```css
grid-template-columns: 1fr 2fr;
```

```css
grid-template-columns: 8ch auto;
```

```html
<section class="default-example" id="default-example">
  <div class="example-container">
    <div class="transition-all" id="example-element">
      <div>One</div>
      <div>Two</div>
      <div>Three</div>
      <div>Four</div>
      <div>Five</div>
    </div>
  </div>
</section>
```

```css
#example-element {
  border: 1px solid #c5c5c5;
  display: grid;
  grid-auto-rows: 40px;
  grid-gap: 10px;
  width: 200px;
}

#example-element > div {
  background-color: rgb(0 0 255 / 0.2);
  border: 3px solid blue;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/grid-template-columns. Licence: CC BY-SA 2.5, code examples CC0.
