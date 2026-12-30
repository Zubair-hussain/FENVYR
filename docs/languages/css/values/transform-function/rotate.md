# `rotate()` CSS function

The **`rotate()`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [function](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/Functions) defines a transformation that rotates an element around a
fixed point on the 2D plane, without deforming it. Its result is a `&lt;transform-function&gt;` data
type.

```css
transform: rotate(0);
```

```css
transform: rotate(90deg);
```

```css
transform: rotate(-0.25turn);
```

```css
transform: rotate(3.142rad);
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

The fixed point that the element rotates around — mentioned above — is also known as the **transform
origin**. This defaults to the center of the element, but you can set your own custom transform origin using
the `transform-origin` property.

> [!NOTE]
> The SVG [`transform`](https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Attribute/transform) attribute has its own grammar, in which `rotate()` accepts two optional extra values giving the center of rotation, as in `rotate(45, 50, 50)`. That form is only valid in the attribute, not in CSS: the CSS `rotate()` function takes an angle alone, and the center is set with `transform-origin`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/transform-function/rotate. Licence: CC BY-SA 2.5, code examples CC0.
