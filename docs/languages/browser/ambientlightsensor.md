# AmbientLightSensor

> This is experimental.

The **`AmbientLightSensor`** interface of the [Sensor APIs](https://developer.mozilla.org/en-US/docs/Web/API/Sensor_APIs) returns the current light level or illuminance of the ambient light around the hosting device.

To use this sensor, the user must grant permission to the `'ambient-light-sensor'` device sensor through the [Permissions API](https://developer.mozilla.org/en-US/docs/Web/API/Permissions_API).

This feature may be blocked by a [Permissions Policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Permissions_Policy) set on your server.

## Constructor

- `AmbientLightSensor()` (experimental)
  - : Creates a new `AmbientLightSensor` object.

## Instance properties

- `AmbientLightSensor.illuminance` (read-only) (experimental)
  - : Returns the current light level in [lux](https://en.wikipedia.org/wiki/Lux) of the ambient light level around the hosting device.

## Instance methods

_`AmbientLightSensor` doesn't have own methods. However, it inherits methods from its parent interfaces, `Sensor` and `EventTarget`._

## Events

_`AmbientLightSensor` doesn't have own events. However, it inherits events from its parent interface, `Sensor`._

## Example

```js
if ("AmbientLightSensor" in window) {
  const sensor = new AmbientLightSensor();
  sensor.addEventListener("reading", (event) => {
    console.log("Current light level:", sensor.illuminance);
  });
  sensor.addEventListener("error", (event) => {
    console.log(event.error.name, event.error.message);
  });
  sensor.start();
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/AmbientLightSensor. Licence: CC BY-SA 2.5, code examples CC0.
