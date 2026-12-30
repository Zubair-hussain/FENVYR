# Web Crypto API: Key algorithm dictionaries

The [`cryptoKey.algorithm`](#cryptokeyalgorithm) property uses the following dictionaries
to identify a key's algorithm and its associated parameters. These are simple
JavaScript dictionary objects.

### Class: `KeyAlgorithm`

#### `keyAlgorithm.name`

* Type: {string} The algorithm name. See [Algorithm catalog][].

### Class: `AesKeyAlgorithm`

#### `aesKeyAlgorithm.length`

* Type: {number}

The length of the AES key in bits.

#### `aesKeyAlgorithm.name`

* Type: {string} The name of an [AES cipher](#aes-ciphers) or
  [AES-KW](#aes-kw) algorithm.

### Class: `EcKeyAlgorithm`

#### `ecKeyAlgorithm.name`

* Type: {string} The [ECDSA](#ecdsa) or [ECDH](#ecdh) algorithm name.

#### `ecKeyAlgorithm.namedCurve`

* Type: {string}

### Class: `HmacKeyAlgorithm`

#### `hmacKeyAlgorithm.hash`

* Type: {Algorithm}

#### `hmacKeyAlgorithm.length`

* Type: {number}

The length of the HMAC key in bits.

#### `hmacKeyAlgorithm.name`

* Type: {string} The [HMAC](#hmac) algorithm name.

### Class: `KmacKeyAlgorithm`

#### `kmacKeyAlgorithm.length`

* Type: {number}

The length of the KMAC key in bits.

#### `kmacKeyAlgorithm.name`

* Type: {string} The name of a [KMAC](#kmac) algorithm.

### Class: `RsaHashedKeyAlgorithm`

#### `rsaHashedKeyAlgorithm.hash`

* Type: {Algorithm}

#### `rsaHashedKeyAlgorithm.modulusLength`

* Type: {number}

The length in bits of the RSA modulus.

#### `rsaHashedKeyAlgorithm.name`

* Type: {string} The name of an [RSA signature](#rsa-signatures) or
  [RSA-OAEP](#rsa-oaep) algorithm.

#### `rsaHashedKeyAlgorithm.publicExponent`

* Type: {Uint8Array}

The RSA public exponent.

---
Source: Node.js documentation, https://nodejs.org/api/webcrypto.html. Licence: MIT.
