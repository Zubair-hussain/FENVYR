# IdentityCredentialError

> This is experimental.

The **`IdentityCredentialError`** interface of the `FedCM API` describes an authentication error indicating that the user agent did not receive an identity assertion after the user has requested to use a federated account. This can happen if the client is unauthorized or if the server is temporarily unavailable, for example.

Browsers can use this error type to show the error message in the user interface.

## Constructor

- `IdentityCredentialError()` (experimental)
  - : Creates a new `IdentityCredentialError` object instance.

## Instance properties

_In addition to the properties below, `IdentityCredentialError` inherits properties from its parent, `DOMException`_.

- `error` (experimental) (read-only)
  - : A string. This can be either one of the values listed in the [OAuth 2.0 specified error list](https://datatracker.ietf.org/doc/html/rfc6749#section-4.1.2.1) or an arbitrary string.
- `url` (experimental) (read-only)
  - : A URL pointing to human-readable information about the error to display to users, such as how to fix the error or contact customer service.

## Examples

```js
try {
  const cred = await navigator.credentials.get({
    identity: {
      providers: [
        {
          configURL: "https://idp.example/manifest.json",
          clientId: "1234",
        },
      ],
    },
  });
} catch (e) {
  const error = e.error;
  const url = e.url;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/IdentityCredentialError. Licence: CC BY-SA 2.5, code examples CC0.
