# Element: scrollIntoView() method: Syntax

```js
scrollIntoView()
scrollIntoView(alignToTop)
scrollIntoView(options)
```

### Parameters

- `alignToTop` (optional)
  - : A boolean value:
    - If `true`, the top of the element will be aligned to the top of the visible area of the scrollable ancestor. Corresponds to `scrollIntoViewOptions: {block: "start", inline: "nearest"}`. This is the default value.
    - If `false`, the bottom of the element will be aligned to the bottom of the visible area of the scrollable ancestor. Corresponds to `scrollIntoViewOptions: {block: "end", inline: "nearest"}`.

- `options` (optional)
  - : An object with the following properties:
    - `behavior` (optional)
      - : Determines whether scrolling is instant or animates smoothly. This option is a string that must take one of the following values:
        - `smooth`: The scrolling animates smoothly.
        - `instant`: The scrolling happens instantly in a single jump.
        - `auto`: The scroll behavior is determined by the computed value of the `scroll-behavior` CSS property on the element.

        If omitted, `behavior` defaults to `auto`.

    - `block` (optional)
      - : Defines the vertical alignment of the element within the scrollable ancestor container. Its value can be one of the following:
        - `start`: Aligns the element's top edge with the top of the scrollable container, making the element appear at the start of the visible area vertically.
        - `center`: Aligns the element vertically at the center of the scrollable container, positioning it in the middle of the visible area.
        - `end`: Aligns the element's bottom edge with the bottom of the scrollable container, placing the element at the end of the visible area vertically.
        - `nearest`: Scrolls as little as possible to bring the element into view. If the element is closer to the top edge of the scrollable container, it will align to the top; if it's closer to the bottom edge, it will align to the bottom. If the element is already visible, no scrolling is done.

        The default is `start`.

    - `container` (optional)
      - : Defines the scrollable ancestor container. Its value can be one of the following:
        - `all`: All scrollable containers are impacted (including the viewport).
        - `nearest`: Only the nearest scrollable container is impacted by the scroll.

        The default is `all`.

    - `inline` (optional)
      - : Defines the horizontal alignment of the element within the scrollable ancestor container. Its value can be one of the following:
        - `start`: Aligns the element's left edge with the left of the scrollable container, making the element appear at the start of the visible area horizontally.
        - `center`: Aligns the element horizontally at the center of the scrollable container, positioning it in the middle of the visible area.
        - `end`: Aligns the element's right edge with the right of the scrollable container, placing the element at the end of the visible area horizontally.
        - `nearest`: Scrolls as little as possible to bring the element into view. If the element is closer to the left edge of the scrollable container, it will align to the left; if it's closer to the right edge, it will align to the right. If the element is already visible, no scrolling is done.

        The default is `nearest`.

### Return value

A `Promise` that fulfills with an object containing the following property:

- `interrupted`
  - : A boolean value indicating whether the scrolling operation was interrupted (`true`) or not (`false`). Such an interruption typically happens when a programmatic scroll is ongoing, and another programmatic scroll is initiated on the same element before the first one finishes.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/scrollIntoView. Licence: CC BY-SA 2.5, code examples CC0.
