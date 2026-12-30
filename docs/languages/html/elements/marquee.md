# `<marquee>` HTML marquee element

The **`<marquee>`** [HTML](https://developer.mozilla.org/en-US/docs/Web/HTML) element is used to insert a scrolling area of text. You can control what happens when the text reaches the edges of its content area using its attributes.

The HTML `<marquee>` element is deprecated and its use is strongly discouraged. If you must create the effect of scrolling text or continuous elements, consider using [CSS animations](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Animations) with [CSS transforms](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Transforms/Using) instead of `<marquee>` elements to smoothly animate content. Additionally, include the `@media/prefers-reduced-motion` CSS `@media` query to stop the animation based on user preference, thereby improving user experience and accessibility.

## Attributes

- `behavior` (deprecated)
  - : Sets how the text is scrolled within the marquee. Possible values are `scroll`, `slide` and `alternate`. If no value is specified, the default value is `scroll`.
- `bgcolor` (deprecated)
  - : Sets the background color through color name or hexadecimal value.
- `direction` (deprecated)
  - : Sets the direction of the scrolling within the marquee. Possible values are `left`, `right`, `up` and `down`. If no value is specified, the default value is `left`.
- `height` (deprecated) (not standard)
  - : Sets the height in pixels or percentage value.
- `hspace` (deprecated) (not standard)
  - : Sets the horizontal margin
- `loop` (deprecated)
  - : Sets the number of times the marquee will scroll. If no value is specified, the default value is −1, which means the marquee will scroll continuously.
- `scrollamount` (deprecated) (not standard)
  - : Sets the amount of scrolling at each interval in pixels. The default value is 6.
- `scrolldelay` (deprecated) (not standard)
  - : Sets the interval between each scroll movement in milliseconds. The default value is 85. Note that any value smaller than 60 is ignored and the value 60 is used instead unless `truespeed` is specified.
- `truespeed` (deprecated)
  - : By default, `scrolldelay` values lower than 60 are ignored. If `truespeed` is present, those values are not ignored.
- `vspace` (deprecated) (not standard)
  - : Sets the vertical margin in pixels or percentage value.
- `width` (deprecated) (not standard)
  - : Sets the width in pixels or percentage value.

## Examples

```html
<marquee>This text will scroll from right to left</marquee>

<marquee direction="up">This text will scroll from bottom to top</marquee>

<marquee
  direction="down"
  width="250"
  height="200"
  behavior="alternate"
  class="outlined">
  <marquee behavior="alternate">This text will bounce</marquee>
</marquee>
```

```css
.outlined {
  border: solid;
}
```

### Result

## Technical summary

<table class="properties">
  <tbody>
    <tr>
      <th scope="row">DOM interface</th>
      <td>`HTMLMarqueeElement`</td>
    </tr>
  </tbody>
</table>

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/marquee. Licence: CC BY-SA 2.5, code examples CC0.
