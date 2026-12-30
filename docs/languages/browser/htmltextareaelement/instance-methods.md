# HTMLTextAreaElement: Instance methods

_Also inherits methods from its parent interface, `HTMLElement`._

- `checkValidity()`
  - : Returns `false` if the element is a candidate for constraint validation, and it does not satisfy its constraints. In this case, it also fires a cancelable `invalid` event at the control. It returns `true` if the control is not a candidate for constraint validation, or if it satisfies its constraints.
- `reportValidity()`
  - : This method reports the problems with the constraints on the element, if any, to the user. If there are problems, it fires a cancelable `invalid` event at the element, and returns `false`; if there are no problems, it returns `true`.
- `select()`
  - : Selects the contents of the control.
- `setCustomValidity()`
  - : Sets a custom validity message for the element. If this message is not the empty string, then the element is suffering from a custom validity error, and does not validate.
- `setRangeText()`
  - : Replaces a range of text in the element with new text.
- `setSelectionRange()`
  - : Selects a range of text in the element (but does not focus it).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLTextAreaElement. Licence: CC BY-SA 2.5, code examples CC0.
