# HTMLLabelElement

The **`HTMLLabelElement`** interface gives access to properties specific to `<label>` elements. It inherits methods and properties from the base `HTMLElement` interface.

## Instance properties

_Inherits properties from its parent, `HTMLElement`._

- `HTMLLabelElement.control` (read-only)
  - : A `HTMLElement` representing the control with which the label is associated.
- `HTMLLabelElement.form` (read-only)
  - : A `HTMLFormElement` object representing the form with which the labeled control is associated, or `null` if there is no associated control, or if that control isn't associated with a form. In other words, this is just a shortcut for `HTMLLabelElement.control.form`.
- `HTMLLabelElement.htmlFor`
  - : A string containing the ID of the labeled control. This reflects the [`for`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/label#for) attribute.

> [!NOTE]
> To programmatically set the `for` attribute, use [`htmlFor`](https://developer.mozilla.org/en-US/docs/Web/API/HTMLLabelElement/htmlFor).

## Instance methods

_No specific methods; inherits methods from its parent, `HTMLElement`._

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLLabelElement. Licence: CC BY-SA 2.5, code examples CC0.
