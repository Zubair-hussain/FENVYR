# Window: webkitConvertPointFromPageToNode() method

> This is not standard.

Given a `WebKitPoint` specified in the page's coordinate system, the
`Window` method **`webkitConvertPointFromPageToNode()`**
returns a `Point` object specifying the same location in the coordinate
system of the specified DOM `Node`.

> [!WARNING]
> Please review the [Browser compatibility](#browser_compatibility) section before using this method,
> as it's not widely supported (nor is the `WebKitPoint` object it uses).

## Syntax

```js
webkitConvertPointFromPageToNode(node, pagePoint)
```

### Parameters

- `node`
  - : The `Node` into whose coordinate system the point is to be converted.
- `pagePoint`
  - : A `WebKitPoint` object specifying a point in the coordinate system of the
    page, which is to be converted into the node's coordinate system.

### Return value

A `Point` object describing the specified location in the node's coordinate
system.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/webkitConvertPointFromPageToNode. Licence: CC BY-SA 2.5, code examples CC0.
