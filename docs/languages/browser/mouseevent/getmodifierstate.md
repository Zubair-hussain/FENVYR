# MouseEvent: getModifierState() method

The **`MouseEvent.getModifierState()`** method returns the current state of the specified modifier key: `true` if the modifier is active (i.e., the modifier key is pressed or locked), otherwise, `false`.

See `KeyboardEvent.getModifierState()` for details.

## Syntax

```js
getModifierState(key)
```

### Parameters

- `key`
  - : A modifier key value.
    The value must be one of the `KeyboardEvent.key` values which represent modifier keys or `"Accel"` (deprecated).
    This is case-sensitive.

### Return value

A boolean value.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/MouseEvent/getModifierState. Licence: CC BY-SA 2.5, code examples CC0.
