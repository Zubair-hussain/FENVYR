# Document: createRange() method

The **`Document.createRange()`** method returns a new
`Range` object whose start and end are offset 0 of the `Document`
object on which it was called.

## Syntax

```js
createRange()
```

### Parameters

None.

### Return value

The created `Range` object.

## Examples

```js
const range = document.createRange();

range.setStart(startNode, startOffset);
range.setEnd(endNode, endOffset);
```

## Notes

Once a `Range` is created, you need to set its boundary points before you
can make use of most of its methods.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/createRange. Licence: CC BY-SA 2.5, code examples CC0.
