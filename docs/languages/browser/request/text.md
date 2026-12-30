# Request: text() method

The **`text()`** method of the `Request` interface
reads the request body and returns it as a promise that resolves with a `String`.
The response is _always_ decoded using UTF-8.

## Syntax

```js
text()
```

### Parameters

None.

### Return value

A Promise that resolves with a `String`.

### Exceptions

- `TypeError`
  - : Thrown for one of the following reasons:
    - The request body is [disturbed or locked](https://developer.mozilla.org/en-US/docs/Web/API/Fetch_API/Using_Fetch#locked_and_disturbed_streams).
    - There was an error decoding the body content (for example, because the `Content-Encoding` header is incorrect).

## Examples

```js
const text = "Hello world";

const request = new Request("/myEndpoint", {
  method: "POST",
  body: text,
});

request.text().then((text) => {
  // do something with the text sent in the request
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Request/text. Licence: CC BY-SA 2.5, code examples CC0.
