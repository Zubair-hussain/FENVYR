# Request: bodyUsed property

The **`bodyUsed`** read-only property of the
`Request` interface is a boolean value that indicates
whether the request body has been read yet.

## Value

A boolean value.

## Examples

```js
const request = new Request("/myEndpoint", {
  method: "POST",
  body: "Hello world",
});

request.bodyUsed; // false

request.text().then((bodyAsText) => {
  console.log(request.bodyUsed); // true
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Request/bodyUsed. Licence: CC BY-SA 2.5, code examples CC0.
