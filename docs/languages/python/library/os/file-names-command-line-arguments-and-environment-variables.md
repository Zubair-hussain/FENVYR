# os --- Miscellaneous operating system interfaces: File Names, Command Line Arguments, and Environment Variables

In Python, file names, command line arguments, and environment variables are
represented using the string type. On some systems, decoding these strings to
and from bytes is necessary before passing them to the operating system. Python
uses the `filesystem encoding and error handler` to perform this
conversion (see `sys.getfilesystemencoding`).

The `filesystem encoding and error handler` are configured at Python
startup by the `PyConfig_Read` function: see
`PyConfig.filesystem_encoding` and
`PyConfig.filesystem_errors` members of `PyConfig`.

Changed in version 3.1
   On some systems, conversion using the file system encoding may fail. In this
   case, Python uses the `surrogateescape encoding error handler`, which means that undecodable bytes are replaced by a
   Unicode character U+DC\ *xx* on decoding, and these are again
   translated to the original byte on encoding.

The `file system encoding` must
guarantee to successfully decode all bytes below 128. If the file system
encoding fails to provide this guarantee, API functions can raise
`UnicodeError`.

See also the `locale encoding`.

---
Source: Python documentation, https://docs.python.org/3/library/os.html. Licence: PSF License 2, examples 0BSD.
