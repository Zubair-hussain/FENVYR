# Web Crypto API: Class: CryptoKey

### `cryptoKey.algorithm`

* Type: {KeyAlgorithm|RsaHashedKeyAlgorithm|EcKeyAlgorithm|AesKeyAlgorithm|HmacKeyAlgorithm|KmacKeyAlgorithm}

An object detailing the algorithm for which the key can be used along with
additional algorithm-specific parameters.

Read-only.

### `cryptoKey.extractable`

* Type: {boolean}

When `true`, the {CryptoKey} can be extracted using either
[`subtle.exportKey()`][] or [`subtle.wrapKey()`][].

Read-only.

### `cryptoKey.type`

* Type: {string} One of `'secret'`, `'private'`, or `'public'`.

A string identifying whether the key is a symmetric (`'secret'`) or
asymmetric (`'private'` or `'public'`) key.

### `cryptoKey.usages`

* Type: {string\[]}

An array of strings identifying the operations for which the
key may be used.

The possible usages are:

* `'encrypt'` - Enable using the key with [`subtle.encrypt()`][]
* `'decrypt'` - Enable using the key with [`subtle.decrypt()`][]
* `'sign'` - Enable using the key with [`subtle.sign()`][]
* `'verify'` - Enable using the key with [`subtle.verify()`][]
* `'deriveKey'` - Enable using the key with [`subtle.deriveKey()`][]
* `'deriveBits'` - Enable using the key with [`subtle.deriveBits()`][]
* `'encapsulateBits'` - Enable using the key with [`subtle.encapsulateBits()`][]
* `'decapsulateBits'` - Enable using the key with [`subtle.decapsulateBits()`][]
* `'encapsulateKey'` - Enable using the key with [`subtle.encapsulateKey()`][]
* `'decapsulateKey'` - Enable using the key with [`subtle.decapsulateKey()`][]
* `'wrapKey'` - Enable using the key with [`subtle.wrapKey()`][]
* `'unwrapKey'` - Enable using the key with [`subtle.unwrapKey()`][]

Valid key usages depend on the key algorithm (identified by
`cryptoKey.algorithm.name`). See [Algorithm support][] for the usages
supported by each algorithm.

---
Source: Node.js documentation, https://nodejs.org/api/webcrypto.html. Licence: MIT.
