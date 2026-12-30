# ClipboardEvent

The **`ClipboardEvent`** interface of the [Clipboard API](https://developer.mozilla.org/en-US/docs/Web/API/Clipboard_API) represents events providing information related to modification of the clipboard, that is `cut`, `copy`, and `paste` events.

## Constructor

- `ClipboardEvent()`
  - : Creates a `ClipboardEvent` event with the given parameters.

## Instance properties

_Also inherits properties from its parent `Event`_.

- `ClipboardEvent.clipboardData` (read-only)
  - : A `DataTransfer` object containing the data affected by the user-initiated `cut`, `copy`, or `paste` operation, along with its MIME type.

## Instance methods

_No specific methods; inherits methods from its parent `Event`_.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/ClipboardEvent. Licence: CC BY-SA 2.5, code examples CC0.
