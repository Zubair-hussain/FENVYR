# EcdhKeyDeriveParams

The **`EcdhKeyDeriveParams`** dictionary of the [Web Crypto API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Crypto_API) represents the object that should be passed as the `algorithm` parameter into `SubtleCrypto.deriveKey()` and `SubtleCrypto.deriveBits()`, when using the [ECDH](https://developer.mozilla.org/en-US/docs/Web/API/SubtleCrypto/deriveKey#ecdh) or [X25519](https://developer.mozilla.org/en-US/docs/Web/API/SubtleCrypto/deriveKey#x25519) algorithms.

ECDH enables two people who each have a key pair consisting of a public and a private key to derive a shared secret. They exchange public keys and use the combination of their private key and the other entity's public key to derive a secret key that they — and no one else — share.

The parameters for ECDH `deriveKey()` therefore include the other entity's public key, which is combined with this entity's private key to derive the shared secret.

## Instance properties

- `name`
  - : A string.
    This should be set to `ECDH` or `X25519`, depending on the algorithm used.
- `public`
  - : A `CryptoKey` object representing the public key of the other entity.

## Examples

See the examples for `SubtleCrypto.deriveKey()` and `SubtleCrypto.deriveBits()`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/EcdhKeyDeriveParams. Licence: CC BY-SA 2.5, code examples CC0.
