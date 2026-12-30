# `position-visibility` CSS property: Description

In some situations, you might not want to display an anchor-positioned element. For example, if its associated anchor has been scrolled offscreen but the anchor-positioned element would otherwise still be partially or fully visible, it might be unclear what it refers to and take up space unnecessarily, so you may want to hide it altogether.

The `position-visibility` property can be used to `always` show the anchor-positioned element, or conditionally hide it in certain situations:

- `anchor-visible`: The associated anchor element is completely hidden.
- `anchor-valid`: The anchor-positioned element's `position-anchor` property doesn't reference a valid `anchor-name` set on an anchor element in the same document.
- `no-overflow`: The anchor-positioned element is partially or completely hidden.

When an element is hidden due to `position-visibility`, it is referred to as **strongly hidden**. This means that it will act as though it and its descendant elements have a `visibility` value of `hidden` set, regardless of what their actual visibility value is.

`position-visibility` should only be used in situations in which hiding the positioned element altogether is preferred. In most cases, it makes more sense to attempt to change the placement of positioned elements when they start to overflow, to keep them on-screen and usable. This can be done with the `position-try-fallbacks` property and `@position-try` at-rule. See the [Fallback options and conditional hiding for overflow](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Anchor_positioning/Try_options_hiding) guide for more information.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/position-visibility. Licence: CC BY-SA 2.5, code examples CC0.
