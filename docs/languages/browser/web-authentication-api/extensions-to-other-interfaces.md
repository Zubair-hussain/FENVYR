# Web Authentication API: Extensions to other interfaces

- `CredentialsContainer.create()`, the `publicKey` option
  - : Calling `create()` with a `publicKey` option initiates the creation of new asymmetric key credentials via an authenticator, as explained above.
- `CredentialsContainer.get()`, the `publicKey` option
  - : Calling `get()` with a `publicKey` option instructs the user agent uses an existing set of credentials to authenticate to a relying party.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Web_Authentication_API. Licence: CC BY-SA 2.5, code examples CC0.
