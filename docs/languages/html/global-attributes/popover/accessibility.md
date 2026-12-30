# `popover` HTML global attribute: Accessibility

Adding the `popover` attribute does not give an element a specific widget role, regardless of whether its state is `"auto"`, `"hint"`, or `"manual"`. On elements with a generic implicit role (such as `<div>` or `<span>`), the browser maps the element's role to [`group`](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Roles/group_role).

You are still responsible for providing appropriate semantics for the popover's purpose — for example, using a semantic HTML element like `<dialog>` or `<output>`, or applying an explicit ARIA `role` where appropriate — and for placing the popover near its invoker in the DOM so reading order matches keyboard focus order. See [Popover accessibility features](https://developer.mozilla.org/en-US/docs/Web/API/Popover_API/Using#popover_accessibility_features) for details on how `popover` and `popovertarget` are exposed to assistive technology.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Global_attributes/popover. Licence: CC BY-SA 2.5, code examples CC0.
