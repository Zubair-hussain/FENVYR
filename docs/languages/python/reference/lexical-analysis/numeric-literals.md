# Lexical analysis: Numeric literals

`token.NUMBER` tokens represent numeric literals, of which there are
three types: integers, floating-point numbers, and imaginary numbers.

   :group: python-grammar

   NUMBER: `integer` | `floatnumber` | `imagnumber`

The numeric value of a numeric literal is the same as if it were passed as a
string to the `int`, `float` or `complex` class
constructor, respectively.
Note that not all valid inputs for those constructors are also valid literals.

Numeric literals do not include a sign; a phrase like `-1` is
actually an expression composed of the unary operator '`-`' and the literal
`1`.

### Integer literals

Integer literals denote whole numbers. For example:

```python
7
3
2147483647
```

There is a limit on the length of decimal integer literals via the
`integer string conversion length limitation`.
If using binary, octal or hex bases there is no limit apart
from what can be stored in available memory:

```python
7922816251426433759354395033679228162514264337593543950336
```

Underscores can be used to group digits for enhanced readability,
and are ignored for determining the numeric value of the literal.
For example, the following literals are equivalent:

```python
100_000_000_000
100000000000
1_00_00_00_00_000
```

Underscores can only occur between digits.
For example, `_123`, `321_`, and `123__321` are *not* valid literals.

Integers can be specified in binary (base 2), octal (base 8), or hexadecimal
(base 16) using the prefixes `0b`, `0o` and `0x`, respectively.
Hexadecimal digits 10 through 15 are represented by letters `A`-`F`,
case-insensitive.  For example:

```python
0b100110111
0b_1110_0101
0o177
0o377
0xdeadbeef
0xDead_Beef
```

An underscore can follow the base specifier.
For example, `0x_1f` is a valid literal, but `0_x1f` and `0x__1f` are
not.

Leading zeros in a non-zero decimal number are not allowed.
For example, `0123` is not a valid literal.
This is for disambiguation with C-style octal literals, which Python used
before version 3.0.

Formally, integer literals are described by the following lexical definitions:

   :group: python-grammar

   integer:      `decinteger` | `bininteger` | `octinteger` | `hexinteger` | `zerointeger`
   decinteger:   `nonzerodigit` (["_"] `digit`)*
   bininteger:   "0" ("b" | "B") (["_"] `bindigit`)+
   octinteger:   "0" ("o" | "O") (["_"] `octdigit`)+
   hexinteger:   "0" ("x" | "X") (["_"] `hexdigit`)+
   zerointeger:  "0"+ (["_"] "0")*
   nonzerodigit: "1"..."9"
   digit:        "0"..."9"
   bindigit:     "0" | "1"
   octdigit:     "0"..."7"
   hexdigit:     `digit` | "a"..."f" | "A"..."F"

Changed in version 3.6
   Underscores are now allowed for grouping purposes in literals.

### Floating-point literals

Floating-point (float) literals, such as `3.14` or `1.5`, denote
`approximations of real numbers`.

They consist of *integer* and *fraction* parts, each composed of decimal digits.
The parts are separated by a decimal point, `.`:

```python
2.71828
4.0
```

Unlike in integer literals, leading zeros are allowed.
For example, `077.010` is legal, and denotes the same number as `77.01`.

As in integer literals, single underscores may occur between digits to help
readability:

```python
96_485.332_123
3.14_15_93
```

Either of these parts, but not both, can be empty. For example:

```python
10.  # (equivalent to 10.0)
.001  # (equivalent to 0.001)
```

Optionally, the integer and fraction may be followed by an *exponent*:
the letter `e` or `E`, followed by an optional sign, `+` or `-`,
and a number in the same format as the integer and fraction parts.
The `e` or `E` represents "times ten raised to the power of":

```python
1.0e3  # (represents 1.0×10³, or 1000.0)
1.166e-5  # (represents 1.166×10⁻⁵, or 0.00001166)
6.02214076e+23  # (represents 6.02214076×10²³, or 602214076000000000000000.)
```

In floats with only integer and exponent parts, the decimal point may be
omitted:

```python
1e3  # (equivalent to 1.e3 and 1.0e3)
0e0  # (equivalent to 0.)
```

Formally, floating-point literals are described by the following
lexical definitions:

   :group: python-grammar

   floatnumber:
      | `digitpart` "." [`digitpart`] [`exponent`]
      | "." `digitpart` [`exponent`]
      | `digitpart` `exponent`
   digitpart: `digit` (["_"] `digit`)*
   exponent:  ("e" | "E") ["+" | "-"] `digitpart`

Changed in version 3.6
   Underscores are now allowed for grouping purposes in literals.

### Imaginary literals

Python has `complex number` objects, but no complex
literals.
Instead, *imaginary literals* denote complex numbers with a zero
real part.

For example, in math, the complex number 3+4.2\ *i* is written
as the real number 3 added to the imaginary number 4.2\ *i*.
Python uses a similar syntax, except the imaginary unit is written as `j`
rather than *i*:

```python
3+4.2j
```

This is an expression composed
of the `integer literal` `3`,
the `operator` '`+`',
and the `imaginary literal` `4.2j`.
Since these are three separate tokens, whitespace is allowed between them:

```python
3 + 4.2j
```

No whitespace is allowed *within* each token.
In particular, the `j` suffix may not be separated from the number
before it.

The number before the `j` has the same syntax as a floating-point literal.
Thus, the following are valid imaginary literals:

```python
4.2j
3.14j
10.j
.001j
1e100j
3.14e-10j
3.14_15_93j
```

Unlike in a floating-point literal, the decimal point can be omitted if the
imaginary number only has an integer part.
The number is still evaluated as a floating-point number, not an integer:

```python
10j
0j
1000000000000000000000000j   # equivalent to 1e+24j
```

The `j` suffix is case-insensitive.
That means you can use `J` instead:

```python
3.14J   # equivalent to 3.14j
```

Formally, imaginary literals are described by the following lexical definition:

   :group: python-grammar

   imagnumber: (`floatnumber` | `digitpart`) ("j" | "J")

---
Source: Python documentation, https://docs.python.org/3/reference/lexical_analysis.html. Licence: PSF License 2, examples 0BSD.
