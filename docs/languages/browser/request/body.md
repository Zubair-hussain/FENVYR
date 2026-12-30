# Request: body property

The **`body`** read-only property of the `Request` interface returns a `ReadableStream` containing the body of the request, or `null` if the request has no body.

## Value

A `ReadableStream`, or [`null`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/null) if the request has no body.

## Description

The body is set using the [`body`](https://developer.mozilla.org/en-US/docs/Web/API/RequestInit#body) option of the `Request()` constructor or the `fetch()` method. You can supply it as one of several types, such as a string, a `Blob`, or a `FormData` object, but this property always returns it as a stream of bytes. If you supply the body as a `ReadableStream`, this property returns that same stream.

A request that uses the `GET` or `HEAD` method can't have a body, so this property is always `null` for these requests.

Once you read from the stream, the body is used up: `Request.bodyUsed` becomes `true`, and the request can't be sent with `fetch()`.

## Examples

### Getting the body of a request

In this example, the body is supplied as a string, and `body` returns a stream containing the string's bytes.

```js
const request = new Request("/myEndpoint", {
  method: "POST",
  body: "Hello world",
});

request.body; // ReadableStream
```

### Getting a streamed body

In this example, the body is supplied as a `ReadableStream`, so `body` returns the same stream.

```js
const stream = new ReadableStream({
  start(controller) {
    controller.enqueue(new TextEncoder().encode("Hello world"));
    controller.close();
  },
});

const request = new Request("/upload", {
  method: "POST",
  body: stream,
  duplex: "half",
});

console.log(request.body === stream); // true
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Request/body. Licence: CC BY-SA 2.5, code examples CC0.
