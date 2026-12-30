# Subprocesses: Constants

**`asyncio.subprocess.PIPE`**

   :module:

   Can be passed to the *stdin*, *stdout* or *stderr* parameters.

   If *PIPE* is passed to *stdin* argument, the
   `Process.stdin` attribute
   will point to a `asyncio.StreamWriter` instance.

   If *PIPE* is passed to *stdout* or *stderr* arguments, the
   `Process.stdout` and
   `Process.stderr`
   attributes will point to `asyncio.StreamReader` instances.

**`asyncio.subprocess.STDOUT`**

   :module:

   Special value that can be used as the *stderr* argument and indicates
   that standard error should be redirected into standard output.

**`asyncio.subprocess.DEVNULL`**

   :module:

   Special value that can be used as the *stdin*, *stdout* or *stderr* argument
   to process creation functions.  It indicates that the special file
   `os.devnull` will be used for the corresponding subprocess stream.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-subprocess.html. Licence: PSF License 2, examples 0BSD.
