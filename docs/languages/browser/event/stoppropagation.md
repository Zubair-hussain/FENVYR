# Event: stopPropagation() method

The **`stopPropagation()`** method of the `Event`
interface prevents further propagation of the current event in the capturing and
bubbling phases. It does not, however, prevent any default behaviors from occurring; for
instance, clicks on links are still processed. If you want to stop those behaviors, see
the `preventDefault()` method. It also does not
prevent propagation to other event-handlers of the current element. If you want to stop those,
see `stopImmediatePropagation()`.

## Syntax

```js
stopPropagation()
```

### Parameters

None.

### Return value

None.

## Examples

See [Event Propagation](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model#event_propagation).
Also see the example at `stopImmediatePropagation()`

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Event/stopPropagation. Licence: CC BY-SA 2.5, code examples CC0.
