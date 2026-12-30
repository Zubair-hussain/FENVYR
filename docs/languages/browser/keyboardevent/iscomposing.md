# KeyboardEvent: isComposing property

The **`KeyboardEvent.isComposing`** read-only property returns
a boolean value indicating if the event is fired within a composition
session, i.e., after `compositionstart`
and before `compositionend`.

## Value

A boolean.

## Examples

```js
const kbdEvent = new KeyboardEvent("syntheticKey", false);
console.log(kbdEvent.isComposing); // return false
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/KeyboardEvent/isComposing. Licence: CC BY-SA 2.5, code examples CC0.
