# Crypto

The **`Crypto`** interface represents basic cryptography features available in the current context.
It allows access to a cryptographically strong random number generator and to cryptographic primitives.

The `Crypto` is available in windows using the `Window.crypto` property and in workers using the `WorkerGlobalScope.crypto` property.

## Instance properties

- `Crypto.subtle` (read-only)
  - : Returns a `SubtleCrypto` object providing access to common cryptographic primitives, like hashing, signing, encryption, or decryption.

## Instance methods

- `Crypto.getRandomValues()`
  - : Fills the passed `TypedArray` with cryptographically sound random values.
- `Crypto.randomUUID()`
  - : Returns a randomly generated, 36 character long v4 UUID.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Crypto. Licence: CC BY-SA 2.5, code examples CC0.
