# base64 --- Base16, Base32, Base64, Base85 Data Encodings

**`base64`**

              Base85 and Ascii85

**Source code:** `Lib/base64.py`

--------------

This module provides functions for encoding binary data to printable
ASCII characters and decoding such encodings back to binary data.
This includes the `encodings specified in`
`4648` (Base64, Base32 and Base16), the `Base85 encoding` specified in [PDF 2.0](https://pdfa.org/resource/iso-32000-2/), and non-standard variants
of Base85 used elsewhere.

There are two interfaces provided by this module.  The modern interface
supports encoding `bytes-like objects` to ASCII
`bytes`, and decoding `bytes-like objects` or
strings containing ASCII to `bytes`.  Both base-64 alphabets
defined in `4648` (normal, and URL- and filesystem-safe) are supported.

The `legacy interface` does not support decoding from strings, but it does
provide functions for encoding and decoding to and from `file objects`.  It only supports the Base64 standard alphabet, and it adds
newlines every 76 characters as per `2045`.  Note that if you are looking
for `2045` support you probably want to be looking at the `email`
package instead.

Changed in version 3.3
   ASCII-only Unicode strings are now accepted by the decoding functions of
   the modern interface.

Changed in version 3.4
   Any `bytes-like objects` are now accepted by all
   encoding and decoding functions in this module.  Ascii85/Base85 support added.

---
Source: Python documentation, https://docs.python.org/3/library/base64.html. Licence: PSF License 2, examples 0BSD.
