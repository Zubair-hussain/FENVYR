# cmath --- Mathematical functions for complex numbers: Conversions to and from polar coordinates

A Python complex number `z` is stored internally using *rectangular*
or *Cartesian* coordinates.  It is completely determined by its *real
part* `z.real` and its *imaginary part* `z.imag`.

*Polar coordinates* give an alternative way to represent a complex
number.  In polar coordinates, a complex number *z* is defined by the
modulus *r* and the phase angle *phi*. The modulus *r* is the distance
from *z* to the origin, while the phase *phi* is the counterclockwise
angle, measured in radians, from the positive x-axis to the line
segment that joins the origin to *z*.

The following functions can be used to convert from the native
rectangular coordinates to polar coordinates and back.

**`phase(z)`**

   Return the phase of *z* (also known as the *argument* of *z*), as a float.
   `phase(z)` is equivalent to `math.atan2(z.imag, z.real)`.  The result
   lies in the range [-\ *π*, *π*], and the branch cut for this operation lies
   along the negative real axis.  The sign of the result is the same as the
   sign of `z.imag`, even when `z.imag` is zero:

```python
>>> phase(-1+0j)
3.141592653589793
>>> phase(-1-0j)
-3.141592653589793
```

**Note:**

   The modulus (absolute value) of a complex number *z* can be
   computed using the built-in `abs` function.  There is no
   separate `cmath` module function for this operation.

**`polar(z)`**

   Return the representation of *z* in polar coordinates.  Returns a
   pair `(r, phi)` where *r* is the modulus of *z* and *phi* is the
   phase of *z*.  `polar(z)` is equivalent to ``(abs(z),
   phase(z))``.

**`rect(r, phi)`**

   Return the complex number *z* with polar coordinates *r* and *phi*.
   Equivalent to `complex(r * math.cos(phi), r * math.sin(phi))`.

---
Source: Python documentation, https://docs.python.org/3/library/cmath.html. Licence: PSF License 2, examples 0BSD.
