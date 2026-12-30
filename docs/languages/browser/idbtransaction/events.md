# IDBTransaction: Events

Listen to these events using `addEventListener()` or by assigning an event listener to the `oneventname` property of this interface.

- [`abort`](https://developer.mozilla.org/en-US/docs/Web/API/IDBTransaction/abort_event)
  - : An event fired when the `IndexedDB` transaction is aborted.
    Also available via the `onabort` property; this event bubbles to `IDBDatabase`.
- [`complete`](https://developer.mozilla.org/en-US/docs/Web/API/IDBTransaction/complete_event)
  - : An event fired when the transaction successfully completes.
    Also available via the `oncomplete` property.
- [`error`](https://developer.mozilla.org/en-US/docs/Web/API/IDBTransaction/error_event)
  - : An event fired when a request returns an error and the event bubbles up to the connection object (`IDBDatabase`).
    Also available via the `onerror` property.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/IDBTransaction. Licence: CC BY-SA 2.5, code examples CC0.
