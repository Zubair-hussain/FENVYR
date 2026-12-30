# random --- Generate pseudo-random numbers: Bookkeeping functions

**`seed(a=None, version=2)`**

   Initialize the random number generator.

   If *a* is omitted or `None`, the current system time is used.  If
   randomness sources are provided by the operating system, they are used
   instead of the system time (see the `os.urandom` function for details
   on availability).

   If *a* is an int, its absolute value is used directly.

   With version 2 (the default), a `str`, `bytes`, or `bytearray`
   object gets converted to an `int` and all of its bits are used.

   With version 1 (provided for reproducing random sequences from older versions
   of Python), the algorithm for `str` and `bytes` generates a
   narrower range of seeds.

   Changed in version 3.2
      Moved to the version 2 scheme which uses all of the bits in a string seed.

   Changed in version 3.11
      The *seed* must be one of the following types:
      `None`, `int`, `float`, `str`,
      `bytes`, or `bytearray`.

**`getstate()`**

   Return an object capturing the current internal state of the generator.  This
   object can be passed to `setstate` to restore the state.

**`setstate(state)`**

   *state* should have been obtained from a previous call to `getstate`, and
   `setstate` restores the internal state of the generator to what it was at
   the time `getstate` was called.

---
Source: Python documentation, https://docs.python.org/3/library/random.html. Licence: PSF License 2, examples 0BSD.
