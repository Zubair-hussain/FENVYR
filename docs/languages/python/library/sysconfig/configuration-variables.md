# sysconfig --- Provide access to Python's configuration information: Configuration variables

A Python distribution contains a `Makefile` and a `pyconfig.h`
header file that are necessary to build both the Python binary itself and
third-party C extensions compiled using `setuptools`.

`sysconfig` puts all variables found in these files in a dictionary that
can be accessed using `get_config_vars` or `get_config_var`.

Notice that on Windows, it's a much smaller set.

**`get_config_vars(*args)`**

   With no arguments, return a dictionary of all configuration variables
   relevant for the current platform.

   With arguments, return a list of values that result from looking up each
   argument in the configuration variable dictionary.

   For each argument, if the value is not found, return `None`.

**`get_config_var(name)`**

   Return the value of a single variable *name*. Equivalent to
   `get_config_vars().get(name)`.

   If *name* is not found, return `None`.

Example of usage:

```python
>>> import sysconfig
>>> sysconfig.get_config_var('Py_ENABLE_SHARED')
0
>>> sysconfig.get_config_var('LIBDIR')
'/usr/local/lib'
>>> sysconfig.get_config_vars('AR', 'CXX')
['ar', 'g++']
```

---
Source: Python documentation, https://docs.python.org/3/library/sysconfig.html. Licence: PSF License 2, examples 0BSD.
