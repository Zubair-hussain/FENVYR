# Web Crypto API: Algorithm parameters

An algorithm identifier is either a {string} containing an algorithm name or
an {Algorithm} dictionary whose `name` property contains that name. Operations
that require additional parameters use the dictionaries below. The same
forms apply to `hash` members.

See [Algorithm catalog][] for the supported names and the dictionary used by
each operation. While described here as "classes", these are simple JavaScript
dictionary objects.

### Class: `Algorithm`

#### `Algorithm.name`

* Type: {string} The algorithm name. See [Algorithm catalog][].

### Class: `AeadParams`

#### `aeadParams.additionalData`

* Type: {ArrayBuffer|TypedArray|DataView|Buffer|undefined}

Extra input that is not encrypted but is included in the authentication
of the data. The use of `additionalData` is optional.

#### `aeadParams.iv`

* Type: {ArrayBuffer|TypedArray|DataView|Buffer}

The initialization vector must be unique for every encryption operation using a
given key.

#### `aeadParams.name`

* Type: {string} The name of an algorithm that uses this dictionary. See
  [AES ciphers](#aes-ciphers) and [ChaCha20-Poly1305](#chacha20-poly1305).

#### `aeadParams.tagLength`

* Type: {number} The size in bits of the generated authentication tag.

### Class: `AesDerivedKeyParams`

#### `aesDerivedKeyParams.name`

* Type: {string} The name of an [AES cipher](#aes-ciphers) or
  [AES-KW](#aes-kw) algorithm.

#### `aesDerivedKeyParams.length`

* Type: {number}

The length of the AES key to be derived. This must be either `128`, `192`,
or `256`.

### Class: `AesCbcParams`

#### `aesCbcParams.iv`

* Type: {ArrayBuffer|TypedArray|DataView|Buffer}

Provides the initialization vector. It must be exactly 16-bytes in length
and should be unpredictable and cryptographically random.

#### `aesCbcParams.name`

* Type: {string} The [AES-CBC](#aes-ciphers) algorithm name.

### Class: `AesCtrParams`

#### `aesCtrParams.counter`

* Type: {ArrayBuffer|TypedArray|DataView|Buffer}

The initial value of the counter block. This must be exactly 16 bytes long.

The `AES-CTR` method uses the rightmost `length` bits of the block as the
counter and the remaining bits as the nonce.

#### `aesCtrParams.length`

* Type: {number} The number of bits in the `aesCtrParams.counter` that are
  to be used as the counter.

#### `aesCtrParams.name`

* Type: {string} The [AES-CTR](#aes-ciphers) algorithm name.

### Class: `AesKeyGenParams`

#### `aesKeyGenParams.length`

* Type: {number}

The length of the AES key to be generated. This must be either `128`, `192`,
or `256`.

#### `aesKeyGenParams.name`

* Type: {string} The name of an [AES cipher](#aes-ciphers) or
  [AES-KW](#aes-kw) algorithm.

### Class: `Argon2Params`

#### `argon2Params.associatedData`

* Type: {ArrayBuffer|TypedArray|DataView|Buffer}

Represents the optional associated data.

#### `argon2Params.memory`

* Type: {number}

Represents the memory size in kibibytes. It must be at least 8 times the degree of parallelism.

#### `argon2Params.name`

* Type: {string} The name of an [Argon2](#argon2) algorithm.

#### `argon2Params.nonce`

* Type: {ArrayBuffer|TypedArray|DataView|Buffer}

Represents the nonce, which is a salt for password hashing applications.

#### `argon2Params.parallelism`

* Type: {number}

Represents the degree of parallelism.

#### `argon2Params.passes`

* Type: {number}

Represents the number of passes.

#### `argon2Params.secretValue`

* Type: {ArrayBuffer|TypedArray|DataView|Buffer}

Represents the optional secret value.

#### `argon2Params.version`

* Type: {number}

Represents the Argon2 version number. The default and currently only defined version is `19` (`0x13`).

### Class: `ContextParams`

#### `contextParams.name`

* Type: {string} The [Ed448](#eddsa) algorithm name or the name of an
  [ML-DSA](#ml-dsa) algorithm.

#### `contextParams.context`

* Type: {ArrayBuffer|TypedArray|DataView|Buffer|undefined}

The `context` member represents the optional context data to associate with
the message.

### Class: `CShakeParams`

When both `functionName` and `customization` are empty or `undefined`, cSHAKE is
equivalent to plain SHAKE.

#### `cShakeParams.name`

* Type: {string} The name of a [cSHAKE](#cshake) algorithm.

#### `cShakeParams.outputLength`

* Type: {number} The required output length in bits. Must be a multiple of 8.

#### `cShakeParams.functionName`

* Type: {ArrayBuffer|TypedArray|DataView|Buffer|undefined}

The optional `functionName` member represents the NIST function-name byte string
used to domain-separate functions built on top of cSHAKE. It defaults to an empty
byte string. Accepted values are:

* empty or `undefined`
* the ASCII byte sequence `'KMAC'`
* the ASCII byte sequence `'TupleHash'`
* the ASCII byte sequence `'ParallelHash'`

#### `cShakeParams.customization`

* Type: {ArrayBuffer|TypedArray|DataView|Buffer|undefined}

The optional `customization` member is a byte string of at most 512 bytes without
null bytes. It defaults to an empty byte string.

### Class: `EcdhKeyDeriveParams`

#### `ecdhKeyDeriveParams.name`

* Type: {string} The [ECDH](#ecdh) algorithm name or the name of an
  [X25519 or X448](#x25519-and-x448) algorithm.

#### `ecdhKeyDeriveParams.public`

* Type: {CryptoKey}

ECDH key derivation operates by taking as input one party's private key and
another party's public key -- using both to generate a common shared secret.
The `ecdhKeyDeriveParams.public` property is set to the other party's public
key.

### Class: `EcdsaParams`

#### `ecdsaParams.hash`

* Type: {string|Algorithm}

Identifies one of the [Hash algorithms][].

#### `ecdsaParams.name`

* Type: {string} The [ECDSA](#ecdsa) algorithm name.

### Class: `EcKeyGenParams`

#### `ecKeyGenParams.name`

* Type: {string} The [ECDSA](#ecdsa) or [ECDH](#ecdh) algorithm name.

#### `ecKeyGenParams.namedCurve`

* Type: {string} Must be one of `'P-256'`, `'P-384'`, `'P-521'`.

### Class: `EcKeyImportParams`

#### `ecKeyImportParams.name`

* Type: {string} The [ECDSA](#ecdsa) or [ECDH](#ecdh) algorithm name.

#### `ecKeyImportParams.namedCurve`

* Type: {string} Must be one of `'P-256'`, `'P-384'`, `'P-521'`.

### Class: `HkdfParams`

#### `hkdfParams.hash`

* Type: {string|Algorithm}

Identifies one of the [Hash algorithms][].

#### `hkdfParams.info`

* Type: {ArrayBuffer|TypedArray|DataView|Buffer}

Provides application-specific contextual input to the HKDF algorithm.
This can be zero-length but must be provided.

#### `hkdfParams.name`

* Type: {string} The [HKDF](#hkdf) algorithm name.

#### `hkdfParams.salt`

* Type: {ArrayBuffer|TypedArray|DataView|Buffer}

The salt value significantly improves the strength of the HKDF algorithm.
It should be random or pseudorandom and should be the same length as the
output of the digest function (for instance, if using `'SHA-256'` as the
digest, the salt should be 256-bits of random data).

### Class: `HmacImportParams`

#### `hmacImportParams.hash`

* Type: {string|Algorithm}

Identifies one of the [Hash algorithms][].

#### `hmacImportParams.length`

* Type: {number}

The optional number of bits in the HMAC key. This is optional and should
be omitted for most cases.

#### `hmacImportParams.name`

* Type: {string} The [HMAC](#hmac) algorithm name.

### Class: `HmacKeyGenParams`

#### `hmacKeyGenParams.hash`

* Type: {string|Algorithm}

Identifies one of the [Hash algorithms][].

#### `hmacKeyGenParams.length`

* Type: {number}

The number of bits to generate for the HMAC key. If omitted,
the length will be determined by the hash algorithm used.
This is optional and should be omitted for most cases.

#### `hmacKeyGenParams.name`

* Type: {string} The [HMAC](#hmac) algorithm name.

### Class: `KangarooTwelveParams`

#### `kangarooTwelveParams.customization`

* Type: {ArrayBuffer|TypedArray|DataView|Buffer|undefined}

The optional customization byte string for KangarooTwelve. It must not exceed
512 bytes and defaults to an empty byte string.

#### `kangarooTwelveParams.name`

* Type: {string} The name of a [KangarooTwelve](#kangarootwelve) algorithm.

#### `kangarooTwelveParams.outputLength`

* Type: {number} The required output length in bits. Must be a nonzero
  multiple of 8.

### Class: `KmacImportParams`

#### `kmacImportParams.length`

* Type: {number}

The optional number of bits in the KMAC key. This is optional and should
be omitted for most cases. The key length must be at least 32 and a multiple of 8.

#### `kmacImportParams.name`

* Type: {string} The name of a [KMAC](#kmac) algorithm.

### Class: `KmacKeyGenParams`

#### `kmacKeyGenParams.length`

* Type: {number}

The number of bits to generate for the KMAC key. If omitted,
the length will be determined by the KMAC algorithm used.
This is optional and should be omitted for most cases. Must be at least 32 and a
multiple of 8.

#### `kmacKeyGenParams.name`

* Type: {string} The name of a [KMAC](#kmac) algorithm.

### Class: `KmacParams`

#### `kmacParams.name`

* Type: {string} The name of a [KMAC](#kmac) algorithm.

#### `kmacParams.outputLength`

* Type: {number} The required output length in bits. Must be a multiple of 8.

#### `kmacParams.customization`

* Type: {ArrayBuffer|TypedArray|DataView|Buffer|undefined}

The optional customization byte string. It defaults to an empty byte string.

### Class: `Pbkdf2Params`

#### `pbkdf2Params.hash`

* Type: {string|Algorithm}

Identifies one of the [Hash algorithms][].

#### `pbkdf2Params.iterations`

* Type: {number}

The number of iterations the PBKDF2 algorithm should make when deriving bits.

#### `pbkdf2Params.name`

* Type: {string} The [PBKDF2](#pbkdf2) algorithm name.

#### `pbkdf2Params.salt`

* Type: {ArrayBuffer|TypedArray|DataView|Buffer}

Should be at least 16 random or pseudorandom bytes.

### Class: `RsaHashedImportParams`

#### `rsaHashedImportParams.hash`

* Type: {string|Algorithm}

Identifies one of the [Hash algorithms][].

#### `rsaHashedImportParams.name`

* Type: {string} The name of an [RSA signature](#rsa-signatures) or
  [RSA-OAEP](#rsa-oaep) algorithm.

### Class: `RsaHashedKeyGenParams`

#### `rsaHashedKeyGenParams.hash`

* Type: {string|Algorithm}

Identifies one of the [Hash algorithms][].

#### `rsaHashedKeyGenParams.modulusLength`

* Type: {number}

The length in bits of the RSA modulus. As a best practice, this should be
at least `2048`.

#### `rsaHashedKeyGenParams.name`

* Type: {string} The name of an [RSA signature](#rsa-signatures) or
  [RSA-OAEP](#rsa-oaep) algorithm.

#### `rsaHashedKeyGenParams.publicExponent`

* Type: {Uint8Array}

The RSA public exponent. This must be a {Uint8Array} containing a big-endian,
unsigned integer that must fit within 32-bits. The {Uint8Array} may contain an
arbitrary number of leading zero-bits. The value must be a prime number. Unless
there is reason to use a different value, use `new Uint8Array([1, 0, 1])`
(65537) as the public exponent.

### Class: `RsaOaepParams`

#### `rsaOaepParams.label`

* Type: {ArrayBuffer|TypedArray|DataView|Buffer}

An additional collection of bytes that will not be encrypted, but will be bound
to the generated ciphertext.

The `rsaOaepParams.label` parameter is optional.

#### `rsaOaepParams.name`

* Type: {string} The [RSA-OAEP](#rsa-oaep) algorithm name.

### Class: `RsaPssParams`

#### `rsaPssParams.name`

* Type: {string} The [RSA-PSS](#rsa-signatures) algorithm name.

#### `rsaPssParams.saltLength`

* Type: {number}

The length (in bytes) of the random salt to use.

### Class: `TurboShakeParams`

#### `turboShakeParams.domainSeparation`

* Type: {number|undefined}

The optional domain separation byte (0x01-0x7f). Defaults to `0x1f`.

#### `turboShakeParams.name`

* Type: {string} The name of a [TurboSHAKE](#turboshake) algorithm.

#### `turboShakeParams.outputLength`

* Type: {number} The required output length in bits. Must be a nonzero
  multiple of 8.

---
Source: Node.js documentation, https://nodejs.org/api/webcrypto.html. Licence: MIT.
