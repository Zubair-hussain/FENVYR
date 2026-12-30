# `:open` CSS pseudo-class: Description

The `:open` pseudo-class selects any element currently in the open state, which includes the following elements:

- `<details>` and `<dialog>` elements that are in an open state, that is, they have the `open` attribute set. This selection can also be done using an attribute selector: `details[open]`.
- `<input>` elements that display a picker interface for the user to choose a value from (for example [`<input type="color">`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/color)), when the picker is displayed.
- `<select>` elements that display a drop-down picker for the user to choose a value from, when the picker is displayed. Note that when implementing [customizable select elements](https://developer.mozilla.org/en-US/docs/Learn_web_development/Extensions/Forms/Customizable_select), the picker itself can be selected using the `::picker(select)` pseudo-element.

Note that the open and closed states are semantic states, and don't necessary correlate with the visibility of the element in question. For example, a `<details>` element that is expanded to show its content is open, and will be selected by the `details:open` selector, even if it is hidden with a `visibility` value of `hidden`.

`Popover` elements (that is, elements with the [`popover`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/popover) attribute set on them) have distinct semantic states representing popovers that are showing or hidden, which can coexist alongside open and closed states. To target a popover element in a showing state, use the `:popover-open` pseudo-class instead.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/:open. Licence: CC BY-SA 2.5, code examples CC0.
