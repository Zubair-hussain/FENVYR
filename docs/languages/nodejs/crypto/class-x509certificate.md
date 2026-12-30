# Crypto: Class: X509Certificate

Encapsulates an X509 certificate and provides read-only access to
its information.

```mjs
const { X509Certificate } = await import('node:crypto');

const x509 = new X509Certificate('{... pem encoded cert ...}');

console.log(x509.subject);
```

```cjs
const { X509Certificate } = require('node:crypto');

const x509 = new X509Certificate('{... pem encoded cert ...}');

console.log(x509.subject);
```

### `new X509Certificate(buffer)`

* `buffer` {string|TypedArray|Buffer|DataView} A PEM or DER encoded
  X509 Certificate.

### `x509.ca`

* Type: {boolean} Will be `true` if this is a Certificate Authority (CA)
  certificate.

### `x509.checkEmail(email[, options])`

* `email` {string}
* `options` {Object}
  * `subject` {string} `'default'`, `'always'`, or `'never'`.
    **Default:** `'default'`.
* Returns: {string|undefined} Returns `email` if the certificate matches,
  `undefined` if it does not.

Checks whether the certificate matches the given email address.

If the `'subject'` option is undefined or set to `'default'`, the certificate
subject is considered according to OpenSSL's default behavior.

If the `'subject'` option is set to `'always'` and if the subject alternative
name extension either does not exist or does not contain a matching email
address, the certificate subject is considered.

If the `'subject'` option is set to `'never'`, the certificate subject is never
considered, even if the certificate contains no subject alternative names.

### `x509.checkHost(name[, options])`

* `name` {string}
* `options` {Object}
  * `subject` {string} `'default'`, `'always'`, or `'never'`.
    **Default:** `'default'`.
  * `wildcards` {boolean} **Default:** `true`.
  * `partialWildcards` {boolean} **Default:** `true`.
  * `multiLabelWildcards` {boolean} **Default:** `false`.
  * `singleLabelSubdomains` {boolean} **Default:** `false`.
* Returns: {string|undefined} Returns a subject name that matches `name`,
  or `undefined` if no subject name matches `name`.

Checks whether the certificate matches the given host name.

If the certificate matches the given host name, the matching subject name is
returned. The returned name might be an exact match (e.g., `foo.example.com`)
or it might contain wildcards (e.g., `*.example.com`). Because host name
comparisons are case-insensitive, the returned subject name might also differ
from the given `name` in capitalization.

If the `'subject'` option is undefined or set to `'default'`, the certificate
subject is considered according to OpenSSL's default behavior.

If the `'subject'` option is set to `'always'` and if the subject alternative
name extension either does not exist or does not contain a matching DNS name,
the certificate subject is considered.

If the `'subject'` option is set to `'never'`, the certificate subject is never
considered, even if the certificate contains no subject alternative names.

### `x509.checkIP(ip)`

* `ip` {string}
* Returns: {string|undefined} Returns `ip` if the certificate matches,
  `undefined` if it does not.

Checks whether the certificate matches the given IP address (IPv4 or IPv6).

Only [RFC 5280][] `iPAddress` subject alternative names are considered, and they
must match the given `ip` address exactly. Other subject alternative names as
well as the subject field of the certificate are ignored.

### `x509.checkIssued(otherCert)`

* `otherCert` {X509Certificate}
* Returns: {boolean}

Checks whether this certificate was potentially issued by the given `otherCert`
by comparing the certificate metadata.

This is useful for pruning a list of possible issuer certificates which have been
selected using a more rudimentary filtering routine, i.e. just based on subject
and issuer names.

Finally, to verify that this certificate's signature was produced by a private key
corresponding to `otherCert`'s public key use [`x509.verify(publicKey)`][]
with `otherCert`'s public key represented as a [`KeyObject`][]
like so

```js
if (!x509.verify(otherCert.publicKey)) {
  throw new Error('otherCert did not issue x509');
}
```

### `x509.checkPrivateKey(privateKey)`

* `privateKey` {KeyObject} A private key.
* Returns: {boolean}

Checks whether the public key for this certificate is consistent with
the given private key.

Returns `false` if the keys do not match. Throws
`ERR_CRYPTO_UNSUPPORTED_OPERATION` if the keys cannot be compared,
or `ERR_CRYPTO_OPERATION_FAILED` if the comparison cannot be completed.

### `x509.extensions`

* Type: {Object\[]}
  * `oid` {string} The canonical dotted-decimal extension OID.
  * `critical` {boolean} Whether the extension is critical.
  * `value` {Buffer} The bytes contained in the extension's `extnValue` OCTET
    STRING. The OCTET STRING tag and length are not included.

One entry is returned for every extension, in the order in which it appears in
the certificate. Unknown extensions and repeated OIDs are included. The
contents of `value` are not decoded according to `oid`. A certificate with no
extensions produces an empty array.

Unlike [`x509.subjectAltName`][], [`x509.infoAccess`][], and
[`x509.keyUsage`][] (Extended Key Usage), which decode or format selected
extension types, this property exposes raw extension contents. `value` contains
the exact extension value bytes, not a complete encoded `Extension` record.
The extension-specific syntax is not validated.

Each access returns a new array containing new objects and `Buffer`s. Modifying
them does not affect the certificate or later accesses.

For example, a Basic Constraints extension allowing a certificate to act as a
CA can appear as:

```js
console.log(x509.extensions[0]);
// {
//   oid: '2.5.29.19',
//   critical: true,
//   value: <Buffer 30 03 01 01 ff>
// }
```

Accessing this property throws `ERR_CRYPTO_INVALID_X509_CERTIFICATE` if the
extensions cannot be inspected.

### `x509.fingerprint`

* Type: {string}

The SHA-1 fingerprint of this certificate.

Throws if the fingerprint cannot be calculated.

Because SHA-1 is cryptographically broken and because the security of SHA-1 is
significantly worse than that of algorithms that are commonly used to sign
certificates, consider using [`x509.fingerprint256`][] instead.

### `x509.fingerprint256`

* Type: {string}

The SHA-256 fingerprint of this certificate.

Throws if the fingerprint cannot be calculated.

### `x509.fingerprint512`

* Type: {string}

The SHA-512 fingerprint of this certificate.

Throws if the fingerprint cannot be calculated.

Because computing the SHA-256 fingerprint is usually faster and because it is
only half the size of the SHA-512 fingerprint, [`x509.fingerprint256`][] may be
a better choice. While SHA-512 presumably provides a higher level of security in
general, the security of SHA-256 matches that of most algorithms that are
commonly used to sign certificates.

### `x509.infoAccess`

* Type: {string|undefined}

A textual representation of the certificate's authority information access
extension, or `undefined` if the extension is absent. Throws if the extension
cannot be decoded or formatted.

This is a line feed separated list of access descriptions. Each line begins with
the access method and the kind of the access location, followed by a colon and
the value associated with the access location.

After the prefix denoting the access method and the kind of the access location,
the remainder of each line might be enclosed in quotes to indicate that the
value is a JSON string literal. For backward compatibility, Node.js only uses
JSON string literals within this property when necessary to avoid ambiguity.
Third-party code should be prepared to handle both possible entry formats.

### `x509.issuer`

* Type: {string}

The issuer identification included in this certificate.

Throws if the issuer name cannot be formatted.

### `x509.issuerCertificate`

* Type: {X509Certificate}

The issuer certificate or `undefined` if the issuer certificate is not
available.

### `x509.issuerName`

* Type: {Object}
  * `raw` {Buffer} The complete DER-encoded `Name`.
  * `rdns` {Array\<Object\[]>} The relative distinguished name sequence.
    * `oid` {string} The canonical dotted-decimal object identifier.
    * `value` {string} A UTF-8 representation of the attribute value. This
      property is omitted when the ASN.1 value type is not supported for text
      conversion.

The issuer distinguished name, also exposed as a formatted string by
[`x509.issuer`][]. The outer `rdns` array contains the relative distinguished
names in encoded order. Each inner array represents one relative distinguished
name and contains its attributes in encoded order. A valid empty name has an
empty `rdns` array.

`rdns` is a decoded view and does not include ASN.1 value types. Use `raw` for a
lossless representation of the complete name, including attribute values whose
`value` property is omitted from `rdns`.

Each access returns newly allocated objects, arrays, and a `Buffer`.
Modifying them does not affect the certificate or later accesses.

For example:

```js
console.log(x509.issuerName.rdns);
// [
//   [ { oid: '2.5.4.6', value: 'US' } ],
//   [ { oid: '2.5.4.10', value: 'Example CA' } ]
// ]
```

Accessing this property throws `ERR_CRYPTO_INVALID_X509_CERTIFICATE` if the
issuer name cannot be inspected.

### `x509.keyUsage`

* Type: {string\[]|undefined}

An array of extended key usage OIDs, or `undefined` if the extension is absent.
Throws if the extension cannot be decoded or an OID cannot be formatted.

### `x509.publicKey`

* Type: {KeyObject}

The public key {KeyObject} for this certificate.

### `x509.raw`

* Type: {Buffer}

A `Buffer` containing the DER encoding of this certificate.

Throws if the certificate cannot be encoded.

### `x509.serialNumber`

* Type: {string}

The serial number of this certificate.

Throws if the serial number cannot be formatted.

Serial numbers are assigned by certificate authorities and do not uniquely
identify certificates. Consider using [`x509.fingerprint256`][] as a unique
identifier instead.

### `x509.subject`

* Type: {string}

The complete subject of this certificate.

Throws if the subject name cannot be formatted.

### `x509.subjectAltName`

* Type: {string}

The subject alternative name specified for this certificate.

This is a comma-separated list of subject alternative names. Each entry begins
with a string identifying the kind of the subject alternative name followed by
a colon and the value associated with the entry.

Earlier versions of Node.js incorrectly assumed that it is safe to split this
property at the two-character sequence `', '` (see [CVE-2021-44532][]). However,
both malicious and legitimate certificates can contain subject alternative names
that include this sequence when represented as a string.

After the prefix denoting the type of the entry, the remainder of each entry
might be enclosed in quotes to indicate that the value is a JSON string literal.
For backward compatibility, Node.js only uses JSON string literals within this
property when necessary to avoid ambiguity. Third-party code should be prepared
to handle both possible entry formats.

### `x509.subjectName`

* Type: {Object}
  * `raw` {Buffer} The complete DER-encoded `Name`.
  * `rdns` {Array\<Object\[]>} The relative distinguished name sequence.
    * `oid` {string} The canonical dotted-decimal object identifier.
    * `value` {string} A UTF-8 representation of the attribute value. This
      property is omitted when the ASN.1 value type is not supported for text
      conversion.

The subject distinguished name, also exposed as a formatted string by
[`x509.subject`][]. The outer `rdns` array contains the relative distinguished
names in encoded order. Each inner array represents one relative distinguished
name and contains its attributes in encoded order. A valid empty name has an
empty `rdns` array.

`rdns` is a decoded view and does not include ASN.1 value types. Use `raw` for a
lossless representation of the complete name, including attribute values whose
`value` property is omitted from `rdns`.

Each access returns newly allocated objects, arrays, and a `Buffer`.
Modifying them does not affect the certificate or later accesses.

For example, attributes in the same inner array belong to one multi-valued
relative distinguished name:

```js
console.log(x509.subjectName.rdns);
// [
//   [ { oid: '2.5.4.6', value: 'US' } ],
//   [
//     { oid: '2.5.4.11', value: 'Security' },
//     { oid: '2.5.4.10', value: 'Example Corp' }
//   ],
//   [ { oid: '2.5.4.3', value: 'example.com' } ]
// ]
```

Accessing this property throws `ERR_CRYPTO_INVALID_X509_CERTIFICATE` if the
subject name cannot be inspected.

### `x509.tbs`

* Type: {Buffer}

Unlike [`x509.raw`][], which contains the whole certificate, this property
contains only the complete encoded `TBSCertificate`: the exact bytes covered
by the certificate's signature. They are copied from the certificate encoding,
not reconstructed from decoded fields.

Each access returns a new `Buffer`. Modifying it does not affect the certificate
or later accesses.

Accessing this property throws `ERR_CRYPTO_INVALID_X509_CERTIFICATE` if the
`TBSCertificate` cannot be inspected.

### `x509.toJSON()`

* Type: {string}

There is no standard JSON encoding for X509 certificates. The
`toJSON()` method returns a string containing the PEM encoded
certificate.

Throws if the certificate cannot be encoded.

### `x509.toLegacyObject()`

* Type: {Object}

Returns information about this certificate using the legacy
[certificate object][] encoding.

Throws if a required field conversion, Authority Information Access or Extended
Key Usage decoding, fingerprint calculation, or certificate encoding fails.
Optional public key fields may be omitted as described in the legacy encoding.

The TLS methods [`tlsSocket.getPeerCertificate()`][] and
[`tlsSocket.getCertificate()`][] use the legacy conversion behavior:
unconvertible AIA and EKU extensions are omitted, and invalid validity times
are returned as `'Bad time value'`.

### `x509.toString()`

* Type: {string}

Returns the PEM-encoded certificate.

Throws if the certificate cannot be encoded.

### `x509.validFrom`

* Type: {string}

The date/time from which this certificate is valid.

Throws if the time cannot be converted or formatted.

### `x509.validFromDate`

* Type: {Date}

The date/time from which this certificate is valid, encapsulated in a `Date` object.

Throws if the time cannot be converted.

### `x509.validTo`

* Type: {string}

The date/time until which this certificate is valid.

Throws if the time cannot be converted or formatted.

### `x509.validToDate`

* Type: {Date}

The date/time until which this certificate is valid, encapsulated in a `Date` object.

Throws if the time cannot be converted.

### `x509.signature`

* Type: {Object}
  * `algorithm` {Object} The certificate-level `signatureAlgorithm` paired with
    the `signatureValue`.
    * `oid` {string} The canonical dotted-decimal algorithm OID.
    * `parameters` {Buffer} The complete DER-encoded ASN.1 parameters. This
      property is omitted when the parameters are absent.
  * `value` {Buffer} The signature octets contained in the certificate's
    `signatureValue` BIT STRING.

`algorithm.oid` identifies the same certificate-level algorithm as
[`x509.signatureAlgorithmOid`][]. In addition to the algorithm identification
provided by that property and [`x509.signatureAlgorithm`][], this property
exposes the algorithm parameters and signature bytes.

The parameters are DER-encoded independently; the complete encoded
`AlgorithmIdentifier` and BIT STRING wrappers are not returned. Accessing this
property does not verify the signature.

Each access returns new outer and `algorithm` objects, with new `Buffer`s for
`value` and `parameters` when present. Modifying them does not affect the
certificate or later accesses.

For example, a certificate signed using RSA with SHA-256 can produce:

```js
console.log(x509.signature);
// {
//   algorithm: {
//     oid: '1.2.840.113549.1.1.11',
//     parameters: <Buffer 05 00>
//   },
//   value: <Buffer ...>
// }
```

Accessing this property throws `ERR_CRYPTO_INVALID_X509_CERTIFICATE` if the
signature cannot be inspected.

### `x509.signatureAlgorithm`

* Type: {string|undefined}

The algorithm used to sign the certificate or `undefined` if the signature algorithm is unknown by OpenSSL.

### `x509.signatureAlgorithmOid`

* Type: {string}

The OID of the algorithm used to sign the certificate.

Throws if the OID cannot be formatted.

### `x509.version`

* Type: {number}

The certificate version: `1` for X.509 v1, `2` for X.509 v2, or `3` for X.509
v3. A certificate with no encoded version field has version `1`.

### `x509.verify(publicKey)`

* `publicKey` {KeyObject} A public key.
* Returns: {boolean}

Verifies that this certificate was signed by the given public key.
Does not perform any other validation checks on the certificate.

Returns `true` for a valid signature and `false` for a verification failure or
an incompatible key type. A signature BIT STRING with invalid unused bits also
returns `false`. Throws for other errors reported separately from verification
failure.

---
Source: Node.js documentation, https://nodejs.org/api/crypto.html. Licence: MIT.
