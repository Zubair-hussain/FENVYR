# Presentation API: Interfaces

- `Presentation`
  - : In controlling browsing context, the `Presentation` interface provides a mechanism to override the browser default behavior of launching presentation to external screen. In receiving browsing context, `Presentation` interface provides the access to the available presentation connections.
- `PresentationRequest`
  - : Initiates or reconnects to a presentation made by a controlling browsing context.
- `PresentationAvailability`
  - : A [PresentationAvailability](https://developer.mozilla.org/en-US/docs/Web/API/PresentationAvailability) object is associated with available presentation displays and represents the _presentation display availability_ for a presentation request.
- `PresentationConnectionAvailableEvent`
  - : The `PresentationConnectionAvailableEvent` is fired on a [`PresentationRequest`](https://developer.mozilla.org/en-US/docs/Web/API/PresentationRequest) when a connection associated with the object is created.
- `PresentationConnection`
  - : Each presentation connection is represented by a [PresentationConnection](https://developer.mozilla.org/en-US/docs/Web/API/PresentationConnection) object.
- `PresentationConnectionCloseEvent`
  - : A `PresentationConnectionCloseEvent` is fired when a presentation connection enters a `closed` state.
- `PresentationReceiver`
  - : The [PresentationReceiver](https://developer.mozilla.org/en-US/docs/Web/API/PresentationReceiver) allows a receiving browsing context to access the controlling browsing contexts and communicate with them.
- `PresentationConnectionList`
  - : `PresentationConnectionList` represents the collection of non-terminated presentation connections. It is also a monitor for the event of new available presentation connection.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Presentation_API. Licence: CC BY-SA 2.5, code examples CC0.
