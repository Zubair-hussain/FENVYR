# hashlib --- Secure hashes and message digests: SHAKE variable length digests

**`shake_128([, data], *, usedforsecurity=True)`**

**`shake_256([, data], *, usedforsecurity=True)`**

The `shake_128` and `shake_256` algorithms provide variable
length digests with length_in_bits//2 up to 128 or 256 bits of security.
As such, their digest methods require a length. Maximum length is not limited
by the SHAKE algorithm.

**`shake.digest(length)`**

   Return the digest of the data passed to the `hash.update` method so far.
   This is a bytes object of size *length* which may contain bytes in
   the whole range from 0 to 255.

**`shake.hexdigest(length)`**

   Like `digest` except the digest is returned as a string object of
   double length, containing only hexadecimal digits.  This may be used to
   exchange the value in email or other non-binary environments.

Example use:

   >>> h = hashlib.shake_256(b'Nobody inspects the spammish repetition')
   >>> h.hexdigest(20)
   '44709d6fcb83d92a76dcb0b668c98e1b1d3dafe7'

---
Source: Python documentation, https://docs.python.org/3/library/hashlib.html. Licence: PSF License 2, examples 0BSD.
