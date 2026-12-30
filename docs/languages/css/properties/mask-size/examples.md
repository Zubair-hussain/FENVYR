# `mask-size` CSS property: Examples

### Setting mask size as a percentage

This example demonstrates basic usage, while also demonstrating percentage values for `mask-size`.

#### HTML

We include two `<div>` elements:

```html
<div class="width"></div>
<div class="height"></div>
```

#### CSS

The `<div>` elements are defined to be twice as tall as they are wide, with a gradient background and mask:

```css
div {
  width: 200px;
  height: 400px;
  background: blue linear-gradient(red, blue);
  mask-image: url("/shared-assets/images/examples/mdn.svg");
}
```

The width of one `<div>` element's mask is set to `50%`, with the height defaulting to `auto`. The mask's height for the second `<div>` element is set to `50%` with the width set to `auto`:

```css
.width {
  mask-size: 50%;
}

.height {
  mask-size: auto 50%;
}
```

In the `width` case, the mask is rendered `100px` wide (`50%` of the `200px`-wide element). The height defaults to `auto`, maintaining the mask's aspect ratio.
In the `height` case, the mask is rendered `200px` tall (`50%` of the `400px`-high container). The width is explicitly set to `auto`, maintaining the mask's aspect ratio.

```css
body {
  display: flex;
  gap: 20px;
}
```

#### Results

### Cover and contain

This example demonstrates the keyword values for `mask-size`.

#### HTML

Three `<section>` elements are defined, each with a different class name, and each containing a `<div>`.

```html
<section class="auto">
  <div></div>
</section>
<section class="cover">
  <div></div>
</section>
<section class="contain">
  <div></div>
</section>
```

#### CSS

The `<div>` elements are defined to be twice as tall as they are wide, with a gradient background and mask:

```css
div {
  width: 200px;
  height: 400px;
  background: blue linear-gradient(red, blue);
  mask-image: url("/shared-assets/images/examples/mask-star.svg");
}
```

The `mask-size` of two of the `<div>` elements is set to one of the property's keyword values. The third `<div>` has a `mask-size` of `auto` set demonstrating the original intrinsic dimensions of the mask:

```css
.auto div {
  mask-size: auto;
}

.cover div {
  mask-size: cover;
}

.contain div {
  mask-size: contain;
}
```

The property values is displayed using [generated content](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Generated_content).

```css
section::before {
  content: "mask-size: " attr(class) ";";
  display: block;
  text-align: center;
  border-bottom: 1px solid;
}
```

```css
body {
  display: flex;
  flex-flow: row wrap;
  gap: 10px;
}
section {
  border: 1px solid;
}
```

#### Results

With `auto`, the star is displayed at its intrinsic `100px` by `100px` size. With `cover`, the star grows to be `400px` tall, covering the entire origin box. With `contain`, the star grows until one dimension equals the same dimension of the [origin box](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/mask-origin), meaning that the star is as large as it can be (`200px` wide) but still contained by it.

### When the mask is larger than the container

Using the same HTML and CSS as above, with just a different origin box size, this example explores what happens when the origin box is smaller than the intrinsic dimensions of the mask.

```html
<section class="auto">
  <div></div>
</section>
<section class="cover">
  <div></div>
</section>
<section class="contain">
  <div></div>
</section>
```

```css
div {
  background: blue linear-gradient(red, blue);
  mask-image: url("/shared-assets/images/examples/mask-star.svg");
}

.auto div {
  mask-size: auto;
}

.cover div {
  mask-size: cover;
}

.contain div {
  mask-size: contain;
}

section::before {
  content: attr(class);
  display: block;
  text-align: center;
  border-bottom: 1px solid;
}

body {
  display: flex;
  flex-flow: row wrap;
  gap: 10px;
}
section {
  border: 1px solid;
}
```

The only difference is the size of the containing box (and the generated content):

```css
div {
  width: 70px;
  height: 70px;
}
```

The `contain` value contains the mask within the origin box. The `cover` value covers it. In both cases, the mask shrinks while maintaining the original aspect ratio. With `auto`, the mask is clipped because the intrinsic dimensions are larger than the box dimensions.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/mask-size. Licence: CC BY-SA 2.5, code examples CC0.
