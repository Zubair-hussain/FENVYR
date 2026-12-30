# Event: cancelBubble property

The **`cancelBubble`** property of the `Event`
interface is deprecated. Use `Event.stopPropagation()` instead.
Setting its value to `true` before returning from an event handler prevents propagation
of the event. In later implementations, setting this to `false` does nothing.
See [Browser compatibility](#browser_compatibility) for details.

## Value

A boolean value. The value `true` means that the event must not be propagated further.

## Example

```js
elem.onclick = (event) => {
  // Do cool things here
  event.cancelBubble = true;
};
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Event/cancelBubble. Licence: CC BY-SA 2.5, code examples CC0.
