# Web Crypto API: Result dictionaries

The key encapsulation methods return the following simple JavaScript dictionary
objects.

### Class: `EncapsulatedBits`

A temporary symmetric secret key (represented as {ArrayBuffer}) for message encryption
and the ciphertext (that can be transmitted to the message recipient along with the
message) encrypted by this shared key. The recipient uses their private key to determine
what the shared key is which then allows them to decrypt the message.

#### `encapsulatedBits.ciphertext`

* Type: {ArrayBuffer}

#### `encapsulatedBits.sharedKey`

* Type: {ArrayBuffer}

### Class: `EncapsulatedKey`

A temporary symmetric secret key (represented as {CryptoKey}) for message encryption
and the ciphertext (that can be transmitted to the message recipient along with the
message) encrypted by this shared key. The recipient uses their private key to determine
what the shared key is which then allows them to decrypt the message.

#### `encapsulatedKey.ciphertext`

* Type: {ArrayBuffer}

#### `encapsulatedKey.sharedKey`

* Type: {CryptoKey}

---
Source: Node.js documentation, https://nodejs.org/api/webcrypto.html. Licence: MIT.
