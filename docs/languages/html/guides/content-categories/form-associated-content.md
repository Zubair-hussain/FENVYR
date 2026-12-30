# Content categories: Form-associated content

Form-associated content is a subset of flow content comprising elements that have a form owner and can be used everywhere flow content is expected. A form owner is either the containing `<form>` element or the `<form>` whose `id` is specified in the element's `form` attribute.

The form-associated elements are:

- `<button>`
- `<fieldset>`
- `<input>`
- `<object>`
- `<output>`
- `<select>`
- `<textarea>`
- `<img>`

This category contains several sub-categories:

- listed
  - : Elements that are listed in the `HTMLFormElement.elements` and `HTMLFieldSetElement.elements` collections. Includes `<button>`, `<fieldset>`, `<input>`, `<object>`, `<output>`, `<select>`, and `<textarea>`.
- submittable
  - : Elements that can be used for constructing the form data set when the form is submitted. Includes `<button>`, `<input>`, `<select>`, and `<textarea>`.
- resettable
  - : Elements that can be affected when a form is reset. Includes `<input>`, `<output>`, `<select>`, and `<textarea>`.
- autocapitalize-and-autocorrect-inheriting
  - : Elements that inherit the [`autocapitalize`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/autocapitalize) and [`autocorrect`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/autocorrect) attributes from their form owner. Includes `<button>`, `<fieldset>`, `<input>`, `<output>`, `<select>`, and `<textarea>`.
- labelable
  - : Elements that can be associated with `<label>` elements. Includes `<button>`, `<input>` (all types other than `hidden`), `<meter>`, `<output>`, `<progress>`, `<select>`, and `<textarea>`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Guides/Content_categories. Licence: CC BY-SA 2.5, code examples CC0.
