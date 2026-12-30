# `caret-shape` CSS property

> This is experimental.

The **`caret-shape`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property sets the shape of the **insertion caret**, the visible marker that appears in editable elements to indicate where the next character will be inserted or deleted.

The `caret-shape` property can also be set as part of the `caret` shorthand property.

```css
caret-shape: auto;
```

```css
caret-shape: bar;
```

```css
caret-shape: block;
```

```css
caret-shape: underscore;
```

```html
<section class="default-example container" id="default-example">
  <div>
    <label for="example-element">Edit text field:</label>
    <input id="example-element" type="text" value="Sample text" />
  </div>
</section>
```

```css
div {
  text-align: left;
}

#example-element {
  font-size: 1.2rem;
  padding: 8px;
  width: 300px;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/caret-shape. Licence: CC BY-SA 2.5, code examples CC0.
