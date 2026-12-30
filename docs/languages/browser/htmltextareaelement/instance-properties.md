# HTMLTextAreaElement: Instance properties

_Also inherits properties from its parent interface, `HTMLElement`._

- `autocomplete`
  - : A string that represents the element's [`autocomplete`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/textarea#autocomplete) attribute.
- `cols`
  - : A number that represents the element's [`cols`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/textarea#cols) attribute, indicating the visible width of the text area.
- `defaultValue`
  - : A string that represents the control's default value, which behaves like the `Node.textContent` property.
- `dirName`
  - : A string that represents the directionality of the element.
- `disabled`
  - : A boolean that represents the element's [`disabled`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/textarea#disabled) attribute, indicating that the control is not available for interaction.
- `form` (read-only)
  - : Returns a reference to the parent form element. If this element is not contained in a form element, it can be the [`id`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/id) attribute of any `<form>` element in the same document or the value `null`.
- `labels` (read-only)
  - : Returns a `NodeList` of the `<label>` elements associated with this element.
- `maxLength`
  - : A number that represents the element's [`maxlength`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/textarea#maxlength) attribute, indicating the maximum number of characters the user can enter. This constraint is evaluated only when the value changes.
- `minLength`
  - : A number that represents the element's [`minlength`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/textarea#minlength) attribute, indicating the minimum number of characters the user can enter. This constraint is evaluated only when the value changes.
- `name`
  - : A string that represents the element's [`name`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/textarea#name) attribute, containing the name of the control.
- `placeholder`
  - : A string that represents the element's [`placeholder`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/textarea#placeholder) attribute, containing a hint to the user about what to enter in the control.
- `readOnly`
  - : A boolean that represents the element's [`readonly`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/textarea#readonly) attribute, indicating that the user cannot modify the value of the control.
- `required`
  - : A boolean that represents the element's [`required`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/textarea#required) attribute, indicating that the user must specify a value before submitting the form.
- `rows`
  - : A number that represents the element's [`rows`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/textarea#rows) attribute, indicating the number of visible text lines for the control.
- `selectionDirection`
  - : A string that represents the direction in which selection occurred. This is `forward` if selection was performed in the start-to-end direction of the current locale, or `backward` for the opposite direction. This can also be `none` if the direction is unknown.
- `selectionEnd`
  - : A number that represents the index of the end of selected text. If no text is selected, it contains the index of the character that follows the input cursor. On being set, the control behaves as if `setSelectionRange()` had been called with this as the second argument, and `selectionStart` as the first argument.
- `selectionStart`
  - : A number that represents the index of the beginning of selected text. If no text is selected, it contains the index of the character that follows the input cursor. On being set, the control behaves as if `setSelectionRange()` had been called with this as the first argument and `selectionEnd` as the second argument.
- `textLength` (read-only)
  - : Returns the code point length of the control's `value`. Same as reading `value.length`.
- `type` (read-only)
  - : Returns the string `textarea`.
- `validationMessage` (read-only)
  - : Returns a localized message that describes the validation constraints that the control does not satisfy (if any). This is the empty string if the control is not a candidate for constraint validation (`willValidate` is `false`), or it satisfies its constraints.
- `validity` (read-only)
  - : Returns the validity state that this element is in.
- `value`
  - : A string that represents the raw value contained in the control.
- `willValidate` (read-only)
  - : Returns whether the element is a candidate for constraint validation. `false` if any conditions bar it from constraint validation, including its `readOnly` or `disabled` property is `true`.
- `wrap`
  - : A string that represents the element's [`wrap`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/textarea#wrap) attribute, indicating how the control wraps text.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLTextAreaElement. Licence: CC BY-SA 2.5, code examples CC0.
