# math --- Mathematical functions: Floating point manipulation functions

**`copysign(x, y)`**

   Return a float with the magnitude (absolute value) of *x* but the sign of
   *y*.  On platforms that support signed zeros, `copysign(1.0, -0.0)`
   returns *-1.0*.

**`frexp(x)`**

   Return the mantissa and exponent of *x* as the pair `(m, e)`.
   If *x* is a finite nonzero number, then *m* is a float with
   `0.5 <= abs(m) < 1.0` and an integer *e* is such that
   `x == m * 2**e` exactly.  Else, return `(x, 0)`.
   This is used to "pick apart" the internal representation of
   a float in a portable way.

   Note that `frexp` has a different call/return pattern
   than its C equivalents: it takes a single argument and return a pair of
   values, rather than returning its second return value through an 'output
   parameter' (there is no such thing in Python).

**`isclose(a, b, *, rel_tol=1e-09, abs_tol=0.0)`**

   Return `True` if the values *a* and *b* are close to each other and
   `False` otherwise.

   Whether or not two values are considered close is determined according to
   given absolute and relative tolerances.  If no errors occur, the result will
   be: `abs(a-b) <= max(rel_tol * max(abs(a), abs(b)), abs_tol)`.

   *rel_tol* is the relative tolerance -- it is the maximum allowed difference
   between *a* and *b*, relative to the larger absolute value of *a* or *b*.
   For example, to set a tolerance of 5%, pass `rel_tol=0.05`.  The default
   tolerance is `1e-09`, which assures that the two values are the same
   within about 9 decimal digits.  *rel_tol* must be nonnegative and less
   than `1.0`.

   *abs_tol* is the absolute tolerance; it defaults to `0.0` and it must be
   nonnegative.  When comparing `x` to `0.0`, `isclose(x, 0)` is computed
   as `abs(x) <= rel_tol  * abs(x)`, which is `False` for any nonzero `x` and
   *rel_tol* less than `1.0`.  So add an appropriate positive *abs_tol* argument
   to the call.

   The IEEE 754 special values of `NaN`, `inf`, and `-inf` will be
   handled according to IEEE rules.  Specifically, `NaN` is not considered
   close to any other value, including `NaN`.  `inf` and `-inf` are only
   considered close to themselves.

   New in version 3.5

   **See also:**

      `485` -- A function for testing approximate equality

**`isfinite(x)`**

   Return `True` if *x* is neither an infinity nor a NaN, and
   `False` otherwise.  (Note that `0.0` *is* considered finite.)

   New in version 3.2

**`isnormal(x)`**

   Return `True` if *x* is a normal number, that is a finite
   nonzero number that is not a subnormal (see `issubnormal`).
   Return `False` otherwise.

   New in version 3.15

**`issubnormal(x)`**

   Return `True` if *x* is a subnormal number, that is a finite
   nonzero number with a magnitude smaller than `sys.float_info.min`.
   Return `False` otherwise.

   New in version 3.15

**`isinf(x)`**

   Return `True` if *x* is a positive or negative infinity, and
   `False` otherwise.

**`isnan(x)`**

   Return `True` if *x* is a NaN (not a number), and `False` otherwise.

**`ldexp(x, i)`**

   Return `x * (2**i)`.  This is essentially the inverse of function
   `frexp`.

**`nextafter(x, y, steps=1)`**

   Return the floating-point value *steps* steps after *x* towards *y*.

   If *x* is equal to *y*, return *y*, unless *steps* is zero.

   Examples:

   * `math.nextafter(x, math.inf)` goes up: towards positive infinity.
   * `math.nextafter(x, -math.inf)` goes down: towards minus infinity.
   * `math.nextafter(x, 0.0)` goes towards zero.
   * `math.nextafter(x, math.copysign(math.inf, x))` goes away from zero.

   See also `math.ulp`.

   New in version 3.9

   Changed in version 3.12
      Added the *steps* argument.

**`signbit(x)`**

   Return `True` if the sign of *x* is negative and `False` otherwise.

   This is useful to detect the sign bit of zeroes, infinities and NaNs.

   New in version 3.15

**`ulp(x)`**

   Return the value of the least significant bit of the float *x*:

   * If *x* is a NaN (not a number), return *x*.
   * If *x* is negative, return `ulp(-x)`.
   * If *x* is a positive infinity, return *x*.
   * If *x* is equal to zero, return the smallest positive
     *denormalized* representable float (smaller than the minimum positive
     *normalized* float, `sys.float_info.min`).
   * If *x* is equal to the largest positive representable float,
     return the value of the least significant bit of *x*, such that the first
     float smaller than *x* is `x - ulp(x)`.
   * Otherwise (*x* is a positive finite number), return the value of the least
     significant bit of *x*, such that the first float bigger than *x*
     is `x + ulp(x)`.

   ULP stands for "Unit in the Last Place".

   See also `math.nextafter` and `sys.float_info.epsilon`.

   New in version 3.9

---
Source: Python documentation, https://docs.python.org/3/library/math.html. Licence: PSF License 2, examples 0BSD.
