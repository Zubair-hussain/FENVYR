# random --- Generate pseudo-random numbers: Functions for integers

**`randrange(stop)`**

              randrange(start, stop[, step])

   Return a randomly selected element from `range(start, stop, step)`.

   This is roughly equivalent to `choice(range(start, stop, step))` but
   supports arbitrarily large ranges and is optimized for common cases.

   The positional argument pattern matches the `range` function.

   Keyword arguments should not be used because they can be interpreted
   in unexpected ways. For example `randrange(start=100)` is interpreted
   as `randrange(0, 100, 1)`.

   Changed in version 3.2
      `randrange` is more sophisticated about producing equally distributed
      values.  Formerly it used a style like `int(random()*n)` which could produce
      slightly uneven distributions.

   Changed in version 3.12
      Automatic conversion of non-integer types is no longer supported.
      Calls such as `randrange(10.0)` and `randrange(Fraction(10, 1))`
      now raise a `TypeError`.

**`randint(a, b)`**

   Return a random integer *N* such that `a <= N <= b`.  Alias for
   `randrange(a, b+1)`.

**`getrandbits(k)`**

   Returns a non-negative Python integer with *k* random bits. This method
   is supplied with the Mersenne Twister generator and some other generators
   may also provide it as an optional part of the API. When available,
   `getrandbits` enables `randrange` to handle arbitrarily large
   ranges.

   Changed in version 3.9
      This method now accepts zero for *k*.

---
Source: Python documentation, https://docs.python.org/3/library/random.html. Licence: PSF License 2, examples 0BSD.
