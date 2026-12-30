# MediaStreamTrackEvent

The **`MediaStreamTrackEvent`** interface of the `Media Capture and Streams API` represents events which indicate that a `MediaStream` has had tracks added to or removed from the stream through calls to [Media Capture and Streams API](https://developer.mozilla.org/en-US/docs/Web/API/Media_Capture_and_Streams_API) methods. These events are sent to the stream when these changes occur.

The events based on this interface are `addtrack` and `removetrack`.

## Constructor

- `MediaStreamTrackEvent()`
  - : Constructs a new `MediaStreamTrackEvent` with the specified configuration.

## Instance properties

_Also inherits properties from its parent interface, `Event`._

- `MediaStreamTrackEvent.track` (read-only)
  - : Returns a `MediaStreamTrack` object representing the track associated with the event.

## Instance methods

_Also inherits methods from its parent interface, `Event`._

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/MediaStreamTrackEvent. Licence: CC BY-SA 2.5, code examples CC0.
