# PresentationRequest

> This is experimental.

A `PresentationRequest` object is used to initiate or reconnect to a presentation made by a [controlling browsing context](https://www.w3.org/TR/presentation-api/#dfn-controlling-browsing-context). The `PresentationRequest` object _MUST_ be implemented in a [controlling browsing context](https://www.w3.org/TR/presentation-api/#dfn-controlling-browsing-context) provided by a [controlling user agent](https://www.w3.org/TR/presentation-api/#dfn-controlling-user-agent).

When a `PresentationRequest` is constructed, the given `urls` _MUST_ be used as the list of _presentation request URLs_ which are each a possible [presentation URL](https://www.w3.org/TR/presentation-api/#dfn-presentation-url) for the `PresentationRequest` instance.

## Constructor

- `PresentationRequest()` (experimental)
  - : Creates a `PresentationRequest`.

## Instance properties

None

## Instance methods

- `PresentationRequest.start()` (experimental)
  - : Returns a `Promise` that resolves with a `PresentationConnection` after the user agent prompts the user to select a display and grant permission to use that display.
- `PresentationRequest.reconnect()` (experimental)
  - : When the `reconnect(presentationId)` method is called on a `PresentationRequest` _presentationRequest_, the [user agent](https://www.w3.org/TR/presentation-api/#dfn-user-agents) _MUST_ run the following steps to _reconnect to a presentation_.
- `PresentationRequest.getAvailability()` (experimental)
  - : When the `getAvailability()` method is called, the user agent _MUST_ run the steps as the link.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/PresentationRequest. Licence: CC BY-SA 2.5, code examples CC0.
