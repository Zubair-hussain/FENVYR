# GamepadPose

> This is not standard.

The **`GamepadPose`** interface of the [Gamepad API](https://developer.mozilla.org/en-US/docs/Web/API/Gamepad_API) represents the pose of a [WebVR](https://developer.mozilla.org/en-US/docs/Web/API/WebVR_API) controller at a given timestamp (which includes orientation, position, velocity, and acceleration information).

This interface is accessible through the `Gamepad.pose` property.

## Instance properties

- `GamepadPose.hasOrientation` (read-only) (deprecated) (not standard)
  - : Returns a boolean indicating whether the gamepad is capable of returning orientation information (`true`) or not (`false`).
- `GamepadPose.hasPosition` (read-only) (deprecated) (not standard)
  - : Returns a boolean indicating whether the gamepad is capable of returning position information (`true`) or not (`false`).
- `GamepadPose.position` (read-only) (deprecated) (not standard)
  - : Returns the position of the `Gamepad` as a 3D vector.
- `GamepadPose.linearVelocity` (read-only) (deprecated) (not standard)
  - : Returns the linear velocity of the `Gamepad`, in meters per second.
- `GamepadPose.linearAcceleration` (read-only) (deprecated) (not standard)
  - : Returns the linear acceleration of the `Gamepad`, in meters per second per second.
- `GamepadPose.orientation` (read-only) (deprecated) (not standard)
  - : Returns the orientation of the `Gamepad`, as a quaternion value.
- `GamepadPose.angularVelocity` (read-only) (deprecated) (not standard)
  - : Returns the angular velocity of the `Gamepad`, in radians per second.
- `GamepadPose.angularAcceleration` (read-only) (deprecated) (not standard)
  - : Returns the angular acceleration of the `Gamepad`, in meters per second per second.

## Examples

TBD.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/GamepadPose. Licence: CC BY-SA 2.5, code examples CC0.
