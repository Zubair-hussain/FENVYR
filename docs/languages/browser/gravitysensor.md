# GravitySensor

The **`GravitySensor`** interface of the [Sensor APIs](https://developer.mozilla.org/en-US/docs/Web/API/Sensor_APIs) provides on each reading the gravity applied to the device along all three axes.

To use this sensor, the user must grant permission to the `'accelerometer'` device sensor through the [Permissions API](https://developer.mozilla.org/en-US/docs/Web/API/Permissions_API). In addition, this feature may be blocked by a [Permissions Policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Permissions_Policy) set on your server.

## Constructor

- `GravitySensor()`
  - : Creates a new `GravitySensor` object.

## Instance properties

_Inherits properties from its ancestors, `Accelerometer`, `Sensor`, and `EventTarget`._

## Instance methods

_`GravitySensor` doesn't have own methods. However, it inherits methods from its parent interfaces, `Sensor` and `EventTarget`._

## Events

_`GravitySensor` doesn't have own events. However, it inherits events from its parent interface, `Sensor`._

## Example

Gravity is typically read in the `reading` event callback. In the example below this occurs sixty times a second.

```js
let gravitySensor = new GravitySensor({ frequency: 60 });

gravitySensor.addEventListener("reading", (e) => {
  console.log(`Gravity along the X-axis ${gravitySensor.x}`);
  console.log(`Gravity along the Y-axis ${gravitySensor.y}`);
  console.log(`Gravity along the Z-axis ${gravitySensor.z}`);
});

gravitySensor.start();
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/GravitySensor. Licence: CC BY-SA 2.5, code examples CC0.
