# Element: scrollHeight property

The **`scrollHeight`** read-only property of the `Element` interface is a measurement of the height of an element's content, including content not visible on the screen due to overflow.

![The user's viewport is an element with four regions labeled padding-top, border-top, border-bottom, padding-bottom. The scroll height goes from the container's padding top to the end of the padding bottom, well beyond the top and bottom of the viewport.](scrollheight.png)

The `scrollHeight` value is equal to the minimum height the element would require in order to fit all the content in the viewport without using a vertical scrollbar. The height is measured in the same way as `clientHeight`: it includes the element's padding, but not its border, margin or horizontal scrollbar (if present). It can also include the height of pseudo-elements such as `::before` or `::after`. If the element's content can fit without a need for vertical scrollbar, its `scrollHeight` is equal to `clientHeight`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/scrollHeight. Licence: CC BY-SA 2.5, code examples CC0.
