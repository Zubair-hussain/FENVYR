# math --- Mathematical functions: Number-theoretic functions

For backward compatibility, the `math` module provides also aliases of
the following functions from the `math.integer` module:

   * - .. function:: comb(n, k)

       `comb(n, k)`
     - Number of ways to choose *k* items from *n* items without repetition
       and without order

   * - .. function:: factorial(n)

       `factorial(n)`
     - *n* factorial

   * - .. function:: gcd(*integers)

       `gcd(*integers)`
     - Greatest common divisor of the integer arguments

   * - .. function:: isqrt(n)

       `isqrt(n)`
     - Integer square root of a nonnegative integer *n*

   * - .. function:: lcm(*integers)

       `lcm(*integers)`
     - Least common multiple of the integer arguments

   * - .. function:: perm(n, k)

       `perm(n, k)`
     - Number of ways to choose *k* items from *n* items without repetition
       and with order

New in version 3.5
   The `gcd` function.

New in version 3.8
   The `comb`, `perm` and `isqrt` functions.

New in version 3.9
   The `lcm` function.

Changed in version 3.9
   Added support for an arbitrary number of arguments in the `gcd`
   function.
   Formerly, only two arguments were supported.

Changed in version 3.10
   Floats with integral values (like `5.0`) are no longer accepted in the
   `factorial` function.

   Use the `math.integer` functions instead of these aliases.

---
Source: Python documentation, https://docs.python.org/3/library/math.html. Licence: PSF License 2, examples 0BSD.
