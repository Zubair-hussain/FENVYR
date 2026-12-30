# `width` CSS property

The **`width`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property sets an element's width. By default, it sets the width of the [content area](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Box_model/Introduction#content_area), but if `box-sizing` is set to `border-box`, it sets the width of the [border area](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Box_model/Introduction#border_area).

```css
width: 150px;
```

```css
width: 20em;
```

```css
width: 75%;
```

```css
width: auto;
```

```html
<section class="default-example" id="default-example">
  <div class="transition-all" id="example-element">
    This is a box where you can change the width.
  </div>
</section>
```

```css
#example-element {
  display: flex;
  flex-direction: column;
  background-color: #5b6dcd;
  height: 80%;
  justify-content: center;
  color: white;
}
```

The specified value of `width` applies to the content area so long as its value remains within the values defined by `min-width` and `max-width`.

- If the value for `width` is less than the value for `min-width`, then `min-width` overrides `width`.
- If the value for `width` is greater than the value for `max-width`, then `max-width` overrides `width`.

> [!NOTE]
> As a geometric property, `width` also applies to the `<svg>`, `<rect>`, `<image>`, and `<foreignObject>` SVG elements, with `auto` resolving to `100%` for `<svg>` and `0` for other elements, and percent values being relative to the SVG viewport width for `<rect>`. The CSS `width` property value overrides any SVG `width` attribute value set on the SVG element.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/width. Licence: CC BY-SA 2.5, code examples CC0.
