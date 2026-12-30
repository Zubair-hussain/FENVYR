# Web Authentication API: Interfaces

- `AuthenticatorAssertionResponse`
  - : Provides proof to a service that an authenticator has the necessary key pair to successfully handle an authentication request initiated by a `CredentialsContainer.get()` call. Available in the `response` property of the `PublicKeyCredential` instance obtained when the `get()` `Promise` fulfills.
- `AuthenticatorAttestationResponse`
  - : The result of a WebAuthn credential registration (i.e., a `CredentialsContainer.create()` call). It contains information about the credential that the server needs to perform WebAuthn assertions, such as its credential ID and public key. Available in the `response` property of the `PublicKeyCredential` instance obtained when the `create()` `Promise` fulfills.
- `AuthenticatorResponse`
  - : The base interface for `AuthenticatorAttestationResponse` and `AuthenticatorAssertionResponse`.
- `PublicKeyCredential`
  - : Provides information about a public key / private key pair, which is a credential for logging into a service using an un-phishable and data-breach resistant asymmetric key pair instead of a password. Obtained when the `Promise` returned via a `create()` or `get()` call fulfills.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Web_Authentication_API. Licence: CC BY-SA 2.5, code examples CC0.
