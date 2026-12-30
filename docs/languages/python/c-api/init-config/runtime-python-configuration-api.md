# Python Initialization Configuration: Runtime Python configuration API

At runtime, it's possible to get and set configuration options using
`PyConfig_Get` and  `PyConfig_Set` functions.

The configuration option *name* parameter must be a non-NULL null-terminated
UTF-8 encoded string. See `Configuration Options`.

Some options are read from the `sys` attributes. For example, the option
`"argv"` is read from `sys.argv`.

**`PyObject* PyConfig_Get(const char *name)`**

   Get the current runtime value of a configuration option as a Python object.

   * Return a new reference on success.
   * Set an exception and return `NULL` on error.

   The object type depends on the configuration option. It can be:

   * `bool`
   * `int`
   * `str`
   * `list[str]`
   * `dict[str, str]`

   The caller must have an `attached thread state`. The function cannot
   be called before Python initialization nor after Python finalization.

   New in version 3.14

**`int PyConfig_GetInt(const char *name, int *value)`**

   Similar to `PyConfig_Get`, but get the value as a C int.

   * Return `0` on success.
   * Set an exception and return `-1` on error.

   New in version 3.14

**`PyObject* PyConfig_Names(void)`**

   Get all configuration option names as a `frozenset`.

   * Return a new reference on success.
   * Set an exception and return `NULL` on error.

   The caller must have an `attached thread state`. The function cannot
   be called before Python initialization nor after Python finalization.

   New in version 3.14

**`int PyConfig_Set(const char *name, PyObject *value)`**

   Set the current runtime value of a configuration option.

   * Raise a `ValueError` if there is no option *name*.
   * Raise a `ValueError` if *value* is an invalid value.
   * Raise a `ValueError` if the option is read-only (cannot be set).
   * Raise a `TypeError` if *value* has not the proper type.

   The caller must have an `attached thread state`. The function cannot
   be called before Python initialization nor after Python finalization.

   New in version 3.14

   Changed in version 3.16
      The function now replaces `sys.flags` (create a new object),
      instead of modifying `sys.flags` in-place.

---
Source: Python documentation, https://docs.python.org/3/c-api/init_config.html. Licence: PSF License 2, examples 0BSD.
