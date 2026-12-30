# Web Crypto API: Examples

<a id="generating-keys"></a> <a id="aes-keys"></a> <a id="ecdsa-key-pairs"></a> <a id="ed25519x25519-key-pairs"></a> <a id="hmac-keys"></a> <a id="rsa-key-pairs"></a>

Each example is self-contained and generates or imports the keys it uses.
See [`subtle.generateKey()`][] and [Algorithm support][] for key generation
parameters and supported algorithms.

### Digest

Hash a UTF-8 string and encode the digest as hexadecimal.

```mjs
const { subtle } = globalThis.crypto;
const data = new TextEncoder().encode('Hello, world!');
const digest = await subtle.digest('SHA-256', data);

console.log(new Uint8Array(digest).toHex());
// 315f5bdb76d078c43b8ac0064e4a0164612b1fce77c869345bfc94c75894edd3
```

#### Extendable-output digest

TurboSHAKE256 is an extendable-output function (XOF). Set `outputLength` in
bits to choose the digest length. This example requests 512 bits (64 bytes).

```mjs
const { subtle } = globalThis.crypto;
const data = new TextEncoder().encode('Hello, world!');
const digest = await subtle.digest({
  name: 'TurboSHAKE256',
  outputLength: 512,
}, data);

console.log(new Uint8Array(digest).toHex());
// d803c703432cee0d62b5ff89af75bb4b6ed280f5db1bddcdf7d22f02b5c2e0875c8808ef6c21ee4f949f8875672a0ab1108cb5e022141f2f2b652654aa4b96fc
```

### Encryption and decryption

Generate an AES-GCM key, encrypt a message, and decrypt it using the same key
and initialization vector.

```mjs
const { subtle } = globalThis.crypto;
const key = await subtle.generateKey(
  { name: 'AES-GCM', length: 256 },
  false,
  ['encrypt', 'decrypt'],
);
const iv = crypto.getRandomValues(new Uint8Array(12));
const data = new TextEncoder().encode('Hello, world!');
const ciphertext = await subtle.encrypt({ name: 'AES-GCM', iv }, key, data);
const plaintext = await subtle.decrypt({ name: 'AES-GCM', iv }, key, ciphertext);

console.log(new TextDecoder().decode(plaintext));
// Hello, world!
```

### Sign and verify

Generate an ML-DSA-65 key pair, sign with the private key, and verify with the
public key.

```mjs
const { subtle } = globalThis.crypto;
const { privateKey, publicKey } = await subtle.generateKey(
  'ML-DSA-65',
  false,
  ['sign', 'verify'],
);
const data = new TextEncoder().encode('Hello, world!');
const signature = await subtle.sign('ML-DSA-65', privateKey, data);
const verified = await subtle.verify('ML-DSA-65', publicKey, signature, data);

console.log(verified);
// true
```

### Exporting and importing keys

Export a public key as SPKI, then import it for verification. The generated
private key remains non-extractable.

```mjs
const { subtle } = globalThis.crypto;
const { privateKey, publicKey } = await subtle.generateKey(
  'ML-DSA-65',
  false,
  ['sign', 'verify'],
);
const spki = await subtle.exportKey('spki', publicKey);
const importedKey = await subtle.importKey('spki', spki, 'ML-DSA-65', false, ['verify']);
const data = new TextEncoder().encode('Hello, world!');
const signature = await subtle.sign('ML-DSA-65', privateKey, data);

console.log(await subtle.verify('ML-DSA-65', importedKey, signature, data));
// true
```

### Wrapping and unwrapping keys

Wrap an extractable AES key with AES-KW, then restore it as a non-extractable
key and use it to decrypt a message.

```mjs
const { subtle } = globalThis.crypto;
const key = await subtle.generateKey(
  { name: 'AES-GCM', length: 256 },
  true,
  ['encrypt', 'decrypt'],
);
const wrappingKey = await subtle.generateKey(
  { name: 'AES-KW', length: 256 },
  false,
  ['wrapKey', 'unwrapKey'],
);
const wrappedKey = await subtle.wrapKey('raw-secret', key, wrappingKey, 'AES-KW');
const unwrappedKey = await subtle.unwrapKey(
  'raw-secret',
  wrappedKey,
  wrappingKey,
  'AES-KW',
  { name: 'AES-GCM', length: 256 },
  false,
  ['encrypt', 'decrypt'],
);
const iv = crypto.getRandomValues(new Uint8Array(12));
const data = new TextEncoder().encode('Hello, world!');
const ciphertext = await subtle.encrypt({ name: 'AES-GCM', iv }, key, data);
const plaintext = await subtle.decrypt(
  { name: 'AES-GCM', iv },
  unwrappedKey,
  ciphertext,
);

console.log(new TextDecoder().decode(plaintext));
// Hello, world!
```

### Deriving bits and keys

#### Deriving bits

Use HKDF to derive 256 bits from random key material.

```mjs
const { subtle } = globalThis.crypto;
const keyMaterial = await subtle.importKey(
  'raw-secret',
  crypto.getRandomValues(new Uint8Array(32)),
  'HKDF',
  false,
  ['deriveBits'],
);
const bits = await subtle.deriveBits({
  name: 'HKDF',
  hash: 'SHA-256',
  salt: crypto.getRandomValues(new Uint8Array(16)),
  info: new TextEncoder().encode('example key derivation'),
}, keyMaterial, 256);

console.log(bits.byteLength);
// 32
```

#### Deriving a key from a password

Use PBKDF2 to derive a non-extractable AES-GCM key from a password.

```mjs
const { subtle } = globalThis.crypto;
const passwordKey = await subtle.importKey(
  'raw-secret',
  new TextEncoder().encode('correct horse battery staple'),
  'PBKDF2',
  false,
  ['deriveKey'],
);
const key = await subtle.deriveKey({
  name: 'PBKDF2',
  hash: 'SHA-256',
  salt: crypto.getRandomValues(new Uint8Array(16)),
  iterations: 100_000,
}, passwordKey, { name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt']);

console.log(key.type, key.extractable);
// secret false
```

### Establishing a shared key

<a id="key-encapsulation"></a>

Use ML-KEM-768 to establish non-extractable HKDF keys for the sender and
recipient. Derive AES-GCM keys with HKDF-SHA384, then encrypt and decrypt a message.

```mjs
const { subtle } = globalThis.crypto;
const recipient = await subtle.generateKey(
  'ML-KEM-768', false, ['encapsulateKey', 'decapsulateKey'],
);
const { sharedKey: senderHkdfKey, ciphertext: encapsulatedKey } =
  await subtle.encapsulateKey(
    'ML-KEM-768', recipient.publicKey, 'HKDF', false, ['deriveKey'],
  );
const recipientHkdfKey = await subtle.decapsulateKey(
  'ML-KEM-768', recipient.privateKey, encapsulatedKey, 'HKDF', false, ['deriveKey'],
);
const hkdfParams = {
  name: 'HKDF',
  hash: 'SHA-384',
  salt: crypto.getRandomValues(new Uint8Array(48)),
  info: new TextEncoder().encode('example AES-GCM key'),
};
const senderKey = await subtle.deriveKey(
  hkdfParams, senderHkdfKey, { name: 'AES-GCM', length: 256 }, false, ['encrypt'],
);
const recipientKey = await subtle.deriveKey(
  hkdfParams, recipientHkdfKey, { name: 'AES-GCM', length: 256 }, false, ['decrypt'],
);
const iv = crypto.getRandomValues(new Uint8Array(12));
const data = new TextEncoder().encode('Hello, world!');
const ciphertext = await subtle.encrypt({ name: 'AES-GCM', iv }, senderKey, data);
const plaintext = await subtle.decrypt(
  { name: 'AES-GCM', iv },
  recipientKey,
  ciphertext,
);

console.log(new TextDecoder().decode(plaintext));
// Hello, world!
```

### Checking for runtime algorithm support

Check whether ML-DSA-65 key generation and signing with context data are
supported.

```mjs
const algorithm = {
  name: 'ML-DSA-65',
  context: new TextEncoder().encode('example signing context'),
};

console.log(SubtleCrypto.supports('generateKey', algorithm.name));
console.log(SubtleCrypto.supports('sign', algorithm));
```

---
Source: Node.js documentation, https://nodejs.org/api/webcrypto.html. Licence: MIT.
