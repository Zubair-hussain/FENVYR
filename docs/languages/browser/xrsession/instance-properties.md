# XRSession: Instance properties

_In addition to the properties listed below, `XRSession` inherits properties from its parent interface, `EventTarget`._

- `depthDataFormat` (experimental) (read-only)
  - : Returns the depth-sensing data format with which the session was configured.
- `depthUsage` (experimental) (read-only)
  - : Returns the depth-sensing usage with which the session was configured.
- `domOverlayState` (experimental) (read-only)
  - : Provides information about the DOM overlay, if the feature is enabled.
- `enabledFeatures` (experimental) (read-only)
  - : Returns an array of granted [session features](https://developer.mozilla.org/en-US/docs/Web/API/XRSystem/requestSession#session_features).
- `environmentBlendMode` (experimental) (read-only)
  - : Returns this session's blend mode which denotes how much of the real-world environment is visible through the XR device and how the device will blend the device imagery with it.
- `inputSources` (experimental) (read-only)
  - : Returns a list of this session's `XRInputSource`s, each representing an input device used to control the camera and/or scene.
- `interactionMode` (experimental) (read-only)
  - : Returns this session's interaction mode, which describes the best space (according to the user agent) for the application to draw interactive UI for the current session.
- `preferredReflectionFormat` (experimental) (read-only)
  - : Returns this session's preferred reflection format used for lighting estimation texture data.
- `renderState` (experimental) (read-only)
  - : An `XRRenderState` object which contains options affecting how the imagery is rendered. This includes things such as the near and far clipping planes (distances defining how close and how far away objects can be and still get rendered), as well as field of view information.
- `visibilityState` (experimental) (read-only)
  - : A string indicating whether or not the session's imagery is visible to the user, and if so, if it's being visible but not currently the target for user events.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/XRSession. Licence: CC BY-SA 2.5, code examples CC0.
