# base64 --- Base16, Base32, Base64, Base85 Data Encodings: RFC 4648 Encodings

The `4648` encodings are suitable for encoding binary data so that it can be
safely sent by email, used as parts of URLs, or included as part of an HTTP
POST request.

**`b64encode(s, altchars=None, *, padded=True, wrapcol=0)`**

   Encode the `bytes-like object` *s* using Base64 and return the encoded
   `bytes`.

   Optional *altchars* must be a `bytes-like object` of length 2 which
   specifies an alternative alphabet for the `+` and `/` characters.
   This allows an application to e.g. generate URL or filesystem safe Base64
   strings.  The default is `None`, for which the standard Base64 alphabet is used.

   If *padded* is true (default), pad the encoded data with the '='
   character to a size multiple of 4.
   If *padded* is false, do not add the pad characters.

   If *wrapcol* is non-zero, insert a newline (`b'\n'`) character
   after at most every *wrapcol* characters.
   If *wrapcol* is zero (default), do not insert any newlines.

   Changed in version 3.15
      Added the *padded* and *wrapcol* parameters.

**`b64decode(s, altchars=None, validate=False, *, padded=True, canonical=False)`**

              b64decode(s, altchars=None, validate=True, *, ignorechars, padded=True, canonical=False)

   Decode the Base64 encoded `bytes-like object` or ASCII string
   *s* and return the decoded `bytes`.

   Optional *altchars* must be a `bytes-like object` or ASCII string
   of length 2 which specifies the alternative alphabet used instead of the
   `+` and `/` characters.

   If *padded* is true, the last group of 4 base 64 alphabet characters must
   be padded with the '=' character.
   If *padded* is false, padding is neither required nor recognized:
   the '=' character is not treated as padding but as a non-alphabet
   character, which means it is silently discarded when *validate* is false,
   or causes an `binascii.Error` when *validate* is true unless
   b'=' is included in *ignorechars*.

   A `binascii.Error` exception is raised
   if *s* is incorrectly padded.

   If *ignorechars* is specified, it should be a `bytes-like object`
   containing characters to ignore from the input when *validate* is true.
   If *ignorechars* contains the pad character `'='`,  the pad characters
   presented before the end of the encoded data and the excess pad characters
   will be ignored.
   The default value of *validate* is `True` if *ignorechars* is specified,
   `False` otherwise.

   If *validate* is false, characters that are neither
   in the normal base-64 alphabet nor (if *ignorechars* is not specified)
   the alternative alphabet are
   discarded prior to the padding check, but the `+` and `/` characters
   keep their meaning if they are not in *altchars* (they will be discarded
   in future Python versions).

   If *validate* is true, these non-alphabet characters in the input
   result in a `binascii.Error`.

   If *canonical* is true, non-zero padding bits are rejected.
   See `binascii.a2b_base64` for details.

   For more information about the strict base64 check, see `binascii.a2b_base64`

   Changed in version 3.15
      Added the *canonical*, *ignorechars*, and *padded* parameters.

   Deprecated since version 3.15
      Accepting the `+` and `/` characters with an alternative alphabet
      is now deprecated.

**`standard_b64encode(s)`**

   Encode `bytes-like object` *s* using the standard Base64 alphabet
   and return the encoded `bytes`.

**`standard_b64decode(s)`**

   Decode `bytes-like object` or ASCII string *s* using the standard
   Base64 alphabet and return the decoded `bytes`.

**`urlsafe_b64encode(s, *, padded=True)`**

   Encode `bytes-like object` *s* using the
   URL- and filesystem-safe alphabet, which
   substitutes `-` instead of `+ and ` instead of `/` in the
   standard Base64 alphabet, and return the encoded `bytes`.  The result
   can still contain `=` if *padded* is true (default).

   Changed in version 3.15
      Added the *padded* parameter.

**`urlsafe_b64decode(s, *, padded=False)`**

   Decode `bytes-like object` or ASCII string *s*
   using the URL- and filesystem-safe
   alphabet, which substitutes `-` instead of `+ and ` instead of
   `/` in the standard Base64 alphabet, and return the decoded
   `bytes`.

   Changed in version 3.15
      Added the *padded* parameter.
      Padding of input is no longer required by default.

   Deprecated since version 3.15
      Accepting the `+` and `/` characters is now deprecated.

**`b32encode(s, *, padded=True, wrapcol=0)`**

   Encode the `bytes-like object` *s* using Base32 and return the
   encoded `bytes`.

   If *padded* is true (default), pad the encoded data with the '='
   character to a size multiple of 8.
   If *padded* is false, do not add the pad characters.

   If *wrapcol* is non-zero, insert a newline (`b'\n'`) character
   after at most every *wrapcol* characters.
   If *wrapcol* is zero (default), do not add any newlines.

   Changed in version 3.15
      Added the *padded* and *wrapcol* parameters.

**`b32decode(s, casefold=False, map01=None, *, padded=True, ignorechars=b'', canonical=False)`**

   Decode the Base32 encoded `bytes-like object` or ASCII string *s* and
   return the decoded `bytes`.

   Optional *casefold* is a flag specifying
   whether a lowercase alphabet is acceptable as input.  For security purposes,
   the default is `False`.

   `4648` allows for optional mapping of the digit 0 (zero) to the letter O
   (oh), and for optional mapping of the digit 1 (one) to either the letter I (eye)
   or letter L (el).  The optional argument *map01* when not `None`, specifies
   which letter the digit 1 should be mapped to (when *map01* is not `None`, the
   digit 0 is always mapped to the letter O).  For security purposes the default is
   `None`, so that 0 and 1 are not allowed in the input.

   If *padded* is true, the last group of 8 base 32 alphabet characters must
   be padded with the '=' character.
   If *padded* is false, padding is neither required nor recognized:
   the '=' character is not treated as padding but as a non-alphabet
   character, which means it raises an `binascii.Error` unless
   b'=' is included in *ignorechars*.

   *ignorechars* should be a `bytes-like object` containing characters
   to ignore from the input.

   If *canonical* is true, non-zero padding bits are rejected.
   See `binascii.a2b_base32` for details.

   A `binascii.Error` is raised if *s* is
   incorrectly padded or if there are non-alphabet characters present in the
   input.

   Changed in version 3.15
      Added the *canonical*, *ignorechars*, and *padded* parameters.

**`b32hexencode(s, *, padded=True, wrapcol=0)`**

   Similar to `b32encode` but uses the Extended Hex Alphabet, as defined in
   `4648`.

   New in version 3.10

   Changed in version 3.15
      Added the *padded* and *wrapcol* parameters.

**`b32hexdecode(s, casefold=False, *, padded=True, ignorechars=b'', canonical=False)`**

   Similar to `b32decode` but uses the Extended Hex Alphabet, as defined in
   `4648`.

   This version does not allow the digit 0 (zero) to the letter O (oh) and digit
   1 (one) to either the letter I (eye) or letter L (el) mappings, all these
   characters are included in the Extended Hex Alphabet and are not
   interchangeable.

   New in version 3.10

   Changed in version 3.15
      Added the *canonical*, *ignorechars*, and *padded* parameters.

**`b16encode(s, *, wrapcol=0)`**

   Encode the `bytes-like object` *s* using Base16 and return the
   encoded `bytes`.

   If *wrapcol* is non-zero, insert a newline (`b'\n'`) character
   after at most every *wrapcol* characters.
   If *wrapcol* is zero (default), do not add any newlines.

   Changed in version 3.15
      Added the *wrapcol* parameter.

**`b16decode(s, casefold=False, *, ignorechars=b'')`**

   Decode the Base16 encoded `bytes-like object` or ASCII string *s* and
   return the decoded `bytes`.

   Optional *casefold* is a flag specifying whether a
   lowercase alphabet is acceptable as input.  For security purposes, the default
   is `False`.

   *ignorechars* should be a `bytes-like object` containing characters
   to ignore from the input.

   A `binascii.Error` is raised if *s* is
   incorrectly padded or if there are non-alphabet characters present in the
   input.

   Changed in version 3.15
      Added the *ignorechars* parameter.

---
Source: Python documentation, https://docs.python.org/3/library/base64.html. Licence: PSF License 2, examples 0BSD.
