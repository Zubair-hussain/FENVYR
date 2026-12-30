# OverconstrainedError

The **`OverconstrainedError`** interface of the [Media Capture and Streams API](https://developer.mozilla.org/en-US/docs/Web/API/Media_Capture_and_Streams_API) indicates that the set of desired capabilities for the current `MediaStreamTrack` cannot currently be met. When this event is thrown on a MediaStreamTrack, it is muted until either the current constraints can be established or until satisfiable constraints are applied.

## Constructor

- `OverconstrainedError()`
  - : Creates a new `OverconstrainedError` object.

## Instance properties

_Also inherits properties from its parent interface, `DOMException`._

- `OverconstrainedError.constraint` (read-only)
  - : Returns the constraint that was supplied in the constructor, meaning the constraint that was not satisfied.

## Instance methods

_Also inherits methods from its parent interface, `DOMException`._

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/OverconstrainedError. Licence: CC BY-SA 2.5, code examples CC0.
