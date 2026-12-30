# `align-items` CSS property

The [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) **`align-items`** property sets the `align-self` value on all direct children as a group. In flexbox, it controls the alignment of items on the cross axis. In grid layout, it controls the alignment of items on the block axis within their grid areas.

The interactive example below uses grid layout to demonstrate some of the values of this property.

```css
align-items: stretch;
```

```css
align-items: center;
```

```css
align-items: start;
```

```css
align-items: end;
```

```html
<section class="default-example" id="default-example">
  <div class="example-container">
    <div class="transition-all" id="example-element">
      <div>One</div>
      <div>Two</div>
      <div>Three</div>
    </div>
  </div>
</section>
```

```css
#example-element {
  border: 1px solid #c5c5c5;
  display: grid;
  width: 200px;
  grid-template-columns: 1fr 1fr;
  grid-auto-rows: 80px;
  grid-gap: 10px;
}

#example-element > div {
  background-color: rgb(0 0 255 / 0.2);
  border: 3px solid blue;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/align-items. Licence: CC BY-SA 2.5, code examples CC0.
