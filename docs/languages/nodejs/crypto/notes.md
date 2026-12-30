# Crypto: Notes

### Using strings as inputs to cryptographic APIs

For historical reasons, many cryptographic APIs provided by Node.js accept
strings as inputs where the underlying cryptographic algorithm works on byte
sequences. These instances include plaintexts, ciphertexts, symmetric keys,
initialization vectors, passphrases, salts, authentication tags,
and additional authenticated data.

When passing strings to cryptographic APIs, consider the following factors.

* Not all byte sequences are valid UTF-8 strings. Therefore, when a byte
  sequence of length `n` is derived from a string, its entropy is generally
  lower than the entropy of a random or pseudorandom `n` byte sequence.
  For example, no UTF-8 string will result in the byte sequence `c0 af`. Secret
  keys should almost exclusively be random or pseudorandom byte sequences.
* Similarly, when converting random or pseudorandom byte sequences to UTF-8
  strings, subsequences that do not represent valid code points may be replaced
  by the Unicode replacement character (`U+FFFD`). The byte representation of
  the resulting Unicode string may, therefore, not be equal to the byte sequence
  that the string was created from.

  ```js
  const original = [0xc0, 0xaf];
  const bytesAsString = Buffer.from(original).toString('utf8');
  const stringAsBytes = Buffer.from(bytesAsString, 'utf8');
  console.log(stringAsBytes);
  // Prints '<Buffer ef bf bd ef bf bd>'.
  ```

  The outputs of ciphers, hash functions, signature algorithms, and key
  derivation functions are pseudorandom byte sequences and should not be
  used as Unicode strings.
* When strings are obtained from user input, some Unicode characters can be
  represented in multiple equivalent ways that result in different byte
  sequences. For example, when passing a user passphrase to a key derivation
  function, such as PBKDF2 or scrypt, the result of the key derivation function
  depends on whether the string uses composed or decomposed characters. Node.js
  does not normalize character representations. Developers should consider using
  [`String.prototype.normalize()`][] on user inputs before passing them to
  cryptographic APIs.

### Legacy streams API (prior to Node.js 0.10)

The Crypto module was added to Node.js before there was the concept of a
unified Stream API, and before there were [`Buffer`][] objects for handling
binary data. As such, many `crypto` classes have methods not
typically found on other Node.js classes that implement the [streams][stream]
API (e.g. `update()`, `final()`, or `digest()`). Also, many methods accepted
and returned `'latin1'` encoded strings by default rather than `Buffer`s. This
default was changed in Node.js 0.9.3 to use [`Buffer`][] objects by default
instead.

### Support for weak or compromised algorithms

The `node:crypto` module still supports some algorithms which are already
compromised and are not recommended for use. The API also allows
the use of ciphers and hashes with a small key size that are too weak for safe
use.

Users should take full responsibility for selecting the crypto
algorithm and key size according to their security requirements.

Based on the recommendations of [NIST SP 800-131A][]:

* MD5 and SHA-1 are no longer acceptable where collision resistance is
  required such as digital signatures.
* The key used with RSA, DSA, and DH algorithms is recommended to have
  at least 2048 bits and that of the curve of ECDSA and ECDH at least
  224 bits, to be safe to use for several years.
* The DH groups of `modp1`, `modp2` and `modp5` have a key size
  smaller than 2048 bits and are not recommended.

See the reference for other recommendations and details.

Some algorithms that have known weaknesses and are of little relevance in
practice are only available through the [legacy provider][], which is not
enabled by default.

### Auditing traditional and post-quantum algorithm use

The [`'crypto.asymmetric.operation'`][] diagnostics channel reports each
`node:crypto` and Web Crypto operation that uses or generates an asymmetric
key. An application can combine multiple operations into one scheme, such as
ECDH with ML-KEM for a hybrid KEM or ECDSA with ML-DSA for a composite
signature. Each component then produces its own event.

The following example prints a stack trace for each operation that reports a
traditional algorithm. This can include a component that the application
intentionally uses as part of a hybrid or composite scheme.

```mjs
import diagnosticsChannel from 'node:diagnostics_channel';

diagnosticsChannel.subscribe('crypto.asymmetric.operation', (message) => {
  const { api, operation, algorithm } = message;
  if (!/^(ml-|slh-|mlkem)/i.test(algorithm)) {
    // Asynchronous operations carry the stack trace of the call.
    const stack = message.stack ?? new Error().stack;
    console.log(`${api} ${operation} ${algorithm}\n${stack}`);
  }
});
```

```cjs
const diagnosticsChannel = require('node:diagnostics_channel');

diagnosticsChannel.subscribe('crypto.asymmetric.operation', (message) => {
  const { api, operation, algorithm } = message;
  if (!/^(ml-|slh-|mlkem)/i.test(algorithm)) {
    // Asynchronous operations carry the stack trace of the call.
    const stack = message.stack ?? new Error().stack;
    console.log(`${api} ${operation} ${algorithm}\n${stack}`);
  }
});
```

TLS connections are not reported on this channel. See
[`'tls.client.handshake'`][] and [`'tls.server.handshake'`][].

### CCM mode

CCM is one of the supported [AEAD algorithms][]. Applications which use this
mode must adhere to certain restrictions when using the cipher API:

* The authentication tag length must be specified during cipher creation by
  setting the `authTagLength` option and must be one of 4, 6, 8, 10, 12, 14 or
  16 bytes.
* The length of the initialization vector (nonce) `N` must be between 7 and 13
  bytes (`7 ≤ N ≤ 13`).
* The length of the plaintext is limited to `2 ** (8 * (15 - N))` bytes.
* When decrypting, the authentication tag must be set via `setAuthTag()` before
  calling `update()`.
  Otherwise, decryption will fail and `final()` will throw an error in
  compliance with section 2.6 of [RFC 3610][].
* Using stream methods such as `write(data)`, `end(data)` or `pipe()` in CCM
  mode might fail as CCM cannot handle more than one chunk of data per instance.
* When passing additional authenticated data (AAD), the length of the actual
  message in bytes must be passed to `setAAD()` via the `plaintextLength`
  option.
  Many crypto libraries include the authentication tag in the ciphertext,
  which means that they produce ciphertexts of the length
  `plaintextLength + authTagLength`. Node.js does not include the authentication
  tag, so the ciphertext length is always `plaintextLength`.
  This is not necessary if no AAD is used.
* As CCM processes the whole message at once, `update()` must be called exactly
  once.
* Even though calling `update()` is sufficient to encrypt/decrypt the message,
  applications _must_ call `final()` to compute or verify the
  authentication tag.

```mjs
import { Buffer } from 'node:buffer';
const {
  createCipheriv,
  createDecipheriv,
  randomBytes,
} = await import('node:crypto');

const key = 'keykeykeykeykeykeykeykey';
const nonce = randomBytes(12);

const aad = Buffer.from('0123456789', 'hex');

const cipher = createCipheriv('aes-192-ccm', key, nonce, {
  authTagLength: 16,
});
const plaintext = 'Hello world';
cipher.setAAD(aad, {
  plaintextLength: Buffer.byteLength(plaintext),
});
const ciphertext = cipher.update(plaintext, 'utf8');
cipher.final();
const tag = cipher.getAuthTag();

// Now transmit { ciphertext, nonce, tag }.

const decipher = createDecipheriv('aes-192-ccm', key, nonce, {
  authTagLength: 16,
});
decipher.setAuthTag(tag);
decipher.setAAD(aad, {
  plaintextLength: ciphertext.length,
});
const receivedPlaintext = decipher.update(ciphertext, null, 'utf8');

try {
  decipher.final();
} catch (err) {
  throw new Error('Authentication failed!', { cause: err });
}

console.log(receivedPlaintext);
```

```cjs
const { Buffer } = require('node:buffer');
const {
  createCipheriv,
  createDecipheriv,
  randomBytes,
} = require('node:crypto');

const key = 'keykeykeykeykeykeykeykey';
const nonce = randomBytes(12);

const aad = Buffer.from('0123456789', 'hex');

const cipher = createCipheriv('aes-192-ccm', key, nonce, {
  authTagLength: 16,
});
const plaintext = 'Hello world';
cipher.setAAD(aad, {
  plaintextLength: Buffer.byteLength(plaintext),
});
const ciphertext = cipher.update(plaintext, 'utf8');
cipher.final();
const tag = cipher.getAuthTag();

// Now transmit { ciphertext, nonce, tag }.

const decipher = createDecipheriv('aes-192-ccm', key, nonce, {
  authTagLength: 16,
});
decipher.setAuthTag(tag);
decipher.setAAD(aad, {
  plaintextLength: ciphertext.length,
});
const receivedPlaintext = decipher.update(ciphertext, null, 'utf8');

try {
  decipher.final();
} catch (err) {
  throw new Error('Authentication failed!', { cause: err });
}

console.log(receivedPlaintext);
```

### CBC-CTS mode

For CBC ciphertext stealing (CBC-CTS) ciphers, the `ctsMode` option to
[`crypto.createCipheriv()`][] or [`crypto.createDecipheriv()`][] selects the
variant:

* `'CS1'` is the default. For block-aligned input, its output is the same as CBC
  mode.
* `'CS2'` is also the same as CBC for block-aligned input. For input with a
  partial final block, it swaps the final full and partial ciphertext blocks
  relative to CS1.
* `'CS3'` is the Kerberos 5 variant. It uses the CS2 ordering for a partial
  final block and swaps the final two ciphertext blocks even for block-aligned
  input.

Encryption and decryption must use the same variant. The option is available
only with CBC-CTS provider ciphers and is not available with BoringSSL.

Applications which use this mode must adhere to these restrictions:

* The plaintext or ciphertext must be at least one block long.
* The ciphertext has the same length as the plaintext.
* `cipher.update()` or `decipher.update()` must be called exactly once with all
  input data. Stream methods such as `write(data)`, `end(data)`, or `pipe()` may
  fail because CBC-CTS does not accept multiple data updates.
* `cipher.final()` or `decipher.final()` must still be called to complete the
  operation.
* `crypto.getCipherInfo()` reports the base mode as `'cbc'`.

### XTS mode

XTS ciphers operate on independently tweakable data units. A `Cipheriv` or
`Decipheriv` instance represents one complete data unit, and its `iv` argument
provides the 16-byte tweak. Use a new instance with the appropriate positional
tweak for each different logical data unit.

Applications which use XTS mode must adhere to these restrictions:

* The plaintext or ciphertext must be at least one 16-byte block. Its length
  does not have to be a multiple of 16 bytes because XTS uses ciphertext
  stealing for a final partial block.
* The ciphertext has the same length as the plaintext.
* `cipher.update()` or `decipher.update()` must be called exactly once with all
  input data. Stream methods such as `write(data)`, `end(data)`, or `pipe()` may
  fail because XTS does not accept multiple data updates.
* `cipher.final()` or `decipher.final()` must still be called to complete the
  operation.

For `sm4-xts`, the `xtsStandard` option to [`crypto.createCipheriv()`][] or
[`crypto.createDecipheriv()`][] selects either the default `'GB'` variant from
GB/T 17964-2021 or the `'IEEE'` variant from IEEE Std 1619-2007. Encryption and
decryption must use the same variant. The option is available only for
`sm4-xts`; it does not apply to AES-XTS ciphers. `sm4-xts` requires OpenSSL 3.2
or later and availability from the default provider.

### AES key wrap modes

AES key wrap (`AES-WRAP`) and AES key wrap with padding (`AES-WRAP-PAD`)
ciphers operate on a complete key-data value rather than on an incremental byte
stream. The inverse-transform variants have the same processing restrictions.

Applications which use an AES key wrap cipher must adhere to these
restrictions:

* `cipher.update()` or `decipher.update()` must be called exactly once with the
  complete, non-empty input value.
* Do not use AES key wrap ciphers as generic [`stream.Transform`][] streams.
  Methods such as `write(data)`, `end(data)`, and `pipe()` can split one value
  across multiple updates, with each update being treated as a separate wrap or
  unwrap operation.
* `cipher.final()` or `decipher.final()` must still be called to complete the
  operation.

### SIV and GCM-SIV modes

`SIV`[^noboringssl] and `GCM-SIV`[^openssl32] are supported [AEAD algorithms][]
when supported by OpenSSL. Applications which use these modes must adhere to
certain restrictions when using the cipher API:

* The authentication tag length is fixed at 16 bytes.
* `AES-SIV` keys are twice the named AES key size: `aes-128-siv` requires a
  32-byte key, `aes-192-siv` requires a 48-byte key, and `aes-256-siv`
  requires a 64-byte key.
* `AES-SIV` ciphers do not use an initialization vector. Pass `null` or a
  zero-length `iv` to [`crypto.createCipheriv()`][] or
  [`crypto.createDecipheriv()`][].
* `AES-SIV` and `AES-GCM-SIV` support zero-length plaintext only with OpenSSL
  3.5 or later.
* `AES-SIV` does not have a separate nonce or IV parameter. RFC 5297 defines
  `AES-SIV` over an ordered list of associated-data inputs. Each `setAAD()`
  call supplies one input in that list. If a protocol uses a nonce with
  `AES-SIV`, call `setAAD(nonce)` after the other associated-data inputs and
  before `update()`. At most 126 associated-data inputs may be supplied.
* `AES-GCM-SIV` ciphers require a 12-byte initialization vector.
* When decrypting, the authentication tag must be set via `setAuthTag()` before
  calling `update()`.
* Using stream methods such as `write(data)`, `end(data)` or `pipe()` might
  fail as these modes cannot handle more than one chunk of data per instance.
* As these modes process the whole message at once, `update()` must be called
  exactly once.
* Even though calling `update()` is sufficient to encrypt/decrypt the message,
  applications _must_ call `final()` to compute or verify the authentication
  tag.

### FIPS mode

Node.js exposes the FIPS support provided by the linked OpenSSL library. Node.js
is not itself FIPS validated. Validation belongs to a specific OpenSSL module or
provider and only applies when it is deployed according to its security policy.
Vendor-provided Node.js or OpenSSL builds can require a different configuration;
follow the vendor's documentation for those builds.

FIPS support uses the provider model described in the [OpenSSL FIPS module
guide][]. Using FIPS-approved implementations requires:

* A correctly installed OpenSSL FIPS provider.
* An OpenSSL [FIPS module configuration file][].
* The FIPS provider to be loaded into the OpenSSL library context used by
  Node.js, normally by activating it in an OpenSSL configuration file when
  Node.js starts.
* The default property query to include `fips=yes` when cryptographic
  implementations are fetched. This can be set from process startup by the
  OpenSSL configuration, [`--enable-fips`][], or [`--force-fips`][], or for
  subsequent fetches by `crypto.setFips(true)`.

An example OpenSSL configuration file looks like this:

```text
nodejs_conf = nodejs_init
config_diagnostics = 1

.include /<absolute path>/fipsmodule.cnf

[nodejs_init]
providers = provider_sect
alg_section = algorithm_sect

[provider_sect]
# The fips section name should match the section name inside the
# included fipsmodule.cnf.
fips = fips_sect
base = base_sect

[base_sect]
activate = 1

[algorithm_sect]
default_properties = fips=yes
```

The `fipsmodule.cnf` file is generated as part of the FIPS provider installation
and contains module integrity and self-test information. The exact command and
arguments are installation-specific; see [OpenSSL FIPS configuration][] and the
[OpenSSL FIPS module guide][]. The installation uses `openssl fipsinstall`.

The example activates the provider and enables the `fips=yes` property query
when Node.js starts. To activate the provider at startup but enable the property
query later with `crypto.setFips(true)`, omit `alg_section = algorithm_sect` and
the `[algorithm_sect]` block. The provider must still be loaded; when using this
startup configuration, keep its activation enabled. `crypto.setFips(true)`
should be called before application code uses other OpenSSL-backed APIs. It is
not equivalent to enabling the property query from process startup because
Node.js initializes some OpenSSL state before application code runs. Use the
example as written, [`--enable-fips`][], or [`--force-fips`][] when the property
query must be active from process startup.

`config_diagnostics` causes configuration errors to prevent startup instead of
being ignored. The `base` provider supplies non-cryptographic supporting
algorithms, such as encoders and decoders, that are commonly needed alongside
the FIPS provider. `default_properties = fips=yes` restricts OpenSSL's default
algorithm selection to implementations that match `fips=yes`.

Set `OPENSSL_CONF` to the OpenSSL configuration file. For a dynamically loaded
provider, `OPENSSL_MODULES` can set the directory containing the provider module.
For example:

```bash
export OPENSSL_CONF=/<path to configuration file>/nodejs.cnf
export OPENSSL_MODULES=/<path to openssl lib>/ossl-modules
```

The [`--openssl-config`][] command-line option selects the configuration file and
takes precedence over `OPENSSL_CONF`. If neither is set, OpenSSL's default
configuration file is used.

By default, Node.js reads the `nodejs_conf` section instead of OpenSSL's usual
`openssl_conf` section. Use [`--openssl-shared-config`][] to read `openssl_conf`,
or build Node.js with `./configure --openssl-conf-name=<name>` to change the
default section name.

The configuration above enables the `fips=yes` property query at startup. The
following controls are also available:

* [`--enable-fips`][] and [`--force-fips`][] enable the property query at startup.
  They do not load or validate a provider or run its self-tests. `--force-fips`
  also prevents FIPS mode from being disabled from script code. With
  `--force-fips=strict`, Node.js also rejects non-approved operations reported
  through the OpenSSL FIPS indicator callback.
* [`crypto.setFips()`][] changes the FIPS/property-query state. It does not
  install, load, initialize, or validate a provider. Implementations fetched
  before the call are not changed.
* [`crypto.getFips()`][] reports the FIPS/property-query state. A return value of
  `1` does not prove that a FIPS provider is loaded or validated.
* With [`--enable-fips-indicator-events`][], the
  [`'crypto.fips.indicator'`][] diagnostics channel reports non-approved
  operations permitted by an OpenSSL FIPS provider configured for
  backwards compatibility.

Only algorithms available under the active FIPS settings can be used. If no
loaded provider supplies a requested cryptographic implementation matching
`fips=yes`, fetching it fails, typically with
`ERR_OSSL_EVP_UNSUPPORTED`. The same error can occur for algorithms that
Node.js supports when FIPS mode is disabled but that are unavailable under the
active FIPS settings.

OpenSSL documents that the same FIPS provider cannot be used by multiple copies
of `libcrypto` in one process. This can affect native addons that load another
copy of `libcrypto`; OpenSSL's documented workaround is to use a separate copy
of the provider for each `libcrypto` instance. See [OpenSSL FIPS provider
limitations][].

---
Source: Node.js documentation, https://nodejs.org/api/crypto.html. Licence: MIT.
