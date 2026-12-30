# `::scroll-marker` CSS pseudo-element: Description

A `::scroll-marker` is generated on an element when the `::scroll-marker`'s `content` property is set to a non-`none` value, and its has an ancestor scroll container with a non-`none` `scroll-marker-group` property value (meaning that it will generate a `::scroll-marker-group` pseudo-element).

The scroll container's `::scroll-marker-group` pseudo-element automatically contains any `::scroll-marker` pseudo-elements generated on the scroll container or its descendants. This allows them to be positioned and laid out as a group and is typically used when creating a CSS carousel to create a scroll position indicator. The individual scroll markers can be used to navigate to their associated content items.

> [!NOTE]
> Alternatively, a scroll marker group container can be created from an existing element container using `scroll-target-group`; any contained `<a>` elements with fragment identifiers linking to sections of the page automatically behave like scroll markers.

When a scroll marker group container is created on a scroll container using the `scroll-marker-group` property, the scroll container is rendered with [`tablist`](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Roles/tablist_role)/[`tab`](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Roles/tab_role) semantics. You can <kbd>Tab</kbd> to it with the keyboard, then move between the different "pages" using the left and right (or up and down) cursor keys, which also changes the state of the associated scroll markers and scroll buttons as expected. The scroll markers can also be tabbed between normally, as expected.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/::scroll-marker. Licence: CC BY-SA 2.5, code examples CC0.
