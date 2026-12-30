# `mask-origin` CSS property: Examples

### Comparing content, padding, and border

This example demonstrates basic usage while comparing three values of the `mask-origin` property.

#### HTML

We include four `<section>` elements, each containing one `<div>` element.

```html
<section class="content">
  <div></div>
</section>
<section class="padding">
  <div></div>
</section>
<section class="border">
  <div></div>
</section>
<section class="comparison">
  <div></div>
</section>
```

#### CSS

We apply `border`, `padding`, and `margin` to every `<div>`. These create the reference points for the mask image origin. The `border` shorthand includes a `border-color`. We also include a `background-color`. These provide a green background and a blue border to mask. Finally, all our `<div>` elements are provided with a `mask-image`.

```css
div {
  width: 100px;
  height: 100px;
  margin: 10px;
  border: 10px solid blue;
  background-color: #8cffa0;
  padding: 10px;
  mask-image: url("https://mdn.github.io/shared-assets/images/examples/mask-star.svg");
}
section {
  border: 1px solid black;
}
```

We give each `<div>` a different `mask-origin` value.

```css
.content div {
  mask-origin: content-box;
}

.padding div {
  mask-origin: padding-box;
}

.border div {
  mask-origin: border-box;
}

.comparison div {
  mask-image: none;
}
```

We also generate some text inside each `<section>` to indicate the mask origin for each `<div>` container.

```css
section::before {
  content: attr(class);
  display: block;
  text-align: center;
}
```

```css
body {
  display: flex;
  flex-flow: row wrap;
  gap: 10px;
}
```

#### Result

Notice the difference between the three values. In the first three boxes, respectively, the mask originates from:

- The outside edge of the border.
- The inside border edge, which is the outer edge of the padding box.
- The inside padding edge, which is the outer edge of the content box.

The fourth box has no `mask-image` specified: it is a reference image, included to allow you to easily visualize the extent of the content and padding areas.

### Multiple values

This example demonstrates using different `mask-origin` values for different `mask-image`s applied to a single element.

#### HTML

We include a single `<div>`.

```html
<div></div>
```

#### CSS

We apply three mask images instead of one, each with a different `mask-position`. We also set the mask images not to repeat.

```css
div {
  width: 120px;
  height: 120px;
  margin: 10px;
  border: 10px solid blue;
  background-color: #8cffa0;
  padding: 10px;
  mask-image:
    url("https://mdn.github.io/shared-assets/images/examples/mask-star.svg"),
    url("https://mdn.github.io/shared-assets/images/examples/mask-star.svg"),
    url("https://mdn.github.io/shared-assets/images/examples/mask-star.svg");
  mask-position:
    top left,
    top right,
    bottom center;
  mask-repeat: no-repeat;
  mask-origin: content-box, border-box;
}
```

#### Results

We have three `mask-image` values, but only two `mask-origin` values. This means the `mask-origin` values are repeated, as if we had set `mask-origin: content-box, padding-box, content-box;`. The `border-box` star, the only mask overlapping the border, is the top-right star.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/mask-origin. Licence: CC BY-SA 2.5, code examples CC0.
