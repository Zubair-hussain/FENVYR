# HTMLSelectElement: Instance methods

_This interface inherits the methods of `HTMLElement`, and of `Element` and `Node`._

- `HTMLSelectElement.add()`
  - : Adds an element to the collection of `option` elements for this `select` element.
- `HTMLSelectElement.checkValidity()`
  - : Checks whether the element has any constraints and whether it satisfies them. If the element fails its constraints, the browser fires a cancelable `invalid` event at the element (and returns `false`).
- `HTMLSelectElement.item()`
  - : Gets an item from the options collection for this `<select>` element. You can also access an item by specifying the index in square brackets or parentheses, without calling this method explicitly.
- `HTMLSelectElement.namedItem()`
  - : Gets the item in the options collection with the specified name. The name string can match either the `id` or the `name` attribute of an option node. You can also access an item by specifying the name in square brackets or parentheses, without calling this method explicitly.
- `HTMLSelectElement.remove()`
  - : Removes the element at the specified index from the options collection for this `select` element.
- `HTMLSelectElement.reportValidity()`
  - : This method reports the problems with the constraints on the element, if any, to the user. If there are problems, it fires a cancelable `invalid` event at the element, and returns `false`; if there are no problems, it returns `true`.
- `HTMLSelectElement.setCustomValidity()`
  - : Sets the custom validity message for the selection element to the specified message. Use the empty string to indicate that the element does _not_ have a custom validity error.
- `showPicker()`
  - : Shows the option picker.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLSelectElement. Licence: CC BY-SA 2.5, code examples CC0.
