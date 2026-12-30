# Request: arrayBuffer() method

The **`arrayBuffer()`** method of the `Request` interface
reads the request body and returns it as a promise that resolves with an `ArrayBuffer`.

## Syntax

```js
arrayBuffer()
```

### Parameters

None.

### Return value

A promise that resolves with an `ArrayBuffer`.

### Exceptions

- `TypeError`
  - : Thrown for one of the following reasons:
    - The request body is [disturbed or locked](https://developer.mozilla.org/en-US/docs/Web/API/Fetch_API/Using_Fetch#locked_and_disturbed_streams).
    - There was an error decoding the body content (for example, because the `Content-Encoding` header is incorrect).
- `RangeError`
  - : Thrown if there is a problem creating the associated `ArrayBuffer` (for example, if the data size is too large).

## Examples

```js
const myArray = new Uint8Array(10);

const request = new Request("/myEndpoint", {
  method: "POST",
  body: myArray,
});

request.arrayBuffer().then((buffer) => {
  // do something with the buffer sent in the request
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Request/arrayBuffer. Licence: CC BY-SA 2.5, code examples CC0.
