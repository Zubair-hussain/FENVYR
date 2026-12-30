# hashlib --- Secure hashes and message digests: Hash algorithms

There is one constructor method named for each type of `hash`.  All return
a hash object with the same simple interface. For example: use `sha256`
to create a SHA-256 hash object. You can now feed this object with
`bytes-like objects` (normally `bytes`) using
the `update` method.  At any point you can ask it for the
`digest` of the concatenation of the data fed to it so far using the
`digest()` or `hexdigest()` methods.

To allow multithreading, the Python `GIL` is released while computing a
hash supplied more than 2047 bytes of data at once in its constructor or
`.update` method.

Constructors for hash algorithms that are always present in this module are
`md5`, `sha1`, `sha224`, `sha256`, `sha384`,
`sha512`, `sha3_224`, `sha3_256`, `sha3_384`,
`sha3_512`, `shake_128`, `shake_256`, `blake2b`, and
`blake2s`.  These correspond to `algorithms_guaranteed`.

Any of these may nonetheless be missing or blocked in unusual environments,
such as a rare "FIPS compliant" build of Python or when OpenSSL's "FIPS mode"
is configured to exclude some algorithms from its default provider.  Calling
the constructor of an algorithm that is unavailable raises `ValueError`.

Additional algorithms may also be available if your Python distribution's
`hashlib` was linked against a build of OpenSSL that provides others.
Others *are not guaranteed available* on all installations and will only be
accessible by name via `new`.  See `algorithms_available`.

**Warning:**

   Some algorithms have known hash collision weaknesses (including MD5 and
   SHA1). Refer to Attacks on cryptographic hash algorithms and the
   hashlib-seealso section at the end of this document.

New in version 3.6
   SHA3 (Keccak) and SHAKE constructors `sha3_224`, `sha3_256`,
   `sha3_384`, `sha3_512`, `shake_128`, `shake_256`
   were added.
   `blake2b` and `blake2s` were added.

Changed in version 3.9
   All hashlib constructors take a keyword-only argument *usedforsecurity*
   with default value `True`. A false value allows the use of insecure and
   blocked hashing algorithms in restricted environments. `False` indicates
   that the hashing algorithm is not used in a security context, e.g. as a
   non-cryptographic one-way compression function.

Changed in version 3.9
   Hashlib now uses SHA3 and SHAKE from OpenSSL if it provides it.

Changed in version 3.12
   For any of the MD5, SHA1, SHA2, or SHA3 algorithms that the linked
   OpenSSL does not provide we fall back to a verified implementation from
   the HACL\* project.

   The undocumented `string` keyword parameter in `_hashlib.new`
   and hash-named constructors such as `_md5.md5` is deprecated.
   Prefer passing the initial data as a positional argument for maximum
   backwards compatibility.

---
Source: Python documentation, https://docs.python.org/3/library/hashlib.html. Licence: PSF License 2, examples 0BSD.
