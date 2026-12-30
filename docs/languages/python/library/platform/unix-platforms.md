# platform ---  Access to underlying platform's identifying data: Unix platforms

**`libc_ver(executable=sys.executable, lib='', version='', chunksize=16384)`**

   Tries to determine the libc version against which the file executable (defaults
   to the Python interpreter) is linked.  Returns a tuple of strings ``(lib,
   version)`` which default to the given parameters in case the lookup fails.

   Note that this function has intimate knowledge of how different libc versions
   add symbols to the executable is probably only usable for executables compiled
   using `gcc`.

   The file is read and scanned in chunks of *chunksize* bytes.

---
Source: Python documentation, https://docs.python.org/3/library/platform.html. Licence: PSF License 2, examples 0BSD.
