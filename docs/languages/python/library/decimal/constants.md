# decimal --- Decimal fixed-point and floating-point arithmetic: Constants

**`SPEC_VERSION`**

   The highest version of the General Decimal Arithmetic
   Specification that this implementation complies with.
   See https://speleotrove.com/decimal/decarith.html for the specification.

   New in version 3.15

The following constants are only relevant for the C module. They
are also included in the pure Python version for compatibility.

+---------------------------------+---------------------+-------------------------------+
|                                 |       32-bit        |            64-bit             |
+=================================+=====================+===============================+
| .. data:: MAX_PREC              |    `425000000`    |    `999999999999999999`     |
+---------------------------------+---------------------+-------------------------------+
| .. data:: MAX_EMAX              |    `425000000`    |    `999999999999999999`     |
+---------------------------------+---------------------+-------------------------------+
| .. data:: MIN_EMIN              |    `-425000000`   |    `-999999999999999999`    |
+---------------------------------+---------------------+-------------------------------+
| .. data:: MIN_ETINY             |    `-849999999`   |    `-1999999999999999997`   |
+---------------------------------+---------------------+-------------------------------+
| .. data:: IEEE_CONTEXT_MAX_BITS |    `256`          |    `512`                    |
+---------------------------------+---------------------+-------------------------------+

**`HAVE_THREADS`**

   The value is `True`.  Deprecated, because Python now always has threads.

   Deprecated since version 3.9

**`HAVE_CONTEXTVAR`**

   The default value is `True`. If Python is `configured using
   the --without-decimal-contextvar option`,
   the C version uses a thread-local rather than a coroutine-local context and the value
   is `False`.  This is slightly faster in some nested context scenarios.

   New in version 3.8.3

The following constants are only available in the C module.

**`LIBMPDEC_VERSION`**

   The version string of the libmpdec library that was used for building
   the module.
   This may be different from the libmpdec library actually used at runtime,
   which is available as `libmpdec_version`.

   New in version 3.16

**`libmpdec_version`**

   The version string of the libmpdec library actually loaded by the
   interpreter.

   New in version 3.16

**`LIBMPDEC_VERSION_INFO`**

   A named tuple containing the three components of the libmpdec library
   version that was used for building the module:
   *major*, *minor*, and *micro*.
   All values are integers.
   The components can also be accessed by name,
   so `decimal.LIBMPDEC_VERSION_INFO[0]` is equivalent to
   `decimal.LIBMPDEC_VERSION_INFO.major` and so on.
   This may be different from the libmpdec library actually used at runtime,
   which is available as `libmpdec_version_info`.

   New in version 3.16

**`libmpdec_version_info`**

   A named tuple containing the version of the libmpdec library
   actually loaded by the interpreter,
   with the same fields as `LIBMPDEC_VERSION_INFO`.

   New in version 3.16

---
Source: Python documentation, https://docs.python.org/3/library/decimal.html. Licence: PSF License 2, examples 0BSD.
