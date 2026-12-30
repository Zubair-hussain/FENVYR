# Request: redirect property

The **`redirect`** read-only property of the `Request` interface contains the mode for how redirects are handled.

## Value

A `RequestRedirect` enum value, which can be one of the following strings:

- `follow`
- `error`
- `manual`

If not specified when the request is created, it takes the default value of `follow`.

## Examples

In the following snippet, we create a new request using the `Request()` constructor (for an image file in the same directory as the script), then save the request `redirect` value in a variable:

```js
const myRequest = new Request("flowers.jpg");
const myCred = myRequest.redirect;
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Request/redirect. Licence: CC BY-SA 2.5, code examples CC0.
