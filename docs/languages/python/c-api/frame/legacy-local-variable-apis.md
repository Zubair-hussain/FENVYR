# Frame objects: Legacy local variable APIs

These APIs are `soft deprecated`. As of Python 3.13, they do nothing.
They exist solely for backwards compatibility.

**`void PyFrame_LocalsToFast(PyFrameObject *f, int clear)`**

   Prior to Python 3.13, this function would copy the `frame.f_locals`
   attribute of *f* to the internal "fast" array of local variables, allowing
   changes in frame objects to be visible to the interpreter. If *clear* was
   true, this function would process variables that were unset in the locals
   dictionary.

      This function now does nothing.

**`void PyFrame_FastToLocals(PyFrameObject *f)`**

   Prior to Python 3.13, this function would copy the internal "fast" array
   of local variables (which is used by the interpreter) to the
   `frame.f_locals` attribute of *f*, allowing changes in local
   variables to be visible to frame objects.

      This function now does nothing.

**`int PyFrame_FastToLocalsWithError(PyFrameObject *f)`**

   Prior to Python 3.13, this function was similar to
   `PyFrame_FastToLocals`, but would return `0` on success, and
   `-1` with an exception set on failure.

      This function now does nothing.

**See also:**
   `667`

---
Source: Python documentation, https://docs.python.org/3/c-api/frame.html. Licence: PSF License 2, examples 0BSD.
