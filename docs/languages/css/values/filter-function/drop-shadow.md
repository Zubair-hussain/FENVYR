# `drop-shadow()` CSS function

The **`drop-shadow()`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [function](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/Functions) applies a drop shadow effect to the input image. It is used as a value for the `filter` and `backdrop-filter` properties.

```css
filter: drop-shadow(30px 10px 4px #4444dd);
```

```css
filter: drop-shadow(0 -6mm 4mm rgb(160 0 210));
```

```css
filter: drop-shadow(0 0 0.75rem crimson);
```

```html
<section id="default-example">
  <img
    class="transition-all"
    id="example-element"
    src="/shared-assets/images/examples/firefox-logo.svg"
    width="200" />
</section>
```

A drop shadow is effectively a blurred, offset version of the input image's alpha mask, drawn in a specific color and composited below the image.

> [!NOTE]
> This function is somewhat similar to the `box-shadow` property. The `box-shadow` property creates a rectangular shadow behind an element's _entire box_, while the `drop-shadow()` filter function creates a shadow that conforms to the shape (alpha channel) of the _image itself_.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/filter-function/drop-shadow. Licence: CC BY-SA 2.5, code examples CC0.
