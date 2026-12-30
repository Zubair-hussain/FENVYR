# Navigator: clearAppBadge() method

The **`clearAppBadge()`** method of the `Navigator` interface clears a badge on the current app's icon by setting it to `nothing`. The value `nothing` indicates that no badge is currently set, and the status of the badge is _cleared_.

## Syntax

```js
clearAppBadge()
```

### Parameters

None.

### Return value

A `Promise` that resolves with `undefined`.

### Exceptions

- `InvalidStateError` `DOMException`
  - : Thrown if the document is not fully active.
- `SecurityError` `DOMException`
  - : Thrown if the call was blocked by the [same-origin policy](https://developer.mozilla.org/en-US/docs/Web/Security/Defenses/Same-origin_policy).
- `NotAllowedError` `DOMException`
  - : Thrown if `PermissionStatus.state` is not `granted`.

## Examples

Once all messages in an application have been read, call `clearAppBadge()` to clear the badge and remove the notification.

```js
navigator.clearAppBadge();
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator/clearAppBadge. Licence: CC BY-SA 2.5, code examples CC0.
