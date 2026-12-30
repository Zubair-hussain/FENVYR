# `background-size` CSS property

The **`background-size`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property sets the size of the element's background image.
The image can be left to its natural size, stretched, or constrained to fit the available space.

Spaces not covered by a background image are filled with the `background-color` property, and the background color will be visible behind background images that have transparency/translucency.

```css
background-size: contain;
```

```css
background-size: contain;
background-repeat: no-repeat;
```

```css
background-size: cover;
```

```css
background-size: 30%;
```

```css
background-size: 200px 100px;
```

```html
<section id="default-example">
  <div class="transition-all" id="example-element"></div>
</section>
```

```css
#example-element {
  background-image: url("/shared-assets/images/examples/hand.jpg");
  min-width: 100%;
  min-height: 100%;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/background-size. Licence: CC BY-SA 2.5, code examples CC0.
