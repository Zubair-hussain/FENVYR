# PresentationConnectionCloseEvent

> This is experimental.

The **`PresentationConnectionCloseEvent`** interface of the [Presentation API](https://developer.mozilla.org/en-US/docs/Web/API/Presentation_API) is fired on a `PresentationConnection` when it is closed.

## Constructor

- `PresentationConnectionCloseEvent()` (experimental)
  - : Creates a new PresentationConnectionCloseEvent.

## Instance properties

- `PresentationConnectionCloseEvent.message` (read-only) (experimental)
  - : A human-readable message that provides more information about why the connection was closed.
- `PresentationConnectionCloseEvent.reason` (read-only) (experimental)
  - : Indicates why the connection was closed. This property takes one of the following values: `error`, `closed`, or `wentaway`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/PresentationConnectionCloseEvent. Licence: CC BY-SA 2.5, code examples CC0.
