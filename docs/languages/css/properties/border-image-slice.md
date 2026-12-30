# `border-image-slice` CSS property

The **`border-image-slice`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property divides the image specified by `border-image-source` into regions. These regions form the components of an element's [border image](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/border-image).

```css
border-image-slice: 30;
```

```css
border-image-slice: 30 fill;
```

```css
border-image-slice: 44;
```

```css
border-image: url("/shared-assets/images/examples/border-florid.svg") round;
border-image-slice: calc(50 / 184 * 100%) calc(80 / 284 * 100%) fill;
border-image-width: 30px 48px;
```

```html
<section id="default-example">
  <div id="example-element">This is a box with a border around it.</div>
</section>
```

```css
#example-element {
  width: 80%;
  height: 80%;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 50px;
  background: #fff3d4;
  color: black;
  border: 30px solid;
  border-image: url("/shared-assets/images/examples/border-diamonds.png") 30
    round;
  font-size: 1.2em;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/border-image-slice. Licence: CC BY-SA 2.5, code examples CC0.
