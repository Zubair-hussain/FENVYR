# Permission elements: Accessibility

Permission elements have an accessible name written in the [language they are set to](#setting_the_button_language). They also have a [`role`](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Roles) of [`button`](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Roles/button_role) so that they are recognized as buttons by screen readers.

In addition, permission elements have a default [`tabindex`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/tabindex) value of `0`, so they behave like real `<button>` elements with respect to keyboard focus.

Finally, certain CSS styling constraints invalidate permission elements when not adhered to, to enforce fundamental accessibility requirements. See [styles that invalidate the element](#styles_that_invalidate_the_element).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Guides/Permission_elements. Licence: CC BY-SA 2.5, code examples CC0.
