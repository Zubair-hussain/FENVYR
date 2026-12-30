# Document: close() method

The **`Document.close()`** method finishes writing to a
document, opened with `Document.open()`.

## Syntax

```js
close()
```

### Parameters

None.

### Return value

None (`undefined`).

## Examples

```js
// Open a document to write to it
document.open();

// Write the content of the document
document.write("<p>The one and only content.</p>");

// Close the document
document.close();
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/close. Licence: CC BY-SA 2.5, code examples CC0.
