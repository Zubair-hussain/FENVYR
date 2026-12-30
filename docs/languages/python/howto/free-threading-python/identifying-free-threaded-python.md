# Python support for free threading: Identifying free-threaded Python

To check if the current interpreter supports free-threading, `python -VV`
and `sys.version` contain "free-threading build".
The new `sys._is_gil_enabled` function can be used to check whether
the GIL is actually disabled in the running process.

The `sysconfig.get_config_var("Py_GIL_DISABLED")` configuration variable can
be used to determine whether the build supports free threading.  If the variable
is set to `1`, then the build supports free threading.  This is the recommended
mechanism for decisions related to the build configuration.

---
Source: Python documentation, https://docs.python.org/3/howto/free-threading-python.html. Licence: PSF License 2, examples 0BSD.
