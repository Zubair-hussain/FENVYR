# XRView: Instance properties

- `eye` (read-only) (experimental)
  - : Which of the two eyes (`left`) or (`right`) for which this `XRView` represents the perspective. This value is used to ensure that any content which is pre-rendered for presenting to a specific eye is distributed or positioned correctly. The value can also be `none` if the `XRView` is presenting monoscopic data (such as a 2D image, a fullscreen view of text, or a close-up view of something that doesn't need to appear in 3D).
- `isFirstPersonObserver` (read-only) (experimental)
  - : Returns a boolean indicating if the `XRView` is a first-person observer view.
- `index` (read-only) (experimental)
  - : Returns a number specifying the index of the current `XRView` in the `XRViewerPose.views` array.
- `projectionMatrix` (read-only) (experimental)
  - : The projection matrix that will transform the scene to appear correctly given the point-of-view indicated by `eye`. This matrix should be used directly in order to avoid presentation distortions that may lead to potentially serious user discomfort.
- `recommendedViewportScale` (read-only) (experimental)
  - : The recommended viewport scale value that you can use for `requestViewportScale()` if the user agent has such a recommendation; [`null`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/null) otherwise.
- `transform` (read-only) (experimental)
  - : An `XRRigidTransform` which describes the current position and orientation of the viewpoint in relation to the `XRReferenceSpace` specified when `getViewerPose()` was called on the `XRFrame` being rendered.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/XRView. Licence: CC BY-SA 2.5, code examples CC0.
