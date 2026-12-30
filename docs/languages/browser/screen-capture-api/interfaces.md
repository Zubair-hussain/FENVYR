# Screen Capture API: Interfaces

- `BrowserCaptureMediaStreamTrack`
  - : Represents a single video track; extends the `MediaStreamTrack` class with methods to limit the part of a self-capture stream (for example, a user's screen or window) that is captured.
- `CaptureController`
  - : Provides methods that can be used to further manipulate a captured display surface (captured via `MediaDevices.getDisplayMedia()`). A `CaptureController` object is associated with a captured display surface by passing it into a `getDisplayMedia()` call as the value of the options object's `controller` property.
- `CropTarget`
  - : Provides a static method, `fromElement()`, which returns a `CropTarget` instance that can be used to crop a captured video track to the area in which a specified element is rendered.
- `RestrictionTarget`
  - : Provides a static method, `fromElement()`, which returns a `RestrictionTarget` instance that can be used to restrict a captured video track to a specified DOM element.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Screen_Capture_API. Licence: CC BY-SA 2.5, code examples CC0.
