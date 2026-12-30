# Request: keepalive property

The **`keepalive`** read-only property of the `Request` interface returns a boolean that indicates whether the browser keeps the request alive if the page that started it is unloaded before the request completes.

This enables a `fetch()` request to, for example, send analytics at the end of a session even if the user navigates away from or closes the page.
This has some advantages over using `Navigator.sendBeacon()` for the same purpose, including allowing you to use HTTP methods other than [`POST`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Methods/POST), customize request properties, and access the server response via the fetch `Promise` fulfillment.

## Value

A boolean value indicating the `keepalive` status of the request.

## Examples

### Create a Request with keepalive

In the following snippet, we create a new request using the `Request()` constructor with `keepalive` set to `true`, then save the `keepalive` value of the request in a variable:

```js
const options = {
  keepalive: true,
};

const myRequest = new Request("flowers.jpg", options);
let myKeepAlive = myRequest.keepalive; // true
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Request/keepalive. Licence: CC BY-SA 2.5, code examples CC0.
