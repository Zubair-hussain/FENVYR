# CSS overscroll behavior

The **CSS overscroll behavior** module provides properties to control the behavior of a scroll container when its scroll position reaches the scroll boundary. Controlling this aspect is particularly useful in scenarios where embedded scrollable areas should not trigger scrolling of the parent container.

When commenting on a blog, you might notice that if your comment exceeds the length of the provided `<textarea>`, scrolling beyond the end of the text area causes the entire blog to scroll. This is because reaching the end of a scrollable area, known as the scroll boundary, can lead to scrolling other content or the entire page. This continuous scrolling experience is called scroll chaining.

In situations where the contents of an element are larger than its container and `overflow` allows or defaults to scrolling (like in `<textarea>`), continued scrolling past the element's scrollable area will initiate scrolling in the parent element or the underlying page.

Conversely, scrolling through a website's terms and conditions and reaching the end of the content to enable a checkbox, may not force the page to scroll or bounce (as on a phone). This example shows that you can control overscroll behavior and prevent scroll chaining.

This module defines the overscroll behavior, enabling you to specify the actions when a user scrolls beyond the boundaries of a scrollable element.

## Reference

### CSS properties

- `overscroll-behavior` shorthand
- `overscroll-behavior-block`
- `overscroll-behavior-inline`
- `overscroll-behavior-x`
- `overscroll-behavior-y`

### Glossary terms

- Scroll boundary
- Scroll chaining

## Guides

- [Learn: Overflowing content](https://developer.mozilla.org/en-US/docs/Learn_web_development/Core/Styling_basics/Overflow)
  - : Learn what overflow is and how to manage it.

## Related concepts

- [`scrollbar`](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Roles/scrollbar_role) ARIA role
- [Containing block](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Display/Containing_block) concept
- [CSS overflow](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Overflow) module:
  - `overflow` shorthand property
    - `overflow-x`
    - `overflow-y`
    - `overflow-block`
    - `overflow-inline`
  - `overflow-clip-margin` property
  - `scroll-behavior` property
  - `text-overflow` property
- Scroll container and [scrollport](https://developer.mozilla.org/en-US/docs/Glossary/Scroll_container#scrollport) glossary terms

- [CSS scroll snap](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Scroll_snap) module:
  - `scroll-padding` shorthand property
  - `scroll-snap-type` property
  - `scroll-margin` shorthand property
  - `scroll-snap-stop` property
  - `scroll-snap-align` property

- [CSSOM view](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/CSSOM_view) module:
  - `Element.getBoundingClientRect()` method
  - `Element.scroll()` method
  - `Element.scrollBy()` method
  - `Element.scrollIntoView()` method
  - `Element.scrollTo()` method
  - `scroll` Document event

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Overscroll_behavior. Licence: CC BY-SA 2.5, code examples CC0.
