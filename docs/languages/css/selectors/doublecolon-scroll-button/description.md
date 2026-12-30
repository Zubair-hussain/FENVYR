# `::scroll-button()` CSS pseudo-element: Description

The `::scroll-button()` pseudo-elements are generated inside a scroll container only when their `content` properties are set to a value other than `none`. They are generated as siblings of the scroll container's child DOM elements, immediately preceding them and any `::scroll-marker-group` generated on the container.

You can generate up to four scroll buttons per scroll container, which will scroll the content towards the start and end of the block and inline axes. The selector's argument specifies which scrolling direction is selected. You can also specify a value of `*` to target all of the `::scroll-button()` pseudo-elements, providing styles to all the buttons in a single rule.

The generated buttons behave just like regular `<button>` elements, including sharing their default browser styles. They are focusable, accessible, and can be activated like regular buttons. When a scroll button is pressed, the scroll container's content is scrolled in the specified direction by one "page," or approximately the dimension of the scroll container, similar to pressing <kbd>PgUp</kbd> and <kbd>PgDn</kbd> keys.

The recommendation is to set up [CSS scroll snapping](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Scroll_snap) on the scroll container and set each separate item of content you want to scroll to as a [snap target](https://developer.mozilla.org/en-US/docs/Glossary/Scroll_snap#snap_target). This being the case, activating a scroll button will scroll the content to the snap target that is one "page" away. While the scroll buttons will work without scroll snapping, you might not get the desired effect.

When it is not possible to scroll any further in a particular scroll button's scrolling direction, the button is automatically disabled, otherwise it is enabled. You can style the scroll buttons in their enabled and disabled states using the `:enabled` and `:disabled` pseudo-classes.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/::scroll-button. Licence: CC BY-SA 2.5, code examples CC0.
