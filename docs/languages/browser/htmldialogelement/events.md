# HTMLDialogElement: Events

_Also inherits events from its parent interface, `HTMLElement`._

Listen to these events using `addEventListener()` or by assigning an event listener to the `oneventname` property of this interface.

- `cancel`
  - : Fired when the dialog is requested to close, whether with the escape key, or via the `requestClose()` method. If the event is canceled (via `Event.preventDefault()`), the dialog will remain open. If not canceled, the dialog will close and the `close` event will be fired.
- `close`
  - : Fired when the dialog is closed.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLDialogElement. Licence: CC BY-SA 2.5, code examples CC0.
