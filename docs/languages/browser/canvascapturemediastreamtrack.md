# CanvasCaptureMediaStreamTrack

The **`CanvasCaptureMediaStreamTrack`** interface of the `Media Capture and Streams API` represents the video track contained in a `MediaStream` being generated from a `<canvas>` following a call to `HTMLCanvasElement.captureStream()`.

## Instance properties

_This interface inherits the properties of its parent, `MediaStreamTrack`._

- `CanvasCaptureMediaStreamTrack.canvas` (read-only)
  - : Returns the `HTMLCanvasElement` object whose surface is captured in real-time.

## Instance methods

_This interface inherits the methods of its parent, `MediaStreamTrack`._

- `CanvasCaptureMediaStreamTrack.requestFrame()`
  - : Manually forces a frame to be captured and sent to the stream. This lets applications that wish to specify the frame capture times directly do so, if they specified a `frameRate` of 0 when calling `captureStream()`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CanvasCaptureMediaStreamTrack. Licence: CC BY-SA 2.5, code examples CC0.
