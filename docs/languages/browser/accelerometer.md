# Accelerometer

> This is experimental.

The **`Accelerometer`** interface of the [Sensor APIs](https://developer.mozilla.org/en-US/docs/Web/API/Sensor_APIs) provides on each reading the acceleration applied to the device along all three axes.

To use this sensor, the user must grant permission to the `'accelerometer'`, device sensor through the [Permissions API](https://developer.mozilla.org/en-US/docs/Web/API/Permissions_API).

This feature may be blocked by a [Permissions Policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Permissions_Policy) set on your server.

## Constructor

- `Accelerometer()` (experimental)
  - : Creates a new `Accelerometer` object.

## Instance properties

_In addition to the properties listed below, `Accelerometer` inherits properties from its parent interfaces, `Sensor` and `EventTarget`._

- `Accelerometer.x` (read-only) (experimental)
  - : Returns a double containing the acceleration of the device along the device's x axis.
- `Accelerometer.y` (read-only) (experimental)
  - : Returns a double containing the acceleration of the device along the device's y axis.
- `Accelerometer.z` (read-only) (experimental)
  - : Returns a double containing the acceleration of the device along the device's z axis.

## Instance methods

_`Accelerometer` doesn't have its own methods. However, it inherits methods from its parent interfaces, `Sensor` and `EventTarget`._

## Events

_`Accelerometer` doesn't have its own events. However, it inherits events from its parent interface, `Sensor`._

## Example

Acceleration is typically read in the `reading` event callback. In the example below this occurs sixty times a second.

```js
const acl = new Accelerometer({ frequency: 60 });
acl.addEventListener("reading", () => {
  console.log(`Acceleration along the X-axis ${acl.x}`);
  console.log(`Acceleration along the Y-axis ${acl.y}`);
  console.log(`Acceleration along the Z-axis ${acl.z}`);
});

acl.start();
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Accelerometer. Licence: CC BY-SA 2.5, code examples CC0.
