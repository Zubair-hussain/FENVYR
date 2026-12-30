# Navigator: getBattery() method

The **`getBattery()`** method provides information about the system's battery.
It returns a battery promise, which resolves with a `BatteryManager` object providing some properties to get the battery status also some events you can handle to monitor the battery status.
This implements the `Battery Status API`; see that documentation for additional details, a guide to using the API, and sample code.

Since Chrome 103, the `Navigator.getBattery()` method of `Battery Status API` only expose to secure context.

> [!NOTE]
> Access to this feature may be controlled by the `Permissions-Policy` directive `battery`.

## Syntax

```js
getBattery()
```

### Parameters

None.

### Return value

A `Promise` that fulfills with a `BatteryManager` object which you can use to get information about the battery's state.

### Exceptions

- `NotAllowedError` `DOMException`
  - : Use of this feature was blocked by a [Permissions Policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Permissions_Policy).

- `SecurityError` `DOMException`
  - : The User Agent does not expose battery information to insecure contexts and this method was called from an insecure context.

## Examples

This example fetches the current charging state of the battery and establishes a handler for the `chargingchange` event, so that the charging state is recorded whenever it changes.

```js
let batteryIsCharging = false;

navigator.getBattery().then((battery) => {
  batteryIsCharging = battery.charging;

  battery.addEventListener("chargingchange", () => {
    batteryIsCharging = battery.charging;
  });
});
```

For more examples and details, see `Battery Status API`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator/getBattery. Licence: CC BY-SA 2.5, code examples CC0.
