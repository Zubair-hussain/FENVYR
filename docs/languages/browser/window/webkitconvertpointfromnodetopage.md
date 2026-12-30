# Window: webkitConvertPointFromNodeToPage() method

> This is not standard.

Given a `WebKitPoint` specified in a particular DOM `Node`'s coordinate system, the `Window` method **`webkitConvertPointFromNodeToPage()`** returns a `Point` which specifies the same position in the page's coordinate system. This method is non-standard and _should not be used_.

> [!WARNING]
> Please review the [Browser compatibility](#browser_compatibility) section before using this method, as it's not widely supported (nor is the `WebKitPoint` object it uses).

## Syntax

```js
webkitConvertPointFromNodeToPage(node, nodePoint)
```

### Parameters

- `node`
  - : The `Node` in whose coordinate system the `Point` specified by `nodePoint` is described.
- `nodePoint`
  - : A `WebKitPoint` object describing a point in `node`'s coordinate system; this point will be converted to the page's coordinate system.

### Return value

A `WebKitPoint` object specifying a point in the page's coordinate system.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/webkitConvertPointFromNodeToPage. Licence: CC BY-SA 2.5, code examples CC0.
