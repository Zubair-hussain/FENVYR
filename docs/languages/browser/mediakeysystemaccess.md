# MediaKeySystemAccess

The **`MediaKeySystemAccess`** interface of the [Encrypted Media Extensions API](https://developer.mozilla.org/en-US/docs/Web/API/Encrypted_Media_Extensions_API) provides access to a Key System for decryption and/or a content protection provider. You can request an instance of this object using the `Navigator.requestMediaKeySystemAccess()` method.

## Instance properties

- `MediaKeySystemAccess.keySystem` (read-only)
  - : Returns a string identifying the key system being used.

## Instance methods

- `MediaKeySystemAccess.createMediaKeys()`
  - : Returns a `Promise` that resolves to a new `MediaKeys` object.
- `MediaKeySystemAccess.getConfiguration()`
  - : Returns an object with the supported combination of configuration options.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/MediaKeySystemAccess. Licence: CC BY-SA 2.5, code examples CC0.
