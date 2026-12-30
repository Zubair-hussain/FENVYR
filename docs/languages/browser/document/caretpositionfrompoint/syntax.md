# Document: caretPositionFromPoint() method: Syntax

```js
caretPositionFromPoint(x, y)
caretPositionFromPoint(x, y, options)
```

### Parameters

- `x`
  - : The horizontal coordinate of a point.
- `y`
  - : The vertical coordinate of a point.
- `options` (optional)
  - : The following optional properties may also be specified.
    - `shadowRoots` (optional)
      - : An array of `ShadowRoot` objects.
        The method can return a caret position for a node that is defined within the shadow DOM of a supplied shadow root.
        If the caret position falls within a shadow root that is not supplied, the returned `CaretPosition` will be remapped to the node that is the host of the shadow root.

### Return value

A `CaretPosition` object or `null`.

The returned value is `null` if there is no viewport associated with the document, if the `x` or `y` are negative or outside of the viewport region, or if the coordinates indicate a point where no text insertion point indicator could be inserted.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/caretPositionFromPoint. Licence: CC BY-SA 2.5, code examples CC0.
