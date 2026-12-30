# math --- Mathematical functions: **Floating point manipulation functions**

`copysign(x, y)`                     Magnitude (absolute value) of *x* with the sign of *y*
`frexp(x)`                              Mantissa and exponent of *x*
`isclose(a, b, rel_tol, abs_tol)`     Check if the values *a* and *b* are close to each other
`isfinite(x)`                        Check if *x* is neither an infinity nor a NaN
`isnormal(x)`                        Check if *x* is a normal number
`issubnormal(x)`                  Check if *x* is a subnormal number
`isinf(x)`                              Check if *x* is a positive or negative infinity
`isnan(x)`                              Check if *x* is a NaN  (not a number)
`ldexp(x, i)`                           `x * (2**i)`, inverse of function `frexp`
`nextafter(x, y, steps)`            Floating-point value *steps* steps after *x* towards *y*
`signbit(x)`                          Check if *x* is a negative number
`ulp(x)`                                  Value of the least significant bit of *x*

---
Source: Python documentation, https://docs.python.org/3/library/math.html. Licence: PSF License 2, examples 0BSD.
