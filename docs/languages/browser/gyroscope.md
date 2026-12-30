# Gyroscope

The **`Gyroscope`** interface of the [Sensor APIs](https://developer.mozilla.org/en-US/docs/Web/API/Sensor_APIs) provides on each reading the angular velocity of the device along all three axes.

To use this sensor, the user must grant permission to the `'gyroscope'` device sensor through the [Permissions API](https://developer.mozilla.org/en-US/docs/Web/API/Permissions_API). In addition, this feature may be blocked by a [Permissions Policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Permissions_Policy) set on your server.

## Constructor

- `Gyroscope()`
  - : Creates a new `Gyroscope` object.

## Instance properties

- `Gyroscope.x` (read-only)
  - : Returns a double, containing the angular velocity of the device along the device's x axis.
- `Gyroscope.y` (read-only)
  - : Returns a double, containing the angular velocity of the device along the device's y axis.
- `Gyroscope.z` (read-only)
  - : Returns a double, containing the angular velocity of the device along the device's z axis.

## Instance methods

_`Gyroscope` doesn't have own methods. However, it inherits methods from its parent interfaces, `Sensor` and `EventTarget`._

## Events

_`Gyroscope` doesn't have own events. However, it inherits events from its parent interface, `Sensor`._

## Example

The gyroscope is typically read in the `reading` event callback. In the example below this occurs sixty times a second.

```js
let gyroscope = new Gyroscope({ frequency: 60 });

gyroscope.addEventListener("reading", (e) => {
  console.log(`Angular velocity along the X-axis ${gyroscope.x}`);
  console.log(`Angular velocity along the Y-axis ${gyroscope.y}`);
  console.log(`Angular velocity along the Z-axis ${gyroscope.z}`);
});
gyroscope.start();
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Gyroscope. Licence: CC BY-SA 2.5, code examples CC0.
