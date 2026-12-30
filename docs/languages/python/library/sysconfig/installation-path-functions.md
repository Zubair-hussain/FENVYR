# sysconfig --- Provide access to Python's configuration information: Installation path functions

`sysconfig` provides some functions to determine these installation paths.

**`get_scheme_names()`**

   Return a tuple containing all schemes currently supported in
   `sysconfig`.

**`get_default_scheme()`**

   Return the default scheme name for the current platform.

   New in version 3.10
      This function was previously named `_get_default_scheme()` and
      considered an implementation detail.

   Changed in version 3.11
      When Python runs from a virtual environment,
      the *venv* scheme is returned.

**`get_preferred_scheme(key)`**

   Return a preferred scheme name for an installation layout specified by *key*.

   *key* must be either `"prefix"`, `"home"`, or `"user"`.

   The return value is a scheme name listed in `get_scheme_names`. It
   can be passed to `sysconfig` functions that take a *scheme* argument,
   such as `get_paths`.

   New in version 3.10

   Changed in version 3.11
      When Python runs from a virtual environment and `key="prefix"`,
      the *venv* scheme is returned.

**`_get_preferred_schemes()`**

   Return a dict containing preferred scheme names on the current platform.
   Python implementers and redistributors may add their preferred schemes to
   the `_INSTALL_SCHEMES` module-level global value, and modify this function
   to return those scheme names, to e.g. provide different schemes for system
   and language package managers to use, so packages installed by either do not
   mix with those by the other.

   End users should not use this function, but `get_default_scheme` and
   `get_preferred_scheme` instead.

   New in version 3.10

**`get_path_names()`**

   Return a tuple containing all path names currently supported in
   `sysconfig`.

**`get_path(name, [scheme, [vars, [expand]]])`**

   Return an installation path corresponding to the path *name*, from the
   install scheme named *scheme*.

   *name* has to be a value from the list returned by `get_path_names`.

   `sysconfig` stores installation paths corresponding to each path name,
   for each platform, with variables to be expanded.  For instance the *stdlib*
   path for the *nt* scheme is: `{base}/Lib`.

   `get_path` will use the variables returned by `get_config_vars`
   to expand the path.  All variables have default values for each platform so
   one may call this function and get the default value.

   If *scheme* is provided, it must be a value from the list returned by
   `get_scheme_names`.  Otherwise, the default scheme for the current
   platform is used.

   If *vars* is provided, it must be a dictionary of variables that will update
   the dictionary returned by `get_config_vars`.

   If *expand* is set to `False`, the path will not be expanded using the
   variables.

   If *name* is not found, raise a `KeyError`.

**`get_paths([scheme, [vars, [expand]]])`**

   Return a dictionary containing all installation paths corresponding to an
   installation scheme. See `get_path` for more information.

   If *scheme* is not provided, will use the default scheme for the current
   platform.

   If *vars* is provided, it must be a dictionary of variables that will
   update the dictionary used to expand the paths.

   If *expand* is set to false, the paths will not be expanded.

   If *scheme* is not an existing scheme, `get_paths` will raise a
   `KeyError`.

---
Source: Python documentation, https://docs.python.org/3/library/sysconfig.html. Licence: PSF License 2, examples 0BSD.
