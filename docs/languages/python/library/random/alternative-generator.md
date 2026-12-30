# random --- Generate pseudo-random numbers: Alternative Generator

**`Random([seed])`**

   Class that implements the default pseudo-random number generator used by the
   `random` module.

   Changed in version 3.11
      Formerly the *seed* could be any hashable object.  Now it is limited to:
      `None`, `int`, `float`, `str`,
      `bytes`, or `bytearray`.

   Subclasses of `Random` should override the following methods if they
   wish to make use of a different basic generator:

   **`Random.seed(a=None, version=2)`**

      Override this method in subclasses to customise the `random.seed`
      behaviour of `Random` instances.

   **`Random.getstate()`**

      Override this method in subclasses to customise the `random.getstate`
      behaviour of `Random` instances.

   **`Random.setstate(state)`**

      Override this method in subclasses to customise the `random.setstate`
      behaviour of `Random` instances.

   **`Random.random()`**

      Override this method in subclasses to customise the `random.random`
      behaviour of `Random` instances.

   Optionally, a custom generator subclass can also supply the following method:

   **`Random.getrandbits(k)`**

      Override this method in subclasses to customise the
      `random.getrandbits` behaviour of `Random` instances.

   **`Random.randbytes(n)`**

      Override this method in subclasses to customise the
      `random.randbytes` behaviour of `Random` instances.

**`SystemRandom([seed])`**

   Class that uses the `os.urandom` function for generating random numbers
   from sources provided by the operating system. Not available on all systems.
   Does not rely on software state, and sequences are not reproducible. Accordingly,
   the `seed` method has no effect and is ignored.
   The `getstate` and `setstate` methods raise
   `NotImplementedError` if called.

---
Source: Python documentation, https://docs.python.org/3/library/random.html. Licence: PSF License 2, examples 0BSD.
