# Federated Credential Management (FedCM) API: Extensions to other interfaces

- `CredentialsContainer.get()`, the `identity` option.
  - : `identity` is an object containing details of federated IdPs that a relying party (RP) website can use to sign users in. It causes a `get()` call to initiate a request for a user to sign in to an RP with an IdP.
- `Navigator.login`
  - : Provides access to the browser's `NavigatorLogin` object.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/FedCM_API. Licence: CC BY-SA 2.5, code examples CC0.
