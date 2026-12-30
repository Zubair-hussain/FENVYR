# `radial-gradient()` CSS function

The **`radial-gradient()`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [function](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/Functions) creates an image consisting of a progressive transition between two or more colors that radiate from an origin. Its shape may be a circle or an ellipse. The function's result is an object of the `gradient` data type, which is a special kind of `image`.

```css
background: radial-gradient(#e66465, #9198e5);
```

```css
background: radial-gradient(closest-side, #3f87a6, #ebf8e1, #f69d3c);
```

```css
background: radial-gradient(ellipse 75% 50% at 15% 85%, #ffff00, transparent);
```

```css
background: radial-gradient(
  circle at 100%,
  #333333,
  #333333 50%,
  #eeeeee 75%,
  #333333 75%
);
```

```css
background:
  radial-gradient(ellipse at top, #e66465, transparent),
  radial-gradient(ellipse at bottom, #4d9f0c, transparent);
```

```html
<section class="display-block" id="default-example">
  <div id="example-element"></div>
</section>
```

```css
#example-element {
  min-height: 100%;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/gradient/radial-gradient. Licence: CC BY-SA 2.5, code examples CC0.
