# HIDConnectionEvent

> This is experimental.

The **`HIDConnectionEvent`** interface of the [WebHID API](https://developer.mozilla.org/en-US/docs/Web/API/WebHID_API) represents HID connection events, and is the event type passed to `connect` and `disconnect` event handlers when a device's connection state changes.

## Constructor

- `HIDConnectionEvent()` (experimental)
  - : Returns a new `HIDConnectionEvent` object. Typically this constructor is not used as events are created when a device's connection state changes.

## Instance properties

_This interface also inherits properties from `Event`._

- `HIDConnectionEvent.device` (read-only) (experimental)
  - : Returns the `HIDDevice` instance representing the device associated with the connection event.

## Examples

The following example registers event listeners for `connect` and `disconnect` events, then prints the `HIDDevice.productName` to the console.

```js
navigator.hid.addEventListener("connect", ({ device }) => {
  console.log(`HID connected: ${device.productName}`);
});

navigator.hid.addEventListener("disconnect", ({ device }) => {
  console.log(`HID disconnected: ${device.productName}`);
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HIDConnectionEvent. Licence: CC BY-SA 2.5, code examples CC0.
