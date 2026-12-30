# USBConnectionEvent

> This is experimental.

The **`USBConnectionEvent`** interface of the `WebUSB API` is the event type passed to `USB` `connect` and `disconnect` events when the user agent detects that a new USB device has been connected or disconnected.

## Constructor

- `USBConnectionEvent()` (experimental)
  - : Returns a `USBConnectionEvent` object.

## Instance properties

- `USBConnectionEvent.device` (read-only) (experimental)
  - : Returns a `USBDevice` object representing the current device.

## Examples

In the following example listening for connect and disconnect events is used to add and remove the devices from the user interface of an application.

```js
navigator.usb.addEventListener("connect", (event) => {
  // Add event.device to the UI.
});

navigator.usb.addEventListener("disconnect", (event) => {
  // Remove event.device from the UI.
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/USBConnectionEvent. Licence: CC BY-SA 2.5, code examples CC0.
