# `box-shadow` CSS property

The **`box-shadow`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property adds shadow effects around an element's frame. You can set multiple effects separated by commas. A box shadow is described by X and Y offsets relative to the element, blur and spread radius, and color.

```css
box-shadow: 10px 5px 5px red;
```

```css
box-shadow: 60px -16px teal;
```

```css
box-shadow: 12px 12px 2px 1px rgb(0 0 255 / 0.2);
```

```css
box-shadow: inset 5em 1em gold;
```

```css
box-shadow:
  3px 3px red,
  -1em 0 0.4em olive;
```

```html
<section id="default-example">
  <div class="transition-all" id="example-element">
    <p>This is a box with a box-shadow around it.</p>
  </div>
</section>
```

```css
#example-element {
  margin: 20px auto;
  padding: 0;
  border: 2px solid #333333;
  width: 80%;
  text-align: center;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/box-shadow. Licence: CC BY-SA 2.5, code examples CC0.
