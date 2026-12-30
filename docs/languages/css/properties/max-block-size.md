# `max-block-size` CSS property

The **`max-block-size`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property specifies the maximum size of an element in the direction opposite that of the writing direction as specified by `writing-mode`. That is, if the writing direction is horizontal, then `max-block-size` is equivalent to `max-height`; if the writing direction is vertical, `max-block-size` is the same as `max-width`.

The other dimension's maximum length is specified using the `max-inline-size` property.

This is useful because the `max-width` is always used for horizontal sizes and `max-height` is always used for vertical sizes, and if you need to set lengths based on the size of your text content, you need to be able to do so with the writing direction in mind.

Any time you would normally use `max-height` or `max-width`, you should instead use `max-block-size` to set the maximum "height" of the content (even though this may not be a vertical value) and `max-inline-size` to set the maximum "width" of the content (although this may instead be vertical rather than horizontal). See [`writing-mode` examples](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/writing-mode#examples), which show the different writing modes in action.

```css
max-block-size: 150px;
writing-mode: horizontal-tb;
```

```css
max-block-size: 150px;
writing-mode: vertical-rl;
```

```css
max-block-size: 20px;
writing-mode: horizontal-tb;
```

```css
max-block-size: 75%;
writing-mode: vertical-lr;
```

```html
<section class="default-example" id="default-example">
  <div class="transition-all" id="example-element">
    This is a box where you can change the maximum block size. <br />This will
    limit the size in the block dimension, potentially causing an overflow.
  </div>
</section>
```

```css
#example-element {
  display: flex;
  flex-direction: column;
  background-color: #5b6dcd;
  justify-content: center;
  color: white;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/max-block-size. Licence: CC BY-SA 2.5, code examples CC0.
