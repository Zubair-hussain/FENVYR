# DevicePosture

> This is experimental.

The **`DevicePosture`** interface of the `Device Posture API` represents the device's posture, that is, whether the viewport is in a flat or folded state.

## Instance properties

_Inherits properties from its parent, `EventTarget`._

- `type` (read-only) (experimental)
  - : Returns the device's current posture.

## Events

- `change` (experimental)
  - : Fires when the device's posture changes.

## Examples

```js
const postureOutput = document.getElementById("currentPosture");

function reportPostureOutput() {
  // type property returns "continuous" or "folded"
  postureOutput.textContent = `Device posture: ${navigator.devicePosture.type}`;
}

navigator.devicePosture.addEventListener("change", reportPostureOutput);
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/DevicePosture. Licence: CC BY-SA 2.5, code examples CC0.
