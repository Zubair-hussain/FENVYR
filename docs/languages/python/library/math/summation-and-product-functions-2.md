# math --- Mathematical functions: Summation and product functions

**`dist(p, q)`**

   Return the Euclidean distance between two points *p* and *q*, each
   given as a sequence (or iterable) of coordinates.  The two points
   must have the same dimension.

   Roughly equivalent to:

```python
sqrt(sum((px - qx) ** 2.0 for px, qx in zip(p, q, strict=True)))
```

   New in version 3.8

**`fsum(iterable)`**

   Return an accurate floating-point sum of values in the iterable.  Avoids
   loss of precision by tracking multiple intermediate partial sums.

   The algorithm's accuracy depends on IEEE-754 arithmetic guarantees and the
   typical case where the rounding mode is half-even.  On some non-Windows
   builds, the underlying C library uses extended precision addition and may
   occasionally double-round an intermediate sum causing it to be off in its
   least significant bit.

   For further discussion and two alternative approaches, see the [ASPN cookbook
   recipes for accurate floating-point summation](https://code.activestate.com/recipes/393090-binary-floating-point-summation-accurate-to-full-p/)\.

**`hypot(*coordinates)`**

   Return the Euclidean norm, `sqrt(sum(x**2 for x in coordinates))`.
   This is the length of the vector from the origin to the point
   given by the coordinates.

   For a two dimensional point `(x, y)`, this is equivalent to computing
   the hypotenuse of a right triangle using the Pythagorean theorem,
   `sqrt(x*x + y*y)`.

   Changed in version 3.8
      Added support for n-dimensional points. Formerly, only the two
      dimensional case was supported.

   Changed in version 3.10
      Improved the algorithm's accuracy so that the maximum error is
      under 1 ulp (unit in the last place).  More typically, the result
      is almost always correctly rounded to within 1/2 ulp.

**`prod(iterable, *, start=1)`**

   Calculate the product of all the elements in the input *iterable*.
   The default *start* value for the product is `1`.

   When the iterable is empty, return the start value.  This function is
   intended specifically for use with numeric values and may reject
   non-numeric types.

   New in version 3.8

**`sumprod(p, q)`**

   Return the sum of products of values from two iterables *p* and *q*.

   Raises `ValueError` if the inputs do not have the same length.

   Roughly equivalent to:

```python
sum(map(operator.mul, p, q, strict=True))
```

   For float and mixed int/float inputs, the intermediate products
   and sums are computed with extended precision.

   New in version 3.12

---
Source: Python documentation, https://docs.python.org/3/library/math.html. Licence: PSF License 2, examples 0BSD.
