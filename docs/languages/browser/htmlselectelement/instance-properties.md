# HTMLSelectElement: Instance properties

_This interface inherits the properties of `HTMLElement`, and of `Element` and `Node`._

- `HTMLSelectElement.autocomplete`
  - : A string value reflecting the [`autocomplete`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/select#autocomplete), which indicates whether the value of the control can be automatically completed by the browser.
- `HTMLSelectElement.disabled`
  - : A boolean value reflecting the [`disabled`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/select#disabled) HTML attribute, which indicates whether the control is disabled. If it is disabled, it does not accept clicks.
- `HTMLSelectElement.form` (read-only)
  - : An `HTMLFormElement` referencing the form that this element is associated with. If the element is not associated with of a `<form>` element, then it returns `null`.
- `HTMLSelectElement.labels` (read-only)
  - : A `NodeList` of `<label>` elements associated with the element.
- `HTMLSelectElement.length`
  - : An `unsigned long` The number of `<option>` elements in this `select` element.
- `HTMLSelectElement.multiple`
  - : A boolean value reflecting the [`multiple`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/select#multiple) HTML attribute, which indicates whether multiple items can be selected.
- `HTMLSelectElement.name`
  - : A string reflecting the [`name`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/select#name) HTML attribute, containing the name of this control used by servers and DOM search functions.
- `HTMLSelectElement.options` (read-only)
  - : An `HTMLOptionsCollection` representing the set of `<option>` (`HTMLOptionElement`) elements contained by this element.
- `HTMLSelectElement.required`
  - : A boolean value reflecting the [`required`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/select#required) HTML attribute, which indicates whether the user is required to select a value before submitting the form.
- `HTMLSelectElement.selectedIndex`
  - : A `long` reflecting the index of the first selected `<option>` element. The value `-1` indicates no element is selected.
- `HTMLSelectElement.selectedOptions` (read-only)
  - : An `HTMLCollection` representing the set of `<option>` elements that are selected.
- `HTMLSelectElement.size`
  - : A `long` reflecting the [`size`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/select#size) HTML attribute, which contains the number of visible items in the control. The default is 1, unless `multiple` is `true`, in which case it is 4.
- `HTMLSelectElement.type` (read-only)
  - : A string representing the form control's type. When `multiple` is `true`, it returns `"select-multiple"`; otherwise, it returns `"select-one"`.
- `HTMLSelectElement.validationMessage` (read-only)
  - : A string representing a localized message that describes the validation constraints that the control does not satisfy (if any). This attribute is the empty string if the control is not a candidate for constraint validation (`willValidate` is false), or it satisfies its constraints.
- `HTMLSelectElement.validity` (read-only)
  - : A `ValidityState` reflecting the validity state that this control is in.
- `HTMLSelectElement.value`
  - : A string reflecting the value of the form control. Returns the `value` property of the first selected option element if there is one, otherwise the empty string.
- `HTMLSelectElement.willValidate` (read-only)
  - : A boolean value that indicates whether the button is a candidate for constraint validation. It is `false` if any conditions bar it from constraint validation.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLSelectElement. Licence: CC BY-SA 2.5, code examples CC0.
