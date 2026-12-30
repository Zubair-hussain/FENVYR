# VRFrameData

> This is not standard.

The **`VRFrameData`** interface of the [WebVR API](https://developer.mozilla.org/en-US/docs/Web/API/WebVR_API) represents all the information needed to render a single frame of a VR scene; constructed by `VRDisplay.getFrameData()`.

> [!NOTE]
> This interface was part of the old [WebVR API](https://immersive-web.github.io/webvr/spec/1.1/). It has been superseded by the [WebXR Device API](https://immersive-web.github.io/webxr/).

## Constructor

- `VRFrameData()` (deprecated) (not standard)
  - : Creates a `VRFrameData` object instance.

## Instance properties

- `VRFrameData.leftProjectionMatrix` (deprecated) (read-only) (not standard)
  - : A `Float32Array` representing a 4x4 matrix that describes the projection to be used for the left eye's rendering.
- `VRFrameData.leftViewMatrix` (deprecated) (read-only) (not standard)
  - : A `Float32Array` representing a 4x4 matrix that describes the view transform to be used for the left eye's rendering.
- `VRFrameData.pose` (deprecated) (read-only) (not standard)
  - : The `VRPose` of the `VRDisplay` at the current `VRFrameData.timestamp`.
- `VRFrameData.rightProjectionMatrix` (deprecated) (read-only) (not standard)
  - : A `Float32Array` representing a 4x4 matrix that describes the projection to be used for the right eye's rendering.
- `VRFrameData.rightViewMatrix` (deprecated) (read-only) (not standard)
  - : A `Float32Array` representing a 4x4 matrix that describes the view transform to be used for the right eye's rendering.
- `VRFrameData.timestamp` (deprecated) (read-only) (not standard)
  - : A constantly increasing timestamp value representing the time a frame update occurred.

## Examples

See [`VRDisplay.getFrameData()`](https://developer.mozilla.org/en-US/docs/Web/API/VRDisplay/getFrameData#examples) for example code.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/VRFrameData. Licence: CC BY-SA 2.5, code examples CC0.
