# `scale()` CSS function

The **`scale()`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [function](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/Functions) defines a transformation that resizes an element on the 2D
plane. Because the amount of scaling is defined by a vector [sx, sy], it can resize the horizontal and vertical dimensions at
different scales. Its result is a `&lt;transform-function&gt;` data type.

```css
transform: scale(1);
```

```css
transform: scale(0.7);
```

```css
transform: scale(1.3, 0.4);
```

```css
transform: scale(-0.5, 1);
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

This scaling transformation is characterized by a two-dimensional vector. Its coordinates define how much scaling is
done in each direction. If both coordinates are equal, the scaling is uniform (_isotropic_) and the aspect
ratio of the element is preserved (this is a [homothetic transformation](https://en.wikipedia.org/wiki/Homothetic_transformation)).

When a coordinate value is outside the \[-1, 1] range, the element grows along that dimension; when inside, it
shrinks. A negative value results in a [point reflection](https://en.wikipedia.org/wiki/Point_reflection)
in that dimension. The value `1` has no effect.

> [!NOTE]
> The `scale()` function only scales in 2D. To scale in 3D, use
> [`scale3d()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/transform-function/scale3d) instead.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/transform-function/scale. Licence: CC BY-SA 2.5, code examples CC0.
