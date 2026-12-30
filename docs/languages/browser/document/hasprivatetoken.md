# Document: hasPrivateToken() method

> This is experimental.

The **`hasPrivateToken()`** method of the `Document` interface returns a promise that fulfills with a boolean indicating whether the browser has a [private state token](https://developer.mozilla.org/en-US/docs/Web/API/Private_State_Token_API) stored from a particular issuer server.

## Syntax

```js
hasPrivateToken(issuer)
```

### Parameters

- `issuer`
  - : A string representing the URL of an issuer server.

### Return value

A `Promise` that resolves with a boolean value indicating whether the browser has a private state token stored from the specified issuer server.

### Exceptions

- `InvalidStateError` `DOMException`
  - : Thrown if the current `Document` is not yet active.
- `NotAllowedError` `DOMException`
  - : Thrown if:
    - The current `Document` is not loaded in a [secure context](https://developer.mozilla.org/en-US/docs/Glossary/Secure_Context).
    - The maximum number of issuers per top level [origin](https://developer.mozilla.org/en-US/docs/Glossary/Origin) (two) has been exceeded.
- `TypeError`
  - : Thrown if `issuer` is not a valid URL.

## Examples

```js
const hasToken = await Document.hasPrivateToken(`issuer.example`);
if (!hasToken) {
  await fetch(
    "https://issuer.example/.well-known/private-state-token/issuance",
    {
      method: "POST",
      privateToken: {
        version: 1,
        operation: "token-request",
      },
    },
  );
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/hasPrivateToken. Licence: CC BY-SA 2.5, code examples CC0.
