# KeyboardLayoutMap

> This is experimental.

The **`KeyboardLayoutMap`** interface of the `Keyboard API` is a read-only object with functions for retrieving the string associated with specific physical keys.

A `KeyboardLayoutMap` instance is a read-only [`Map`-like object](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Map#map-like_browser_apis), in which each key is a string identifying the unique physical key on the keyboard (a "key code"), and the corresponding value is the associated key attribute value (which may be affected by the keyboard layout, and so on).

A list of valid keys is found in the [UI Events KeyboardEvent code Values](https://w3c.github.io/uievents-code/) specification.

## Instance properties

- `KeyboardLayoutMap.size` (read-only) (experimental)
  - : Returns the number of elements in the `KeyboardLayoutMap` object.

## Instance methods

- `KeyboardLayoutMap[Symbol.iterator]()` (experimental)
  - : Returns a new [Iterator](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Iterator) object that contains the key/value pairs.
- `KeyboardLayoutMap.entries()` (experimental)
  - : Returns a new [Iterator](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Iterator) object that contains the key/value pairs.
- `KeyboardLayoutMap.forEach()` (experimental)
  - : Executes a provided function once for each element of `KeyboardLayoutMap`.
- `KeyboardLayoutMap.get()` (experimental)
  - : Returns the element with the given key from the `KeyboardLayoutMap` object.
- `KeyboardLayoutMap.has()` (experimental)
  - : Returns a boolean indicating whether the `KeyboardLayoutMap` object has an element with the specified key.
- `KeyboardLayoutMap.keys()` (experimental)
  - : Returns a new [Iterator](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Iterator) object that contains the keys for each index in the `KeyboardLayoutMap` object.
- `KeyboardLayoutMap.values()` (experimental)
  - : Returns a new [Iterator](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Iterator) object that contains the values for each index in the `KeyboardLayoutMap` object.

## Examples

The following example demonstrates how to get the location- or layout-specific string associated with the keyboard code that corresponds to the 'W' key on an English QWERTY keyboard.

```js
navigator.keyboard.getLayoutMap().then((keyboardLayoutMap) => {
  const upKey = keyboardLayoutMap.get("KeyW");
  window.alert(`Press ${upKey} to move up.`);
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/KeyboardLayoutMap. Licence: CC BY-SA 2.5, code examples CC0.
