# hashlib --- Secure hashes and message digests: Hash Objects

The following values are provided as constant attributes of the hash objects
returned by the constructors:

**`hash.digest_size`**

   The size of the resulting hash in bytes.

**`hash.block_size`**

   The internal block size of the hash algorithm in bytes.

A hash object has the following attributes:

**`hash.name`**

   The canonical name of this hash, always lowercase and always suitable as a
   parameter to `new` to create another hash of this type.

   Changed in version 3.4
      The name attribute has been present in CPython since its inception, but
      until Python 3.4 was not formally specified, so may not exist on some
      platforms.

A hash object has the following methods:

**`hash.update(data)`**

   Update the hash object with the `bytes-like object`.
   Repeated calls are equivalent to a single call with the
   concatenation of all the arguments: `m.update(a); m.update(b)` is
   equivalent to `m.update(a+b)`.

**`hash.digest()`**

   Return the digest of the data passed to the `update` method so far.
   This is a bytes object of size `digest_size` which may contain bytes in
   the whole range from 0 to 255.

**`hash.hexdigest()`**

   Like `digest` except the digest is returned as a string object of
   double length, containing only hexadecimal digits.  This may be used to
   exchange the value safely in email or other non-binary environments.

**`hash.copy()`**

   Return a copy ("clone") of the hash object.  This can be used to efficiently
   compute the digests of data sharing a common initial substring.

---
Source: Python documentation, https://docs.python.org/3/library/hashlib.html. Licence: PSF License 2, examples 0BSD.
