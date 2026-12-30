# BrowserCaptureMediaStreamTrack

> This is experimental.

The **`BrowserCaptureMediaStreamTrack`** interface of the `Screen Capture API` represents a single video track. It extends the `MediaStreamTrack` class with methods to limit the part of a self-capture stream (for example, a user's screen or window) that is captured.

## Instance methods

- `clone()` (experimental)
  - : Returns an uncropped, unrestricted clone of the original `BrowserCaptureMediaStreamTrack`.
- `cropTo()` (experimental)
  - : Crops a self-capture stream to the area in which a specified DOM element is rendered.
- `restrictTo()` (experimental)
  - : Restricts a self-capture stream to a specific DOM element.

## Examples

See [Using the Element Capture and Region Capture APIs](https://developer.mozilla.org/en-US/docs/Web/API/Screen_Capture_API/Element_Region_Capture) for in-context example code.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/BrowserCaptureMediaStreamTrack. Licence: CC BY-SA 2.5, code examples CC0.
