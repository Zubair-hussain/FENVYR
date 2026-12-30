# numbers --- Numeric abstract base classes: The numeric tower

**`Complex`**

   Subclasses of this type describe complex numbers and include the operations
   that work on the built-in `complex` type. These are: conversions to
   `complex` and `bool`, `.real`, `.imag`, `+`,
   `-`, `*`, `/`, `**`, `abs`, `conjugate`, `==`, and
   `!=`. All except `-` and `!=` are abstract.

   **`real`**

      Abstract. Retrieves the real component of this number.

   **`imag`**

      Abstract. Retrieves the imaginary component of this number.

   **`conjugate()`**

      Abstract. Returns the complex conjugate. For example, ``(1+3j).conjugate()
      == (1-3j)``.

**`Real`**

   To `Complex`, `Real` adds the operations that work on real
   numbers.

   In short, those are: a conversion to `float`, `math.trunc`,
   `round`, `math.floor`, `math.ceil`, `divmod`, `//`,
   `%`, `<`, `<=`, `>`, and `>=`.

   Real also provides defaults for `complex`, `Complex.real`,
   `Complex.imag`, and `Complex.conjugate`.

**`Rational`**

   Subtypes `Real` and adds `Rational.numerator` and
   `Rational.denominator` properties. It also provides a default for
   `float`.

   The `Rational.numerator` and `Rational.denominator` values
   should be instances of `Integral` and should be in lowest terms with
   `Rational.denominator` positive.

   **`numerator`**

      Abstract.  The numerator of this rational number.

   **`denominator`**

      Abstract.  The denominator of this rational number.

**`Integral`**

   Subtypes `Rational` and adds a conversion to `int`.  Provides
   defaults for `float`, `Rational.numerator`, and
   `Rational.denominator`.  Adds abstract methods for `pow` with
   modulus and bit-string operations: `<<`, `>>`, `&`, `^`, `|`,
   `~`.

---
Source: Python documentation, https://docs.python.org/3/library/numbers.html. Licence: PSF License 2, examples 0BSD.
