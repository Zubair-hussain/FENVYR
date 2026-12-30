# codecs --- Codec registry and base classes: encodings --- Encodings package

**`encodings`**

This module implements the following functions:

**`normalize_encoding(encoding)`**

   Normalize encoding name *encoding*.

   Normalization works as follows: all non-alphanumeric characters except the
   dot used for Python package names are collapsed and replaced with a single
   underscore, leading and trailing underscores are removed.
   For example, `'  -;#'` becomes `'_'`.

   Note that *encoding* should be ASCII only.

**Note:**
   The following functions should not be used directly, except for testing
   purposes; `codecs.lookup` should be used instead.

**`search_function(encoding)`**

   Search for the codec module corresponding to the given encoding name
   *encoding*.

   This function first normalizes the *encoding* using
   `normalize_encoding`, then looks for a corresponding alias.
   It attempts to import a codec module from the encodings package using either
   the alias or the normalized name. If the module is found and defines a valid
   `getregentry()` function that returns a `codecs.CodecInfo` object,
   the codec is cached and returned.

   If the codec module defines a `getaliases()` function any returned aliases
   are registered for future use.

**`win32_code_page_search_function(encoding)`**

   Search for a Windows code page encoding *encoding* of the form `cpXXXX`.

   If the code page is valid and supported, return a `codecs.CodecInfo`
   object for it.

   New in version 3.14

This module implements the following exception:

**`CodecRegistryError`**

   Raised when a codec is invalid or incompatible.

---
Source: Python documentation, https://docs.python.org/3/library/codecs.html. Licence: PSF License 2, examples 0BSD.
