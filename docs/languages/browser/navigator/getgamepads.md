# Navigator: getGamepads() method

The **`Navigator.getGamepads()`** method returns an array of
`Gamepad` objects, one for each gamepad connected to the device.

Elements in the array may be `null` if a gamepad disconnects during a
session, so that the remaining gamepads retain the same index.

## Syntax

```js
getGamepads()
```

### Parameters

None.

### Return value

An `Array` of `Gamepad` objects, eventually empty.

### Exceptions

- `SecurityError` `DOMException`
  - : Use of this feature was blocked by a [Permissions Policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Permissions_Policy).

## Examples

```js
window.addEventListener("gamepadconnected", (e) => {
  const gp = navigator.getGamepads()[e.gamepad.index];
  console.log(
    `Gamepad connected at index ${gp.index}: ${gp.id} with ${gp.buttons.length} buttons, ${gp.axes.length} axes.`,
  );
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator/getGamepads. Licence: CC BY-SA 2.5, code examples CC0.
