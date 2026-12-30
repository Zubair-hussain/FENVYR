# HTMLInputElement: Instance methods

_Also inherits methods from its parent interface, `HTMLElement`._

- `checkValidity()`
  - : Returns a boolean value that is `false` if the element is a candidate for constraint validation, and it does not satisfy its constraints. In this case, it also fires an `invalid` event at the element. It returns `true` if the element is not a candidate for constraint validation, or if it satisfies its constraints.

- `reportValidity()`
  - : Runs the `checkValidity()` method, and if it returns false (for an invalid input or no pattern attribute provided), then it reports to the user that the input is invalid in the same manner as if you submitted a form.

- `select()`
  - : Selects all the text in the input element, and focuses it so the user can subsequently replace all of its content.

- `setCustomValidity()`
  - : Sets a custom validity message for the element. If this message is not the empty string, then the element is suffering from a custom validity error, and does not validate.

- `setRangeText()`
  - : Replaces a range of text in the input element with new text.

- `setSelectionRange()`
  - : Selects a range of text in the input element (but does not focus it).

- `showPicker()`
  - : Shows a browser picker for date, time, color, and files.

- `stepDown()`
  - : Decrements the [`value`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#value) by ([`step`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#step) \* n), where n defaults to 1 if not specified.

- `stepUp()`
  - : Increments the [`value`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#value) by ([`step`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#step) \* n), where n defaults to 1 if not specified.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLInputElement. Licence: CC BY-SA 2.5, code examples CC0.
