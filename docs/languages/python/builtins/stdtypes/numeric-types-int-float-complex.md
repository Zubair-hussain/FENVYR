# Built-in Types: Numeric Types --- int, float, complex

There are three distinct numeric types: `integers`, `floating-point
numbers`, and `complex numbers`.  In addition, Booleans are a
subtype of integers.  Integers have unlimited precision.  Floating-point
numbers are usually implemented using `double` in C; information
about the precision and internal representation of floating-point
numbers for the machine on which your program is running is available
in `sys.float_info`.  Complex numbers have a real and imaginary
part, which are each a floating-point number.  To extract these parts
from a complex number *z*, use `z.real` and `z.imag`. (The standard
library includes the additional numeric types `fractions.Fraction`, for
rationals, and `decimal.Decimal`, for floating-point numbers with
user-definable precision.)

Numbers are created by numeric literals or as the result of built-in functions
and operators.  Unadorned integer literals (including hex, octal and binary
numbers) yield integers.  Numeric literals containing a decimal point or an
exponent sign yield floating-point numbers.  Appending `'j'` or `'J'` to a
numeric literal yields an imaginary number (a complex number with a zero real
part) which you can add to an integer or float to get a complex number with real
and imaginary parts.

The constructors `int`, `float`, and
`complex` can be used to produce numbers of a specific type.

Python fully supports mixed arithmetic: when a binary arithmetic operator has
operands of different built-in numeric types, the operand with the "narrower"
type is widened to that of the other:

* If both arguments are complex numbers, no conversion is performed;
* if either argument is a complex or a floating-point number, the other is
  converted to a floating-point number;
* otherwise, both must be integers and no conversion is necessary.

Arithmetic with complex and real operands is defined by the usual mathematical
formula, for example:

```python
x + complex(u, v) = complex(x + u, v)
x * complex(u, v) = complex(x * u, x * v)
```

A comparison between numbers of different types behaves as though the exact
values of those numbers were being compared. [2]_

All numeric types (except complex) support the following operations (for priorities of
the operations, see `operator-summary`):

+---------------------+---------------------------------+---------+--------------------+
| Operation           | Result                          | Notes   | Full documentation |
+=====================+=================================+=========+====================+
| `x + y`           | sum of *x* and *y*              |         |                    |
+---------------------+---------------------------------+---------+--------------------+
| `x - y`           | difference of *x* and *y*       |         |                    |
+---------------------+---------------------------------+---------+--------------------+
| `x * y`           | product of *x* and *y*          |         |                    |
+---------------------+---------------------------------+---------+--------------------+
| `x / y`           | quotient of *x* and *y*         |         |                    |
+---------------------+---------------------------------+---------+--------------------+
| `x // y`          | floored quotient of *x* and     | \(1)\(2)|                    |
|                     | *y*                             |         |                    |
+---------------------+---------------------------------+---------+--------------------+
| `x % y`           | remainder of `x / y`          | \(2)    |                    |
+---------------------+---------------------------------+---------+--------------------+
| `-x`              | *x* negated                     |         |                    |
+---------------------+---------------------------------+---------+--------------------+
| `+x`              | *x* unchanged                   |         |                    |
+---------------------+---------------------------------+---------+--------------------+
| `abs(x)`          | absolute value or magnitude of  |         | `abs`        |
|                     | *x*                             |         |                    |
+---------------------+---------------------------------+---------+--------------------+
| `int(x)`          | *x* converted to integer        | \(3)\(6)| `int`        |
+---------------------+---------------------------------+---------+--------------------+
| `float(x)`        | *x* converted to floating point | \(4)\(6)| `float`      |
+---------------------+---------------------------------+---------+--------------------+
| `complex(re, im)` | a complex number with real part | \(6)    | `complex`    |
|                     | *re*, imaginary part *im*.      |         |                    |
|                     | *im* defaults to zero.          |         |                    |
+---------------------+---------------------------------+---------+--------------------+
|  `c.conjugate()`  | conjugate of the complex number |         |                    |
|                     | *c*                             |         |                    |
+---------------------+---------------------------------+---------+--------------------+
| `divmod(x, y)`    | the pair `(x // y, x % y)`    | \(2)    | `divmod`     |
+---------------------+---------------------------------+---------+--------------------+
| `pow(x, y)`       | *x* to the power *y*            | \(5)    | `pow`        |
+---------------------+---------------------------------+---------+--------------------+
| `x ** y`          | *x* to the power *y*            | \(5)    |                    |
+---------------------+---------------------------------+---------+--------------------+

Notes:

(1)
   Also referred to as integer division.  For operands of type `int`,
   the result has type `int`.  For operands of type `float`,
   the result has type `float`.  In general, the result is a whole
   integer, though the result's type is not necessarily `int`.  The result is
   always rounded towards minus infinity: `1//2` is `0`, `(-1)//2` is
   `-1`, `1//(-2)` is `-1`, and `(-1)//(-2)` is `0`.

(2)
   Not for complex numbers.  Instead convert to floats using `abs` if
   appropriate.

(3)
   Conversion from `float` to `int` truncates, discarding the
   fractional part. See functions `math.floor` and `math.ceil` for
   alternative conversions.

(4)
   float also accepts the strings "nan" and "inf" with an optional prefix "+"
   or "-" for Not a Number (NaN) and positive or negative infinity.

(5)
   Python defines `pow(0, 0)` and `0 ** 0` to be `1`, as is common for
   programming languages.

(6)
   The numeric literals accepted include the digits `0` to `9` or any
   Unicode equivalent (code points with the `Nd` property).

   See [the Unicode Standard](https://unicode.org/Public/UNIDATA/extracted/DerivedNumericType.txt)
   for a complete list of code points with the `Nd` property.

All `numbers.Real` types (`int` and `float`) also include
the following operations:

+--------------------+---------------------------------------------+
| Operation          | Result                                      |
+====================+=============================================+
| `math.trunc(\| *x* truncated to :class:`~numbers.Integral` |
| x) <math.trunc>`   |                                             |
+--------------------+---------------------------------------------+
| `round(x[,   | *x* rounded to *n* digits,                  |
| n])`       | rounding half to even. If *n* is            |
|                    | omitted, it defaults to 0.                  |
+--------------------+---------------------------------------------+
| `math.floor(\| the greatest :class:`~numbers.Integral`     |
| x) <math.floor>`   | <= *x*                                      |
+--------------------+---------------------------------------------+
| `math.ceil(x)| the least :class:`~numbers.Integral` >= *x* |
| <math.ceil>`       |                                             |
+--------------------+---------------------------------------------+

For additional numeric operations see the `math` and `cmath`
modules.

### Bitwise Operations on Integer Types

Bitwise operations only make sense for integers. The result of bitwise
operations is calculated as though carried out in two's complement with an
infinite number of sign bits.

The priorities of the binary bitwise operations are all lower than the numeric
operations and higher than the comparisons; the unary operation `~` has the
same priority as the other unary numeric operations (`+` and `-`).

This table lists the bitwise operations sorted in ascending priority:

+------------+--------------------------------+----------+
| Operation  | Result                         | Notes    |
+============+================================+==========+
| `x | y`  | bitwise `or` of *x* and   | \(4)     |
|            | *y*                            |          |
+------------+--------------------------------+----------+
| `x ^ y`  | bitwise `exclusive or` of | \(4)     |
|            | *x* and *y*                    |          |
+------------+--------------------------------+----------+
| `x & y`  | bitwise `and` of *x* and  | \(4)     |
|            | *y*                            |          |
+------------+--------------------------------+----------+
| `x << n` | *x* shifted left by *n* bits   | (1)(2)   |
+------------+--------------------------------+----------+
| `x >> n` | *x* shifted right by *n* bits  | (1)(3)   |
+------------+--------------------------------+----------+
| `~x`     | the bits of *x* inverted       |          |
+------------+--------------------------------+----------+

Notes:

(1)
   Negative shift counts are illegal and cause a `ValueError` to be raised.

(2)
   A left shift by *n* bits is equivalent to multiplication by `pow(2, n)`.

(3)
   A right shift by *n* bits is equivalent to floor division by `pow(2, n)`.

(4)
   Performing these calculations with at least one extra sign extension bit in
   a finite two's complement representation (a working bit-width of
   `1 + max(x.bit_length(), y.bit_length())` or more) is sufficient to get the
   same result as if there were an infinite number of sign bits.

### Additional Methods on Integer Types

The int type implements the `numbers.Integral` `abstract base
class`. In addition, it provides a few more methods:

**`int.bit_length()`**

    Return the number of bits necessary to represent an integer in binary,
    excluding the sign and leading zeros:

```python
>>> n = -37
>>> bin(n)
'-0b100101'
>>> n.bit_length()
6
```

    More precisely, if `x` is nonzero, then `x.bit_length()` is the
    unique positive integer `k` such that `2**(k-1) <= abs(x) < 2**k`.
    Equivalently, when `abs(x)` is small enough to have a correctly
    rounded logarithm, then `k = 1 + int(log(abs(x), 2))`.
    If `x` is zero, then `x.bit_length()` returns `0`.

    Equivalent to:

```python
def bit_length(self):
    s = bin(self)       # binary representation:  bin(-37) --> '-0b100101'
    s = s.lstrip('-0b') # remove leading zeros and minus sign
    return len(s)       # len('100101') --> 6
```

    New in version 3.1

**`int.bit_count()`**

    Return the number of ones in the binary representation of the absolute
    value of the integer. This is also known as the population count.
    Example:

```python
>>> n = 19
>>> bin(n)
'0b10011'
>>> n.bit_count()
3
>>> (-n).bit_count()
3
```

    Equivalent to:

```python
def bit_count(self):
    return bin(self).count("1")
```

    New in version 3.10

**`int.to_bytes(length=1, byteorder='big', *, signed=False)`**

    Return an array of bytes representing an integer.

        >>> (1024).to_bytes(2, byteorder='big')
        b'\x04\x00'
        >>> (1024).to_bytes(10, byteorder='big')
        b'\x00\x00\x00\x00\x00\x00\x00\x00\x04\x00'
        >>> (-1024).to_bytes(10, byteorder='big', signed=True)
        b'\xff\xff\xff\xff\xff\xff\xff\xff\xfc\x00'
        >>> x = 1000
        >>> x.to_bytes((x.bit_length() + 7) // 8, byteorder='little')
        b'\xe8\x03'

    The integer is represented using *length* bytes, and defaults to 1.  An
    `OverflowError` is raised if the integer is not representable with
    the given number of bytes.

    The *byteorder* argument determines the byte order used to represent the
    integer, and defaults to `"big"`.  If *byteorder* is
    `"big"`, the most significant byte is at the beginning of the byte
    array.  If *byteorder* is `"little"`, the most significant byte is at
    the end of the byte array.

    The *signed* argument determines whether two's complement is used to
    represent the integer.  If *signed* is `False` and a negative integer is
    given, an `OverflowError` is raised. The default value for *signed*
    is `False`.

    The default values can be used to conveniently turn an integer into a
    single byte object:

```python
>>> (65).to_bytes()
b'A'
```

    However, when using the default arguments, don't try
    to convert a value greater than 255 or you'll get an `OverflowError`.

    Equivalent to:

```python
def to_bytes(n, length=1, byteorder='big', signed=False):
    if byteorder == 'little':
        order = range(length)
    elif byteorder == 'big':
        order = reversed(range(length))
    else:
        raise ValueError("byteorder must be either 'little' or 'big'")

    return bytes((n >> i*8) & 0xff for i in order)
```

    New in version 3.2
    Changed in version 3.11
       Added default argument values for `length` and `byteorder`.

**`int.from_bytes(bytes, byteorder='big', *, signed=False)`**

    Return the integer represented by the given array of bytes.

        >>> int.from_bytes(b'\x00\x10', byteorder='big')
        16
        >>> int.from_bytes(b'\x00\x10', byteorder='little')
        4096
        >>> int.from_bytes(b'\xfc\x00', byteorder='big', signed=True)
        -1024
        >>> int.from_bytes(b'\xfc\x00', byteorder='big', signed=False)
        64512
        >>> int.from_bytes([255, 0, 0], byteorder='big')
        16711680

    The argument *bytes* must either be a `bytes-like object` or an
    iterable producing bytes.

    The *byteorder* argument determines the byte order used to represent the
    integer, and defaults to `"big"`.  If *byteorder* is
    `"big"`, the most significant byte is at the beginning of the byte
    array.  If *byteorder* is `"little"`, the most significant byte is at
    the end of the byte array.  To request the native byte order of the host
    system, use `sys.byteorder` as the byte order value.

    The *signed* argument indicates whether two's complement is used to
    represent the integer.

    Equivalent to:

```python
def from_bytes(bytes, byteorder='big', signed=False):
    if byteorder == 'little':
        little_ordered = list(bytes)
    elif byteorder == 'big':
        little_ordered = list(reversed(bytes))
    else:
        raise ValueError("byteorder must be either 'little' or 'big'")

    n = sum(b << i*8 for i, b in enumerate(little_ordered))
    if signed and little_ordered and (little_ordered[-1] & 0x80):
        n -= 1 << 8*len(little_ordered)

    return n
```

    New in version 3.2
    Changed in version 3.11
       Added default argument value for `byteorder`.

**`int.as_integer_ratio()`**

   Return a pair of integers whose ratio is equal to the original
   integer and has a positive denominator.  The integer ratio of integers
   (whole numbers) is always the integer as the numerator and `1` as the
   denominator.

   New in version 3.8

**`int.is_integer()`**

   Returns `True`. Exists for duck type compatibility with `float.is_integer`.

   New in version 3.12

### Additional Methods on Float

The float type implements the `numbers.Real` `abstract base
class`. float also has the following additional methods.

**`float.from_number(x)`**

   Class method to return a floating-point number constructed from a number *x*.

   If the argument is an integer or a floating-point number, a
   floating-point number with the same value (within Python's floating-point
   precision) is returned.  If the argument is outside the range of a Python
   float, an `OverflowError` will be raised.

   For a general Python object `x`, `float.from_number(x)` delegates to
   `x.__float__()`.
   If `object.__float__` is not defined then it falls back
   to `object.__index__`.

   New in version 3.14

**`float.as_integer_ratio()`**

   Return a pair of integers whose ratio is exactly equal to the
   original float. The ratio is in lowest terms and has a positive denominator.  Raises
   `OverflowError` on infinities and a `ValueError` on
   NaNs.

**`float.is_integer()`**

   Return `True` if the float instance is finite with integral
   value, and `False` otherwise:

```python
>>> (-2.0).is_integer()
True
>>> (3.2).is_integer()
False
```

Two methods support conversion to
and from hexadecimal strings.  Since Python's floats are stored
internally as binary numbers, converting a float to or from a
*decimal* string usually involves a small rounding error.  In
contrast, hexadecimal strings allow exact representation and
specification of floating-point numbers.  This can be useful when
debugging, and in numerical work.

**`float.hex()`**

   Return a representation of a floating-point number as a hexadecimal
   string.  For finite floating-point numbers, this representation
   will always include a leading `0x` and a trailing `p` and
   exponent.

**`float.fromhex(s)`**

   Class method to return the float represented by a hexadecimal
   string *s*.  The string *s* may have leading and trailing
   whitespace.

Note that `float.hex` is an instance method, while
`float.fromhex` is a class method.

A hexadecimal string takes the form:

```python
[sign] ['0x'] integer ['.' fraction] ['p' exponent]
```

where the optional `sign` may be either `+` or `-`, `integer`
and `fraction` are strings of hexadecimal digits, and `exponent`
is a decimal integer with an optional leading sign.  Case is not
significant, and there must be at least one hexadecimal digit in
either the integer or the fraction.  This syntax is similar to the
syntax specified in section 6.4.4.2 of the C99 standard, and also to
the syntax used in Java 1.5 onwards.  In particular, the output of
`float.hex` is usable as a hexadecimal floating-point literal in
C or Java code, and hexadecimal strings produced by C's `%a` format
character or Java's `Double.toHexString` are accepted by
`float.fromhex`.

Note that the exponent is written in decimal rather than hexadecimal,
and that it gives the power of 2 by which to multiply the coefficient.
For example, the hexadecimal string `0x3.a7p10` represents the
floating-point number `(3 + 10./16 + 7./16**2) * 2.0**10`, or
`3740.0`:

```python
>>> float.fromhex('0x3.a7p10')
3740.0
```

Applying the reverse conversion to `3740.0` gives a different
hexadecimal string representing the same number:

```python
>>> float.hex(3740.0)
'0x1.d380000000000p+11'
```

### Additional Methods on Complex

The `complex` type implements the `numbers.Complex`
`abstract base class`.
`complex` also has the following additional methods.

**`complex.from_number(x)`**

   Class method to convert a number to a complex number.

   For a general Python object `x`, `complex.from_number(x)` delegates to
   `x.__complex__()`.  If `object.__complex__` is not defined then it falls back
   to `object.__float__`.  If `__float__` is not defined then it falls back
   to `object.__index__`.

   New in version 3.14

### Hashing of numeric types

For numbers `x` and `y`, possibly of different types, it's a requirement
that `hash(x) == hash(y)` whenever `x == y` (see the `object.__hash__`
method documentation for more details).  For ease of implementation and
efficiency across a variety of numeric types (including `int`,
`float`, `decimal.Decimal` and `fractions.Fraction`)
Python's hash for numeric types is based on a single mathematical function
that's defined for any rational number, and hence applies to all instances of
`int` and `fractions.Fraction`, and all finite instances of
`float` and `decimal.Decimal`.  Essentially, this function is
given by reduction modulo `P` for a fixed prime `P`.  The value of `P` is
made available to Python as the `sys.hash_info.modulus` attribute of
`sys.hash_info`.

**CPython detail:**

   Currently, the prime used is `P = 2**31 - 1` on machines with 32-bit C
   longs and `P = 2**61 - 1` on machines with 64-bit C longs.

Here are the rules in detail:

- If `x = m / n` is a nonnegative rational number and `n` is not divisible
  by `P`, define `hash(x)` as `m * invmod(n, P) % P`, where ``invmod(n,
  P)` gives the inverse of `n` modulo `P``.

- If `x = m / n` is a nonnegative rational number and `n` is
  divisible by `P` (but `m` is not) then `n` has no inverse
  modulo `P` and the rule above doesn't apply; in this case define
  `hash(x)` to be the constant value `sys.hash_info.inf`.

- If `x = m / n` is a negative rational number define `hash(x)`
  as `-hash(-x)`.  If the resulting hash is `-1`, replace it with
  `-2`.

- The particular values `sys.hash_info.inf` and `-sys.hash_info.inf`
  are used as hash values for positive
  infinity or negative infinity (respectively).

- For a `complex` number `z`, the hash values of the real
  and imaginary parts are combined by computing ``hash(z.real) +
  sys.hash_info.imag * hash(z.imag)``, reduced modulo
  `2**sys.hash_info.width` so that it lies in
  ``range(-2**(sys.hash_info.width - 1), 2**(sys.hash_info.width -
  1))`.  Again, if the result is `-1`, it's replaced with `-2``.

To clarify the above rules, here's some example Python code,
equivalent to the built-in hash, for computing the hash of a rational
number, `float`, or `complex`:

```python
import sys, math

def hash_fraction(m, n):
    """Compute the hash of a rational number m / n.

    Assumes m and n are integers, with n positive.
    Equivalent to hash(fractions.Fraction(m, n)).

    """
    P = sys.hash_info.modulus
    # Remove common factors of P.  (Unnecessary if m and n already coprime.)
    while m % P == n % P == 0:
        m, n = m // P, n // P

    if n % P == 0:
        hash_value = sys.hash_info.inf
    else:
        # Fermat's Little Theorem: pow(n, P-1, P) is 1, so
        # pow(n, P-2, P) gives the inverse of n modulo P.
        hash_value = (abs(m) % P) * pow(n, P - 2, P) % P
    if m < 0:
        hash_value = -hash_value
    if hash_value == -1:
        hash_value = -2
    return hash_value

def hash_float(x):
    """Compute the hash of a float x."""

    if math.isnan(x):
        return object.__hash__(x)
    elif math.isinf(x):
        return sys.hash_info.inf if x > 0 else -sys.hash_info.inf
    else:
        return hash_fraction(*x.as_integer_ratio())

def hash_complex(z):
    """Compute the hash of a complex number z."""

    hash_value = hash_float(z.real) + sys.hash_info.imag * hash_float(z.imag)
    # do a signed reduction modulo 2**sys.hash_info.width
    M = 2**(sys.hash_info.width - 1)
    hash_value = (hash_value & (M - 1)) - (hash_value & M)
    if hash_value == -1:
        hash_value = -2
    return hash_value
```

---
Source: Python documentation, https://docs.python.org/3/builtins/stdtypes.html. Licence: PSF License 2, examples 0BSD.
