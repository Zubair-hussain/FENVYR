# `writing-mode` CSS property

The **`writing-mode`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property sets whether lines of text are laid out horizontally or vertically, as well as the direction in which text flows.

```css
writing-mode: horizontal-tb;
```

```css
writing-mode: vertical-lr;
```

```css
writing-mode: vertical-rl;
```

```css
writing-mode: sideways-rl;
```

```css
writing-mode: sideways-lr;
```

```html
<section class="default-example" id="default-example">
  <div class="transition-all" id="example-element">
    <div>1</div>
    <div>2</div>
    <div>3</div>
    <div>4</div>
  </div>
</section>
```

```css
#example-element {
  border: 1px solid #c5c5c5;
  padding: 0.75em;
  width: 80%;
  max-height: 300px;
}

#example-element > div {
  background-color: rgb(0 0 255 / 0.2);
  border: 3px solid blue;
  margin: 10px;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/writing-mode. Licence: CC BY-SA 2.5, code examples CC0.
