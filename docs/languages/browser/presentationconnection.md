# PresentationConnection

> This is experimental.

The **`PresentationConnection`** interface of the [Presentation API](https://developer.mozilla.org/en-US/docs/Web/API/Presentation_API) provides methods and properties for managing a single presentation. Each [presentation connection](https://www.w3.org/TR/presentation-api/#dfn-presentation-connection) is represented by a `PresentationConnection` object. Both the [controlling user agent](https://www.w3.org/TR/presentation-api/#dfn-controlling-user-agent) and [receiving user agent](https://www.w3.org/TR/presentation-api/#dfn-receiving-user-agent) _MUST_ implement `PresentationConnection`.

## Instance properties

- `PresentationConnection.binaryType` (experimental)
  - : Returns either blob or arrayBuffer. When a `PresentationConnection` object is created, its [`binaryType`](https://www.w3.org/TR/presentation-api/#idl-def-presentationconnection-binarytype) IDL attribute _MUST_ be set to the string [`"arraybuffer"`](https://www.w3.org/TR/presentation-api/#dom-binarytype-arraybuffer).
- `PresentationConnection.id` (read-only) (experimental)
  - : Provides the presentation connection identifier.
- `PresentationConnection.state` (read-only) (experimental)
  - : Returns the [presentation connection](https://www.w3.org/TR/presentation-api/#dfn-presentation-connection)'s current state.
- `PresentationConnection.url` (read-only) (experimental)
  - : Returns the URL used to create or reconnect to the presentation.

## Instance methods

- `PresentationConnection.close()` (experimental)
  - : Closes the current connection and sends a `PresentationConnectionCloseEvent` to `close` event.
- `PresentationConnection.send()` (experimental)
  - : Sends either binary or text data between a controlling browsing context and a presenting browsing context.
- `PresentationConnection.terminate()` (experimental)
  - : Terminates the current connection and fires `terminate` event.

## Events

- `close` (experimental)
  - : Fired when there is a call to `PresentationConnection.close()`.
- `connect` (experimental)
  - : Fired when a presentation connection is established.
- `message` (experimental)
  - : Fired when there is a call to `PresentationConnection.send()`.
- `terminate` (experimental)
  - : Fired when there is a call to `PresentationConnection.terminate()`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/PresentationConnection. Licence: CC BY-SA 2.5, code examples CC0.
