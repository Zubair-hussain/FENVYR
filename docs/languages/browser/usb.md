# USB

> This is experimental.

The **`USB`** interface of the [WebUSB API](https://developer.mozilla.org/en-US/docs/Web/API/WebUSB_API) provides attributes and methods for finding and connecting USB devices from a web page.

Use `navigator.usb` to get access to the `USB` object.

The USB interface inherits from `EventTarget`.

## Instance properties

None.

## Instance methods

- `USB.getDevices()` (experimental)
  - : Returns a `Promise` that resolves with an array of `USBDevice` objects for paired attached devices.
- `USB.requestDevice()` (experimental)
  - : Returns a `Promise` that resolves with an instance of `USBDevice` if the specified device is found. Calling this function triggers the user agent's pairing flow.

## Events

- `connect` (experimental)
  - : Fired whenever a previously paired device is connected.
- `disconnect` (experimental)
  - : Fired whenever a paired device is disconnected.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/USB. Licence: CC BY-SA 2.5, code examples CC0.
