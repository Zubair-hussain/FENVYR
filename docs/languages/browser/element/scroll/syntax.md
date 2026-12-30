# Element: scroll() method: Syntax

```js
scroll(xCoord, yCoord)
scroll(options)
```

### Parameters

- `xCoord`
  - : The pixel along the horizontal axis of the element that you want displayed in the upper left.
- `yCoord`
  - : The pixel along the vertical axis of the element that you want displayed in the upper left.
- `options`
  - : An object containing the following properties:
    - `top` (optional)
      - : Specifies the number of pixels along the Y axis to scroll the window or element.
    - `left` (optional)
      - : Specifies the number of pixels along the X axis to scroll the window or element.
    - `behavior` (optional)
      - : Determines whether scrolling is instant or animates smoothly. This option is a string that must take one of the following values:
        - `smooth`: The scrolling animates smoothly.
        - `instant`: The scrolling happens instantly in a single jump.
        - `auto`: The scroll behavior is determined by the computed value of the `scroll-behavior` CSS property on the element.

        If omitted, `behavior` defaults to `auto`.

### Return value

A `Promise` that fulfills with an object containing the following property:

- `interrupted`
  - : A boolean value indicating whether the scrolling operation was interrupted (`true`) or not (`false`). Such an interruption typically happens when a programmatic scroll is ongoing, and another programmatic scroll is initiated on the same element before the first one finishes.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/scroll. Licence: CC BY-SA 2.5, code examples CC0.
