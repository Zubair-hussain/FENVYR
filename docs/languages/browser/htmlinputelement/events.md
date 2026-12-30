# HTMLInputElement: Events

_Also inherits events from its parent interface, `HTMLElement`._

Listen to these events using `addEventListener()` or by assigning an event listener to the `oneventname` property of this interface:

- `cancel` event
  - : Fired when the user cancels the file picker dialog via the <kbd>Esc</kbd> key or the cancel button and when the user re-selects the same files that were previously selected.
- `invalid` event
  - : Fired when an element does not satisfy its constraints during constraint validation.
- `search` event (not standard)
  - : Fired when a search is initiated on an `<input>` of `type="search"`.
- `select` event
  - : Fired when some text has been selected.
- `selectionchange` event
  - : Fires when the text selection in an `<input>` element has been changed.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLInputElement. Licence: CC BY-SA 2.5, code examples CC0.
