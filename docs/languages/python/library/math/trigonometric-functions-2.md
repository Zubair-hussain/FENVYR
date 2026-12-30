# math --- Mathematical functions: Trigonometric functions

**`acos(x)`**

   Return the arc cosine of *x*, in radians. The result is between `0` and
   `pi`.

**`acospi(x)`**

   Return the arc cosine of *x*, in half-turns. The result is between `0` and
   `1`.

   New in version 3.16

**`asin(x)`**

   Return the arc sine of *x*, in radians. The result is between `-pi/2` and
   `pi/2`.

**`asinpi(x)`**

   Return the arc sine of *x*, in half-turns. The result is between `-0.5` and
   `0.5`.

   New in version 3.16

**`atan(x)`**

   Return the arc tangent of *x*, in radians. The result is between `-pi/2` and
   `pi/2`.

**`atanpi(x)`**

   Return the arc tangent of *x*, in half-turns. The result is between `-0.5` and
   `0.5`.

   New in version 3.16

**`atan2(y, x)`**

   Return `atan(y / x)`, in radians. The result is between `-pi` and `pi`.
   The vector in the plane from the origin to point `(x, y)` makes this angle
   with the positive X axis. The point of `atan2` is that the signs of both
   inputs are known to it, so it can compute the correct quadrant for the angle.
   For example, `atan(1)` and `atan2(1, 1)` are both `pi/4`, but ``atan2(-1,
   -1)` is `-3*pi/4``.

**`atan2pi(y, x)`**

   Return `atanpi(y / x)`, in half-turns. The result is between `-1` and `1`.
   The vector in the plane from the origin to point `(x, y)` makes this angle
   with the positive X axis. The point of `atan2pi` is that the signs of both
   inputs are known to it, so it can compute the correct quadrant for the angle.
   For example, `atanpi(1)` and `atan2pi(1, 1)` are both `0.25`, but
   `atan2pi(-1, -1)` is `-0.75`.

   New in version 3.16

**`cos(x)`**

   Return the cosine of *x* radians.

**`cospi(x)`**

   Return the cosine of *x* half-turns (*x⋅π* radians).

   New in version 3.16

**`sin(x)`**

   Return the sine of *x* radians.

**`sinpi(x)`**

   Return the sine of *x* half-turns (*x⋅π* radians).

   New in version 3.16

**`tan(x)`**

   Return the tangent of *x* radians.

**`tanpi(x)`**

   Return the tangent of *x* half-turns (*x⋅π* radians).

   New in version 3.16

---
Source: Python documentation, https://docs.python.org/3/library/math.html. Licence: PSF License 2, examples 0BSD.
