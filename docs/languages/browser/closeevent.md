# CloseEvent

A `CloseEvent` is sent to clients using WebSockets when the connection is closed. This is delivered to the listener indicated by the `WebSocket` object's `onclose` attribute.

## Constructor

- `CloseEvent()`
  - : Creates a new `CloseEvent`.

## Instance properties

_This interface also inherits properties from its parent, `Event`._

- `CloseEvent.code` (read-only)
  - : Returns an `unsigned short` containing the close code.
- `CloseEvent.reason` (read-only)
  - : Returns a string indicating the reason the server closed the connection. This is specific to the particular server and sub-protocol.
- `CloseEvent.wasClean` (read-only)
  - : Returns a boolean value that Indicates whether or not the connection was cleanly closed.

## Instance methods

_This interface also inherits methods from its parent, `Event`._

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CloseEvent. Licence: CC BY-SA 2.5, code examples CC0.
