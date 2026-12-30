# VRPose

> This is not standard.

The **`VRPose`** interface of the [WebVR API](https://developer.mozilla.org/en-US/docs/Web/API/WebVR_API) represents the state of a VR sensor at a given timestamp (which includes orientation, position, velocity, and acceleration information).

> [!NOTE]
> This interface was part of the old [WebVR API](https://immersive-web.github.io/webvr/spec/1.1/). It has been superseded by the [WebXR Device API](https://immersive-web.github.io/webxr/).

This interface is accessible through the `VRDisplay.getPose()` and `VRDisplay.getFrameData()` methods. `VRDisplay.getPose()` is deprecated.

## Instance properties

- `VRPose.position` (deprecated) (read-only) (not standard)
  - : Returns the position of the `VRDisplay` at the current `VRFrameData.timestamp` as a 3D vector
- `VRPose.linearVelocity` (deprecated) (read-only) (not standard)
  - : Returns the linear velocity of the `VRDisplay` at the current `VRFrameData.timestamp`, in meters per second.
- `VRPose.linearAcceleration` (deprecated) (read-only) (not standard)
  - : Returns the linear acceleration of the `VRDisplay` at the current `VRFrameData.timestamp`, in meters per second per second.
- `VRPose.orientation` (deprecated) (read-only) (not standard)
  - : Returns the orientation of the sensor at the current `VRFrameData.timestamp`, as a quaternion value.
- `VRPose.angularVelocity` (deprecated) (read-only) (not standard)
  - : Returns the angular velocity of the `VRDisplay` at the current `VRFrameData.timestamp`, in radians per second.
- `VRPose.angularAcceleration` (deprecated) (read-only) (not standard)
  - : Returns the angular acceleration of the `VRDisplay` at the current `VRFrameData.timestamp`, in meters per second per second.

## Examples

See [`VRDisplay.getFrameData()`](https://developer.mozilla.org/en-US/docs/Web/API/VRDisplay/getFrameData#examples) for example code.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/VRPose. Licence: CC BY-SA 2.5, code examples CC0.
