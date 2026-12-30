# Federated Credential Management (FedCM) API: Interfaces

- `IdentityCredential`
  - : Represents a user identity credential arising from successful federated authentication. A successful `navigator.credentials.get()` call that includes an `identity` option fulfills with an `IdentityCredential` instance.
- `IdentityCredentialError`
  - : Represents an authentication error indicating that the user agent did not receive an identity assertion after the user has asked to authenticate using a federated credential.
- `IdentityProvider`
  - : Represents an IdP and provides access to related information and functionality.
- `NavigatorLogin`
  - : Defines login functionality for IdPs, including the `Navigator.login.setStatus()` method for [updating IdP login status](https://developer.mozilla.org/en-US/docs/Web/API/FedCM_API/IDP_integration#update_login_status_using_the_login_status_api).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/FedCM_API. Licence: CC BY-SA 2.5, code examples CC0.
