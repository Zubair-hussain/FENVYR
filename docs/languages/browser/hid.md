# HID

> This is experimental.

The **`HID`** interface provides methods for connecting to _HID devices_, listing attached HID devices and event handlers for connected HID devices.

## Instance properties

_This interface also inherits properties of its parent, `EventTarget`._

## Instance methods

_This interface also inherits methods of its parent, `EventTarget`._

- `getDevices()` (experimental)
  - : Returns a `Promise` that resolves with an array of connected HID devices that the user has previously been granted access to in response to a `requestDevice()` call.
- `requestDevice()` (experimental)
  - : Returns a `Promise` that resolves with an array of connected `HIDDevice` objects. Calling this function will trigger the user agent's permission flow in order to gain permission to access one selected device from the returned list of devices.

### Events

- `connect` (experimental)
  - : Fired when an HID device is connected.
- `disconnect` (experimental)
  - : Fired when an HID device is disconnected.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HID. Licence: CC BY-SA 2.5, code examples CC0.
