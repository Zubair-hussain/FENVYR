# Blob: bytes() method

The **`bytes()`** method of the `Blob` interface returns a `Promise` that resolves with a `Uint8Array` containing the contents of the blob as an array of bytes.

## Syntax

```js
bytes()
```

### Parameters

None.

### Return value

A `Promise` that fulfills with a `Uint8Array` object containing the blob data.

### Exceptions

The method will reject the returned `Promise` if, for example, the reader used to fetch the blob's data throws an exception.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Blob/bytes. Licence: CC BY-SA 2.5, code examples CC0.
