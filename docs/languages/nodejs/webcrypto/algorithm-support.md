# Web Crypto API: Algorithm support

<a id="key-management-apis"></a> <a id="crypto-operation-apis"></a>

The following reference lists the accepted algorithm names, supported methods,
parameter dictionaries, key usages, and key formats. Availability depends on
runtime support; see [Checking for runtime algorithm support][].

The parameter tables link to [Algorithm parameters](#algorithm-parameters).
{Algorithm} indicates that no additional algorithm-specific fields are required.
Export formats apply to extractable keys. Format names are defined in
[Key formats][].

For [`subtle.wrapKey()`][] and [`subtle.unwrapKey()`][], the operation tables describe
the wrapping algorithm. The key being wrapped or unwrapped uses its own algorithm's
format table. For key encapsulation, `sharedKeyAlgorithm` uses the destination
algorithm's import parameters.

### Encryption and key wrapping

#### AES ciphers

| Name                       | Encrypt, decrypt, wrap, and unwrap parameters |
| -------------------------- | --------------------------------------------- |
| `'AES-CBC'`                | {AesCbcParams}                                |
| `'AES-CTR'`                | {AesCtrParams}                                |
| `'AES-GCM'`                | {AeadParams}                                  |
| `'AES-OCB'`[^modern-algos] | {AeadParams}                                  |

| Method                                                                                           | Algorithm parameter      |
| ------------------------------------------------------------------------------------------------ | ------------------------ |
| [`subtle.generateKey()`][]                                                                       | {AesKeyGenParams}        |
| [`subtle.importKey()`][]                                                                         | {Algorithm}              |
| [`subtle.exportKey()`][]                                                                         | No algorithm argument    |
| [`subtle.encrypt()`][], [`subtle.decrypt()`][], [`subtle.wrapKey()`][], [`subtle.unwrapKey()`][] | See the name table above |
| `derivedKeyType` in [`subtle.deriveKey()`][]                                                     | {AesDerivedKeyParams}    |

| Key type                | Import formats                   | Export formats                   | Key usages                                           |
| ----------------------- | -------------------------------- | -------------------------------- | ---------------------------------------------------- |
| `'secret'`, CBC/CTR/GCM | `'jwk'`, `'raw'`, `'raw-secret'` | `'jwk'`, `'raw'`, `'raw-secret'` | `'encrypt'`, `'decrypt'`, `'wrapKey'`, `'unwrapKey'` |
| `'secret'`, OCB         | `'jwk'`, `'raw-secret'`          | `'jwk'`, `'raw-secret'`          | `'encrypt'`, `'decrypt'`, `'wrapKey'`, `'unwrapKey'` |

#### AES-KW

Name: `'AES-KW'`.

| Method                                                                     | Algorithm parameter   |
| -------------------------------------------------------------------------- | --------------------- |
| [`subtle.generateKey()`][]                                                 | {AesKeyGenParams}     |
| [`subtle.importKey()`][], [`subtle.wrapKey()`][], [`subtle.unwrapKey()`][] | {Algorithm}           |
| [`subtle.exportKey()`][]                                                   | No algorithm argument |
| `derivedKeyType` in [`subtle.deriveKey()`][]                               | {AesDerivedKeyParams} |

| Key type   | Import formats                   | Export formats                   | Key usages                 |
| ---------- | -------------------------------- | -------------------------------- | -------------------------- |
| `'secret'` | `'jwk'`, `'raw'`, `'raw-secret'` | `'jwk'`, `'raw'`, `'raw-secret'` | `'wrapKey'`, `'unwrapKey'` |

#### ChaCha20-Poly1305

Name: `'ChaCha20-Poly1305'`[^modern-algos].

| Method                                                                                           | Algorithm parameter   |
| ------------------------------------------------------------------------------------------------ | --------------------- |
| [`subtle.generateKey()`][], [`subtle.importKey()`][]                                             | {Algorithm}           |
| [`subtle.exportKey()`][]                                                                         | No algorithm argument |
| [`subtle.encrypt()`][], [`subtle.decrypt()`][], [`subtle.wrapKey()`][], [`subtle.unwrapKey()`][] | {AeadParams}          |
| `derivedKeyType` in [`subtle.deriveKey()`][]                                                     | {Algorithm}           |

| Key type   | Import formats          | Export formats          | Key usages                                           |
| ---------- | ----------------------- | ----------------------- | ---------------------------------------------------- |
| `'secret'` | `'jwk'`, `'raw-secret'` | `'jwk'`, `'raw-secret'` | `'encrypt'`, `'decrypt'`, `'wrapKey'`, `'unwrapKey'` |

#### RSA-OAEP

Name: `'RSA-OAEP'`.

| Method                                                                                           | Algorithm parameter     |
| ------------------------------------------------------------------------------------------------ | ----------------------- |
| [`subtle.generateKey()`][]                                                                       | {RsaHashedKeyGenParams} |
| [`subtle.importKey()`][]                                                                         | {RsaHashedImportParams} |
| [`subtle.exportKey()`][], [`subtle.getPublicKey()`][]                                            | No algorithm argument   |
| [`subtle.encrypt()`][], [`subtle.decrypt()`][], [`subtle.wrapKey()`][], [`subtle.unwrapKey()`][] | {RsaOaepParams}         |

| Key type    | Import formats     | Export formats     | Key usages                 |
| ----------- | ------------------ | ------------------ | -------------------------- |
| `'public'`  | `'spki'`, `'jwk'`  | `'spki'`, `'jwk'`  | `'encrypt'`, `'wrapKey'`   |
| `'private'` | `'pkcs8'`, `'jwk'` | `'pkcs8'`, `'jwk'` | `'decrypt'`, `'unwrapKey'` |

### Signatures and message authentication

#### RSA signatures

| Name                  | Sign and verify parameters |
| --------------------- | -------------------------- |
| `'RSA-PSS'`           | {RsaPssParams}             |
| `'RSASSA-PKCS1-v1_5'` | {Algorithm}                |

| Method                                                | Algorithm parameter      |
| ----------------------------------------------------- | ------------------------ |
| [`subtle.generateKey()`][]                            | {RsaHashedKeyGenParams}  |
| [`subtle.importKey()`][]                              | {RsaHashedImportParams}  |
| [`subtle.exportKey()`][], [`subtle.getPublicKey()`][] | No algorithm argument    |
| [`subtle.sign()`][], [`subtle.verify()`][]            | See the name table above |

| Key type    | Import formats     | Export formats     | Key usages |
| ----------- | ------------------ | ------------------ | ---------- |
| `'public'`  | `'spki'`, `'jwk'`  | `'spki'`, `'jwk'`  | `'verify'` |
| `'private'` | `'pkcs8'`, `'jwk'` | `'pkcs8'`, `'jwk'` | `'sign'`   |

#### ECDSA

Name: `'ECDSA'`.

| Method                                                | Algorithm parameter   |
| ----------------------------------------------------- | --------------------- |
| [`subtle.generateKey()`][]                            | {EcKeyGenParams}      |
| [`subtle.importKey()`][]                              | {EcKeyImportParams}   |
| [`subtle.exportKey()`][], [`subtle.getPublicKey()`][] | No algorithm argument |
| [`subtle.sign()`][], [`subtle.verify()`][]            | {EcdsaParams}         |

| Key type    | Import formats                             | Export formats                             | Key usages |
| ----------- | ------------------------------------------ | ------------------------------------------ | ---------- |
| `'public'`  | `'spki'`, `'jwk'`, `'raw'`, `'raw-public'` | `'spki'`, `'jwk'`, `'raw'`, `'raw-public'` | `'verify'` |
| `'private'` | `'pkcs8'`, `'jwk'`                         | `'pkcs8'`, `'jwk'`                         | `'sign'`   |

#### EdDSA

| Name                      | Sign and verify parameters |
| ------------------------- | -------------------------- |
| `'Ed25519'`               | {Algorithm}                |
| `'Ed448'`[^secure-curves] | {ContextParams}            |

| Method                                                | Algorithm parameter      |
| ----------------------------------------------------- | ------------------------ |
| [`subtle.generateKey()`][]                            | {Algorithm}              |
| [`subtle.importKey()`][]                              | {Algorithm}              |
| [`subtle.exportKey()`][], [`subtle.getPublicKey()`][] | No algorithm argument    |
| [`subtle.sign()`][], [`subtle.verify()`][]            | See the name table above |

| Key type    | Import formats                             | Export formats                             | Key usages |
| ----------- | ------------------------------------------ | ------------------------------------------ | ---------- |
| `'public'`  | `'spki'`, `'jwk'`, `'raw'`, `'raw-public'` | `'spki'`, `'jwk'`, `'raw'`, `'raw-public'` | `'verify'` |
| `'private'` | `'pkcs8'`, `'jwk'`                         | `'pkcs8'`, `'jwk'`                         | `'sign'`   |

#### HMAC

Name: `'HMAC'`.

| Method                                       | Algorithm parameter   |
| -------------------------------------------- | --------------------- |
| [`subtle.generateKey()`][]                   | {HmacKeyGenParams}    |
| [`subtle.importKey()`][]                     | {HmacImportParams}    |
| [`subtle.exportKey()`][]                     | No algorithm argument |
| [`subtle.sign()`][], [`subtle.verify()`][]   | {Algorithm}           |
| `derivedKeyType` in [`subtle.deriveKey()`][] | {HmacImportParams}    |

| Key type   | Import formats                   | Export formats                   | Key usages           |
| ---------- | -------------------------------- | -------------------------------- | -------------------- |
| `'secret'` | `'jwk'`, `'raw'`, `'raw-secret'` | `'jwk'`, `'raw'`, `'raw-secret'` | `'sign'`, `'verify'` |

#### KMAC

Names: `'KMAC128'`, `'KMAC256'`[^modern-algos].

| Method                                       | Algorithm parameter   |
| -------------------------------------------- | --------------------- |
| [`subtle.generateKey()`][]                   | {KmacKeyGenParams}    |
| [`subtle.importKey()`][]                     | {KmacImportParams}    |
| [`subtle.exportKey()`][]                     | No algorithm argument |
| [`subtle.sign()`][], [`subtle.verify()`][]   | {KmacParams}          |
| `derivedKeyType` in [`subtle.deriveKey()`][] | {KmacImportParams}    |

| Key type   | Import formats          | Export formats          | Key usages           |
| ---------- | ----------------------- | ----------------------- | -------------------- |
| `'secret'` | `'jwk'`, `'raw-secret'` | `'jwk'`, `'raw-secret'` | `'sign'`, `'verify'` |

#### ML-DSA

Names: `'ML-DSA-44'`, `'ML-DSA-65'`, `'ML-DSA-87'`[^modern-algos].

| Method                                                | Algorithm parameter   |
| ----------------------------------------------------- | --------------------- |
| [`subtle.generateKey()`][]                            | {Algorithm}           |
| [`subtle.importKey()`][]                              | {Algorithm}           |
| [`subtle.exportKey()`][], [`subtle.getPublicKey()`][] | No algorithm argument |
| [`subtle.sign()`][], [`subtle.verify()`][]            | {ContextParams}       |

| Key type    | Import formats                    | Export formats                    | Key usages |
| ----------- | --------------------------------- | --------------------------------- | ---------- |
| `'public'`  | `'spki'`, `'jwk'`, `'raw-public'` | `'spki'`, `'jwk'`, `'raw-public'` | `'verify'` |
| `'private'` | `'pkcs8'`, `'jwk'`, `'raw-seed'`  | `'pkcs8'`, `'jwk'`, `'raw-seed'`  | `'sign'`   |

### Key agreement and encapsulation

#### ECDH

Name: `'ECDH'`.

| Method                                                | Algorithm parameter   |
| ----------------------------------------------------- | --------------------- |
| [`subtle.generateKey()`][]                            | {EcKeyGenParams}      |
| [`subtle.importKey()`][]                              | {EcKeyImportParams}   |
| [`subtle.exportKey()`][], [`subtle.getPublicKey()`][] | No algorithm argument |
| [`subtle.deriveBits()`][], [`subtle.deriveKey()`][]   | {EcdhKeyDeriveParams} |

| Key type    | Import formats                             | Export formats                             | Key usages                    |
| ----------- | ------------------------------------------ | ------------------------------------------ | ----------------------------- |
| `'public'`  | `'spki'`, `'jwk'`, `'raw'`, `'raw-public'` | `'spki'`, `'jwk'`, `'raw'`, `'raw-public'` | None                          |
| `'private'` | `'pkcs8'`, `'jwk'`                         | `'pkcs8'`, `'jwk'`                         | `'deriveBits'`, `'deriveKey'` |

#### X25519 and X448

Names: `'X25519'`, `'X448'`[^secure-curves].

| Method                                                | Algorithm parameter   |
| ----------------------------------------------------- | --------------------- |
| [`subtle.generateKey()`][]                            | {Algorithm}           |
| [`subtle.importKey()`][]                              | {Algorithm}           |
| [`subtle.exportKey()`][], [`subtle.getPublicKey()`][] | No algorithm argument |
| [`subtle.deriveBits()`][], [`subtle.deriveKey()`][]   | {EcdhKeyDeriveParams} |

| Key type    | Import formats                             | Export formats                             | Key usages                    |
| ----------- | ------------------------------------------ | ------------------------------------------ | ----------------------------- |
| `'public'`  | `'spki'`, `'jwk'`, `'raw'`, `'raw-public'` | `'spki'`, `'jwk'`, `'raw'`, `'raw-public'` | None                          |
| `'private'` | `'pkcs8'`, `'jwk'`                         | `'pkcs8'`, `'jwk'`                         | `'deriveBits'`, `'deriveKey'` |

#### ML-KEM

Names: `'ML-KEM-512'`, `'ML-KEM-768'`, `'ML-KEM-1024'`[^modern-algos].

| Method                                                        | Algorithm parameter   |
| ------------------------------------------------------------- | --------------------- |
| [`subtle.generateKey()`][]                                    | {Algorithm}           |
| [`subtle.importKey()`][]                                      | {Algorithm}           |
| [`subtle.exportKey()`][], [`subtle.getPublicKey()`][]         | No algorithm argument |
| [`subtle.encapsulateBits()`][], [`subtle.encapsulateKey()`][] | {Algorithm}           |
| [`subtle.decapsulateBits()`][], [`subtle.decapsulateKey()`][] | {Algorithm}           |

| Key type    | Import formats                    | Export formats                    | Key usages                              |
| ----------- | --------------------------------- | --------------------------------- | --------------------------------------- |
| `'public'`  | `'spki'`, `'jwk'`, `'raw-public'` | `'spki'`, `'jwk'`, `'raw-public'` | `'encapsulateBits'`, `'encapsulateKey'` |
| `'private'` | `'pkcs8'`, `'jwk'`, `'raw-seed'`  | `'pkcs8'`, `'jwk'`, `'raw-seed'`  | `'decapsulateBits'`, `'decapsulateKey'` |

#### Hybrid KEM

Names: `'MLKEM768-P256'`, `'MLKEM768-X25519'`,
`'MLKEM1024-P384'`[^modern-algos].

| Method                                                        | Algorithm parameter   |
| ------------------------------------------------------------- | --------------------- |
| [`subtle.generateKey()`][]                                    | {Algorithm}           |
| [`subtle.importKey()`][]                                      | {Algorithm}           |
| [`subtle.exportKey()`][], [`subtle.getPublicKey()`][]         | No algorithm argument |
| [`subtle.encapsulateBits()`][], [`subtle.encapsulateKey()`][] | {Algorithm}           |
| [`subtle.decapsulateBits()`][], [`subtle.decapsulateKey()`][] | {Algorithm}           |

| Key type    | Import formats          | Export formats          | Key usages                              |
| ----------- | ----------------------- | ----------------------- | --------------------------------------- |
| `'public'`  | `'jwk'`, `'raw-public'` | `'jwk'`, `'raw-public'` | `'encapsulateBits'`, `'encapsulateKey'` |
| `'private'` | `'jwk'`, `'raw-seed'`   | `'jwk'`, `'raw-seed'`   | `'decapsulateBits'`, `'decapsulateKey'` |

### Key derivation

The following algorithms use non-extractable secret keys. They can also be
used as `derivedKeyType` with [ECDH](#ecdh) or
[X25519 and X448](#x25519-and-x448) to import the complete shared secret.

#### HKDF

Name: `'HKDF'`.

| Method                                              | Algorithm parameter |
| --------------------------------------------------- | ------------------- |
| [`subtle.importKey()`][]                            | {Algorithm}         |
| `derivedKeyType` in [`subtle.deriveKey()`][]        | {Algorithm}         |
| [`subtle.deriveBits()`][], [`subtle.deriveKey()`][] | {HkdfParams}        |

| Key type   | Import formats          | Export formats | Key usages                    |
| ---------- | ----------------------- | -------------- | ----------------------------- |
| `'secret'` | `'raw'`, `'raw-secret'` | Not supported  | `'deriveBits'`, `'deriveKey'` |

#### PBKDF2

Name: `'PBKDF2'`.

| Method                                              | Algorithm parameter |
| --------------------------------------------------- | ------------------- |
| [`subtle.importKey()`][]                            | {Algorithm}         |
| `derivedKeyType` in [`subtle.deriveKey()`][]        | {Algorithm}         |
| [`subtle.deriveBits()`][], [`subtle.deriveKey()`][] | {Pbkdf2Params}      |

| Key type   | Import formats          | Export formats | Key usages                    |
| ---------- | ----------------------- | -------------- | ----------------------------- |
| `'secret'` | `'raw'`, `'raw-secret'` | Not supported  | `'deriveBits'`, `'deriveKey'` |

#### Argon2

Names: `'Argon2d'`, `'Argon2i'`, `'Argon2id'`[^modern-algos].

| Method                                              | Algorithm parameter |
| --------------------------------------------------- | ------------------- |
| [`subtle.importKey()`][]                            | {Algorithm}         |
| `derivedKeyType` in [`subtle.deriveKey()`][]        | {Algorithm}         |
| [`subtle.deriveBits()`][], [`subtle.deriveKey()`][] | {Argon2Params}      |

| Key type   | Import formats | Export formats | Key usages                    |
| ---------- | -------------- | -------------- | ----------------------------- |
| `'secret'` | `'raw-secret'` | Not supported  | `'deriveBits'`, `'deriveKey'` |

### Hash algorithms

The `hash` members of RSA, HMAC, ECDSA, HKDF, and PBKDF2 parameter dictionaries
accept the names listed under [SHA-1](#sha-1), [SHA-2](#sha-2), and
[SHA-3](#sha-3). Other digest families below cannot be used as `hash` values.

### Digests

#### SHA-1

Name: `'SHA-1'`.

| Method                | Algorithm parameter |
| --------------------- | ------------------- |
| [`subtle.digest()`][] | {Algorithm}         |

#### SHA-2

Names: `'SHA-256'`, `'SHA-384'`, `'SHA-512'`.

| Method                | Algorithm parameter |
| --------------------- | ------------------- |
| [`subtle.digest()`][] | {Algorithm}         |

#### SHA-3

Names: `'SHA3-256'`, `'SHA3-384'`, `'SHA3-512'`[^modern-algos].

| Method                | Algorithm parameter |
| --------------------- | ------------------- |
| [`subtle.digest()`][] | {Algorithm}         |

#### cSHAKE

Names: `'cSHAKE128'`, `'cSHAKE256'`[^modern-algos].

| Method                | Algorithm parameter |
| --------------------- | ------------------- |
| [`subtle.digest()`][] | {CShakeParams}      |

#### KangarooTwelve

Names: `'KT128'`, `'KT256'`[^modern-algos].

| Method                | Algorithm parameter    |
| --------------------- | ---------------------- |
| [`subtle.digest()`][] | {KangarooTwelveParams} |

#### TurboSHAKE

Names: `'TurboSHAKE128'`, `'TurboSHAKE256'`[^modern-algos].

| Method                | Algorithm parameter |
| --------------------- | ------------------- |
| [`subtle.digest()`][] | {TurboShakeParams}  |

### Key Formats

[`subtle.importKey()`][] and [`subtle.exportKey()`][] use the format names below.
Each family's format table specifies which key types and directions it supports.
[`subtle.wrapKey()`][] and [`subtle.unwrapKey()`][] use the same export and import
formats, respectively.

| Format                        | Representation                                                  |
| ----------------------------- | --------------------------------------------------------------- |
| `'jwk'`                       | A JavaScript object representing a [JSON Web Key][].            |
| `'spki'`                      | A DER-encoded SubjectPublicKeyInfo public key.                  |
| `'pkcs8'`                     | A DER-encoded PKCS#8 private key.                               |
| `'raw-public'`[^modern-algos] | Unformatted public key bytes.                                   |
| `'raw-secret'`[^modern-algos] | Unformatted secret key bytes.                                   |
| `'raw-seed'`[^modern-algos]   | Private key seed bytes.                                         |
| `'raw'`                       | An alias for the raw public or secret key formats where listed. |

---
Source: Node.js documentation, https://nodejs.org/api/webcrypto.html. Licence: MIT.
