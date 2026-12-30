# DisposableStack() constructor

The **`DisposableStack()`** constructor creates `DisposableStack` objects.

## Syntax

```js
new DisposableStack()
```

> [!NOTE]
> `DisposableStack()` can only be constructed with [`new`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/new). Attempting to call it without `new` throws a `TypeError`.

### Parameters

None.

### Return value

A new `DisposableStack` object.

## Examples

### Creating a DisposableStack

```js
const disposer = new DisposableStack();
disposer.defer(() => console.log("Disposed!"));
disposer.dispose();
// Logs: Disposed!
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/DisposableStack/DisposableStack. Licence: CC BY-SA 2.5, code examples CC0.
