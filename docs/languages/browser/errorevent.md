# ErrorEvent

The **`ErrorEvent`** interface represents events providing information related to errors in scripts or in files.

## Constructor

- `ErrorEvent()`
  - : Creates an `ErrorEvent` event with the given parameters.

## Instance properties

_Also inherits properties from its parent `Event`_.

- `ErrorEvent.message` (read-only)
  - : A string containing a human-readable error message describing the problem.
- `ErrorEvent.filename` (read-only)
  - : A string containing the name of the script file in which the error occurred.
- `ErrorEvent.lineno` (read-only)
  - : An integer containing the line number of the script file on which the error occurred.
- `ErrorEvent.colno` (read-only)
  - : An integer containing the column number of the script file on which the error occurred.
- `ErrorEvent.error` (read-only)
  - : A JavaScript value, such as an `Error` or `DOMException`, representing the error associated with this event.

## Instance methods

_Inherits methods from its parent `Event`_.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/ErrorEvent. Licence: CC BY-SA 2.5, code examples CC0.
