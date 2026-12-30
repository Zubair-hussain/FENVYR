# Built-in Types: Integer string conversion length limitation

Python has a global limit for converting between `int` and `str`
to mitigate denial of service attacks. This limit *only* applies to decimal or
other non-power-of-two number bases. Hexadecimal, octal, and binary conversions
are unlimited. The limit `can be configured`.

**CPython detail:**

   The `int` type in CPython is an arbitrary length number stored in
   binary form (commonly known as a "bignum").  CPython's algorithms can't
   convert a string to a binary integer or a binary integer to a string in
   quasilinear time, *unless* the base is a power of 2.

Limiting conversion size offers a practical way to avoid `2020-10735`.

The limit is applied to the number of digit characters in the input or output
string when a non-linear conversion algorithm would be involved.  Underscores
and the sign are not counted towards the limit.

For integer to string conversions, the check is based on a lower bound
of the result size, so the result may slightly exceed the limit.

When an operation would exceed the limit, a `ValueError` is raised:

```python
>>> import sys
>>> sys.set_int_max_str_digits(4300)  # Illustrative, the default for CPython.
>>> _ = int('2' * 5432)
Traceback (most recent call last):
...
ValueError: Exceeds the limit (4300 digits) for integer string conversion: value has 5432 digits; use sys.set_int_max_str_digits() to increase the limit
>>> i = int('2' * 4300)
>>> len(str(i))
4300
>>> i_squared = i*i
>>> len(str(i_squared))
Traceback (most recent call last):
...
ValueError: Exceeds the limit (4300 digits) for integer string conversion; use sys.set_int_max_str_digits() to increase the limit
>>> len(hex(i_squared))
7144
>>> assert int(hex(i_squared), base=16) == i*i  # Hexadecimal is unlimited.
```

**CPython detail:**

   The default limit is 4300 digits as provided in
   `sys.int_info.default_max_str_digits`.
   The lowest limit that can be configured is 640 digits as provided in
   `sys.int_info.str_digits_check_threshold`.

New in version 3.11

### Affected APIs

The limitation only applies to potentially slow conversions between `int`
and `str` or `bytes`:

* `int(string)` with default base 10.
* `int(string, base)` for all bases that are not a power of 2.
* `str(integer)`.
* `repr(integer)`.
* any other string conversion to base 10, for example `f"{integer}"`,
  `"{}".format(integer)`, or `b"%d" % integer`.
* `exec`, `eval` and `compile`, where it limits
  the length of decimal integer literals.

The limitations do not apply to functions with a linear algorithm:

* `int(string, base)` with base 2, 4, 8, 16, or 32.
* `int.from_bytes` and `int.to_bytes`.
* `hex`, `oct`, `bin`.
* `formatspec` for hex, octal, and binary numbers.
* `str` to `float`.
* `str` to `decimal.Decimal`.

### Configuring the limit

Before Python starts up you can use an environment variable or an interpreter
command line flag to configure the limit:

* `PYTHONINTMAXSTRDIGITS`, e.g.
  `PYTHONINTMAXSTRDIGITS=640 python3` to set the limit to 640 or
  `PYTHONINTMAXSTRDIGITS=0 python3` to disable the limitation.
* `-X int_max_str_digits`, e.g.
  `python3 -X int_max_str_digits=640`
* `sys.flags.int_max_str_digits` contains the value of
  `PYTHONINTMAXSTRDIGITS` or `-X int_max_str_digits`.
  If both the env var and the `-X` option are set, the `-X` option takes
  precedence. A value of *-1* indicates that both were unset, thus a value of
  `sys.int_info.default_max_str_digits` was used during initialization.

From code, you can inspect the current limit and set a new one using these
`sys` APIs:

* `sys.get_int_max_str_digits` and `sys.set_int_max_str_digits` are
  a getter and setter for the interpreter-wide limit. Subinterpreters have
  their own limit.

Information about the default and minimum can be found in `sys.int_info`:

* `sys.int_info.default_max_str_digits` is the compiled-in
  default limit.
* `sys.int_info.str_digits_check_threshold` is the lowest
  accepted value for the limit (other than 0 which disables it).

New in version 3.11

**Caution:**

   Setting a low limit *can* lead to problems. While rare, code exists that
   contains integer constants in decimal in their source that exceed the
   minimum threshold. A consequence of setting the limit is that Python source
   code containing decimal integer literals longer than the limit will
   encounter an error during parsing, usually at startup time or import time or
   even at installation time - anytime an up to date `.pyc` does not already
   exist for the code. A workaround for source that contains such large
   constants is to convert them to `0x` hexadecimal form as it has no limit.

   Test your application thoroughly if you use a low limit. Ensure your tests
   run with the limit set early via the environment or flag so that it applies
   during startup and even during any installation step that may invoke Python
   to precompile `.py` sources to `.pyc` files.

### Recommended configuration

The default `sys.int_info.default_max_str_digits` is expected to be
reasonable for most applications. If your application requires a different
limit, set it from your main entry point using Python version agnostic code as
these APIs were added in security patch releases in versions before 3.12.

Example:

```python
>>> import sys
>>> if hasattr(sys, "set_int_max_str_digits"):
...     upper_bound = 68000
...     lower_bound = 4004
...     current_limit = sys.get_int_max_str_digits()
...     if current_limit == 0 or current_limit > upper_bound:
...         sys.set_int_max_str_digits(upper_bound)
...     elif current_limit < lower_bound:
...         sys.set_int_max_str_digits(lower_bound)
```

If you need to disable it entirely, set it to `0`.

---
Source: Python documentation, https://docs.python.org/3/builtins/stdtypes.html. Licence: PSF License 2, examples 0BSD.
