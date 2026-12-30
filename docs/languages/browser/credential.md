# Credential

The **`Credential`** interface of the [Credential Management API](https://developer.mozilla.org/en-US/docs/Web/API/Credential_Management_API) provides information about an entity (usually a user) normally as a prerequisite to a trust decision.

`Credential` objects may be of the following types:

- `FederatedCredential`
- `IdentityCredential`
- `PasswordCredential`
- `PublicKeyCredential`
- `OTPCredential`

## Instance properties

- `Credential.id` (read-only)
  - : Returns a string containing the credential's identifier. This might be any one of a GUID, username, or email address.
- `Credential.type` (read-only)
  - : Returns a string containing the credential's type. Valid values are `password`, `federated`, `public-key`, `identity` and `otp`. (For `PasswordCredential`, `FederatedCredential`, `PublicKeyCredential`, `IdentityCredential` and `OTPCredential`)

## Static methods

- `Credential.isConditionalMediationAvailable()`
  - : Returns a `Promise` which always resolves to `false`. Subclasses may override this value.

## Examples

```js
const pwdCredential = new PasswordCredential({
  id: "example-username", // Username/ID
  name: "Carina Anand", // Display name
  password: "correct horse battery staple", // Password
});

console.assert(pwdCredential.type === "password");
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Credential. Licence: CC BY-SA 2.5, code examples CC0.
