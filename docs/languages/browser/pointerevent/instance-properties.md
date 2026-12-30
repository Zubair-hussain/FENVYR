# PointerEvent: Instance properties

_This interface inherits properties from `MouseEvent` and `Event`._

- `PointerEvent.altitudeAngle` (read-only)
  - : Represents the angle between a transducer (a pointer or stylus) axis and the X-Y plane of a device screen.
- `PointerEvent.azimuthAngle` (read-only)
  - : Represents the angle between the Y-Z plane and the plane containing both the transducer (a pointer or stylus) axis and the Y axis.
- `PointerEvent.persistentDeviceId` (read-only)
  - : A unique identifier for the pointing device generating the `PointerEvent`.
- `PointerEvent.pointerId` (read-only)
  - : A unique identifier for the pointer causing the event.
- `PointerEvent.width` (read-only)
  - : The width (magnitude on the X axis), in CSS pixels, of the contact geometry of the pointer.
- `PointerEvent.height` (read-only)
  - : The height (magnitude on the Y axis), in CSS pixels, of the contact geometry of the pointer.
- `PointerEvent.pressure` (read-only)
  - : The normalized pressure of the pointer input in the range `0` to `1`, where `0` and `1` represent the minimum and maximum pressure the hardware is capable of detecting, respectively.
- `PointerEvent.tangentialPressure` (read-only)
  - : The normalized tangential pressure of the pointer input (also known as barrel pressure or [cylinder stress](https://en.wikipedia.org/wiki/Cylinder_stress)) in the range `-1` to `1`, where `0` is the neutral position of the control.
- `PointerEvent.tiltX` (read-only)
  - : The plane angle (in degrees, in the range of `-90` to `90`) between the Y–Z plane and the plane containing both the pointer (e.g., pen stylus) axis and the Y axis.
- `PointerEvent.tiltY` (read-only)
  - : The plane angle (in degrees, in the range of `-90` to `90`) between the X–Z plane and the plane containing both the pointer (e.g., pen stylus) axis and the X axis.
- `PointerEvent.twist` (read-only)
  - : The clockwise rotation of the pointer (e.g., pen stylus) around its major axis in degrees, with a value in the range `0` to `359`.
- `PointerEvent.pointerType` (read-only)
  - : Indicates the device type that caused the event (mouse, pen, touch, etc.).
- `PointerEvent.isPrimary` (read-only)
  - : Indicates if the pointer represents the primary pointer of this pointer type.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/PointerEvent. Licence: CC BY-SA 2.5, code examples CC0.
