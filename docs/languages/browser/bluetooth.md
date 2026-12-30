# Bluetooth

> This is experimental.

The **`Bluetooth`** interface of the [Web Bluetooth API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Bluetooth_API) provides methods to query Bluetooth availability and request access to devices.

## Instance properties

_Inherits properties from its parent `EventTarget`._

## Instance methods

- `Bluetooth.getAvailability()` (experimental)
  - : Returns a `Promise` that resolves to a boolean value indicating whether the user agent can support Bluetooth. Some user agents let the user configure an option that specifies what value is returned by this method.
- `Bluetooth.getDevices()` (experimental)
  - : Returns a `Promise` that resolves to an array of `BluetoothDevice`s this origin is allowed to access. Permission is obtained via previous calls to `Bluetooth.requestDevice()`.
- `Bluetooth.requestDevice()` (experimental)
  - : Returns a `Promise` that resolves to a `BluetoothDevice` object matching the specified options.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Bluetooth. Licence: CC BY-SA 2.5, code examples CC0.
