# `grid-template-rows` CSS property

The **`grid-template-rows`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property defines the line names and track sizing functions of the grid rows.

```css
grid-template-rows: auto;
```

```css
grid-template-rows: 40px 4em 40px;
```

```css
grid-template-rows: 1fr 2fr 1fr;
```

```css
grid-template-rows: 3ch auto minmax(10px, 60px);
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
  grid-template-columns: 1fr 1fr;
  grid-gap: 10px;
  width: 200px;
}

#example-element > div {
  background-color: rgb(0 0 255 / 0.2);
  border: 3px solid blue;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/grid-template-rows. Licence: CC BY-SA 2.5, code examples CC0.
