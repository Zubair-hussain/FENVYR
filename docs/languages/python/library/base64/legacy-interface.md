# base64 --- Base16, Base32, Base64, Base85 Data Encodings: Legacy Interface

**`decode(input, output)`**

   Decode the contents of the binary *input* file and write the resulting binary
   data to the *output* file. *input* and *output* must be `file objects`. *input* will be read until `input.readline()` returns an
   empty bytes object.

**`decodebytes(s)`**

   Decode the `bytes-like object` *s*, which must contain one or more
   lines of base64 encoded data, and return the decoded `bytes`.

   New in version 3.1

**`encode(input, output)`**

   Encode the contents of the binary *input* file and write the resulting base64
   encoded data to the *output* file. *input* and *output* must be `file
   objects`. *input* will be read until `input.read()` returns
   an empty bytes object. `encode` inserts a newline character (`b'\n'`)
   after every 76 bytes of the output, as well as ensuring that the output
   always ends with a newline, as per `2045` (MIME).

**`encodebytes(s)`**

   Encode the `bytes-like object` *s*, which can contain arbitrary binary
   data, and return `bytes` containing the base64-encoded data, with newlines
   (`b'\n'`) inserted after every 76 bytes of output, and ensuring that
   there is a trailing newline, as per `2045` (MIME).

   New in version 3.1

An example usage of the module:

   >>> import base64
   >>> encoded = base64.b64encode(b'data to be encoded')
   >>> encoded
   b'ZGF0YSB0byBiZSBlbmNvZGVk'
   >>> data = base64.b64decode(encoded)
   >>> data
   b'data to be encoded'

---
Source: Python documentation, https://docs.python.org/3/library/base64.html. Licence: PSF License 2, examples 0BSD.
