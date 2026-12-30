# Element: scrollTo() method: Syntax

```js
scrollTo(xCoord, yCoord)
scrollTo(options)
```

### Parameters

- `xCoord`
  - : The x-coordinate of the element's scrollable content that you want the left edge of the element's scrollport to scroll to.
- `yCoord`
  - : The y-coordinate of the element's scrollable content that you want the top edge of the element's scrollport to scroll to.
- `options`
  - : An object containing the following properties:
    - `top` (optional)
      - : The y-coordinate of the element's scrollable content that you want the top edge of the element's scrollport to scroll to. This is the same as the `yCoord` parameter.
    - `left` (optional)
      - : The x-coordinate of the element's scrollable content that you want the left edge of the element's scrollport to scroll to. This is the same as the `xCoord` parameter.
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
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/scrollTo. Licence: CC BY-SA 2.5, code examples CC0.
