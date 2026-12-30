# math --- Mathematical functions: Special functions

**`erf(x)`**

   Return the [error function](https://en.wikipedia.org/wiki/Error_function) at
   *x*.

   The `erf` function can be used to compute traditional statistical
   functions such as the [cumulative standard normal distribution](https://en.wikipedia.org/wiki/Cumulative_distribution_function):

```python
def phi(x):
    'Cumulative distribution function for the standard normal distribution'
    return (1.0 + erf(x / sqrt(2.0))) / 2.0
```

   New in version 3.2

**`erfc(x)`**

   Return the complementary error function at *x*.  The [complementary error
   function](https://en.wikipedia.org/wiki/Error_function) is defined as
   `1.0 - erf(x)`.  It is used for large values of *x* where a subtraction
   from one would cause a [loss of significance](https://en.wikipedia.org/wiki/Loss_of_significance)\.

   New in version 3.2

**`gamma(x)`**

   Return the [Gamma function](https://en.wikipedia.org/wiki/Gamma_function) at
   *x*.

   New in version 3.2

**`lgamma(x)`**

   Return the natural logarithm of the absolute value of the Gamma
   function at *x*.

   New in version 3.2

---
Source: Python documentation, https://docs.python.org/3/library/math.html. Licence: PSF License 2, examples 0BSD.
