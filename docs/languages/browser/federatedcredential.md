# FederatedCredential

> This is experimental.

The **`FederatedCredential`** interface of the [Credential Management API](https://developer.mozilla.org/en-US/docs/Web/API/Credential_Management_API) provides information about credentials from a federated identity provider. A federated identity provider is an entity that a website trusts to correctly authenticate a user, and that provides an API for that purpose. [OpenID Connect](https://openid.net/developers/specs/) is an example of a federated identity provider framework.

> [!NOTE]
> The [Federated Credential Management API (FedCM)](https://developer.mozilla.org/en-US/docs/Web/API/FedCM_API) provides a more complete solution for handling identity federation in the browser, and uses the `IdentityCredential` type.

In browsers that support it, an instance of this interface may be passed in the `credential` member of the `init` object for global `fetch()`.

## Constructor

- `FederatedCredential()` (experimental)
  - : Creates a new `FederatedCredential` object.

## Instance properties

_Inherits properties from its ancestor, `Credential`._

- `FederatedCredential.provider` (read-only) (experimental)
  - : Returns a string containing a credential's federated identity provider.
- `FederatedCredential.protocol` (read-only) (experimental)
  - : Returns a string containing a credential's federated identity protocol.

## Instance methods

None.

## Examples

```js
const cred = new FederatedCredential({
  id,
  name,
  provider: "https://account.google.com",
  iconURL,
});

// Store it
navigator.credentials.store(cred).then(() => {
  // Do something else.
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/FederatedCredential. Licence: CC BY-SA 2.5, code examples CC0.
