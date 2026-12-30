# Request: duplex property

The **`duplex`** read-only property of the `Request` interface returns the duplex mode of the request.

The specification allows only half-duplex requests, which means that the browser must send the entire request before processing the response.

## Value

A string with the following possible value:

- `"half"`
  - : The browser must send the entire request before processing the response.

## Examples

### Checking a request's duplex mode

```js
const stream = new ReadableStream({/* ... */});
const request = new Request("/upload", {
  method: "POST",
  body: stream,
  duplex: "half", // Required for streaming requests
});

console.log(request.duplex); // "half"
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Request/duplex. Licence: CC BY-SA 2.5, code examples CC0.
