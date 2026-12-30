# hashlib --- Secure hashes and message digests: Attributes

Hashlib provides the following constant module attributes:

**`algorithms_guaranteed`**

   A set containing the names of the hash algorithms guaranteed to be supported
   by this module on all platforms.  Note that 'md5' is in this list despite
   some upstream vendors offering an odd "FIPS compliant" Python build that
   excludes it.

   New in version 3.2

**`algorithms_available`**

   A set containing the names of the hash algorithms that are available in the
   running Python interpreter.  These names will be recognized when passed to
   `new`.  `algorithms_guaranteed` will always be a subset.  The
   same algorithm may appear multiple times in this set under different names
   (thanks to OpenSSL).

   New in version 3.2

---
Source: Python documentation, https://docs.python.org/3/library/hashlib.html. Licence: PSF License 2, examples 0BSD.
