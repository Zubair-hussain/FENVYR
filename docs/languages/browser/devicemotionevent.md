# DeviceMotionEvent

The **`DeviceMotionEvent`** interface of the `Device Orientation Events` provides web developers with information about the speed of changes for the device's position and orientation.

> [!WARNING]
> Currently, Firefox and Chrome do not handle the coordinates the same way. Take care about this while using them.

## Constructor

- `DeviceMotionEvent()`
  - : Creates a new `DeviceMotionEvent`.

## Instance properties

- `DeviceMotionEvent.acceleration` (read-only)
  - : An object giving the acceleration of the device on the three axis X, Y and Z. Acceleration is expressed in [m/s²](https://en.wikipedia.org/wiki/Meter_per_second_squared).
- `DeviceMotionEvent.accelerationIncludingGravity` (read-only)
  - : An object giving the acceleration of the device on the three axis X, Y and Z with the effect of gravity. Acceleration is expressed in [m/s²](https://en.wikipedia.org/wiki/Meter_per_second_squared).
- `DeviceMotionEvent.rotationRate` (read-only)
  - : An object giving the rate of change of the device's orientation on the three orientation axis alpha, beta and gamma. Rotation rate is expressed in degrees per seconds.
- `DeviceMotionEvent.interval` (read-only)
  - : A number representing the interval of time, in milliseconds, at which data is obtained from the device.

## Static methods

- `DeviceMotionEvent.requestPermission()`
  - : Requests the user's permission to access device motion data from the accelerometer and gyroscope sensors. Returns a `Promise` that resolves with a string of `"granted"` or `"denied"`.

## Example

```js
window.addEventListener("devicemotion", (event) => {
  console.log(`${event.acceleration.x} m/s2`);
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/DeviceMotionEvent. Licence: CC BY-SA 2.5, code examples CC0.
