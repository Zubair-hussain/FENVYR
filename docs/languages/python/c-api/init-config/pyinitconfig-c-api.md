# Python Initialization Configuration: PyInitConfig C API

New in version 3.14

Python can be initialized with `Py_InitializeFromInitConfig`.

The `Py_RunMain` function can be used to write a customized Python
program.

See also `Initialization, Finalization, and Threads`.

**See also:**
   `741` "Python Configuration C API".

### Example

Example of customized Python always running with the `Python Development
Mode` enabled; return `-1` on error:

```c
int init_python(void)
{
    PyInitConfig *config = PyInitConfig_Create();
    if (config == NULL) {
        printf("PYTHON INIT ERROR: memory allocation failed\n");
        return -1;
    }

    // Enable the Python Development Mode
    if (PyInitConfig_SetInt(config, "dev_mode", 1) < 0) {
        goto error;
    }

    // Initialize Python with the configuration
    if (Py_InitializeFromInitConfig(config) < 0) {
        goto error;
    }
    PyInitConfig_Free(config);
    return 0;

error:
    {
        // Display the error message.
        //
        // This uncommon braces style is used, because you cannot make
        // goto targets point to variable declarations.
        const char *err_msg;
        (void)PyInitConfig_GetError(config, &err_msg);
        printf("PYTHON INIT ERROR: %s\n", err_msg);
        PyInitConfig_Free(config);
        return -1;
    }
}
```

### Create Config

**`PyInitConfig`**

   Opaque structure to configure the Python initialization.

**`PyInitConfig* PyInitConfig_Create(void)`**

   Create a new initialization configuration using `Isolated Configuration` default values.

   It must be freed by `PyInitConfig_Free`.

   Return `NULL` on memory allocation failure.

**`void PyInitConfig_Free(PyInitConfig *config)`**

   Free memory of the initialization configuration *config*.

   If *config* is `NULL`, no operation is performed.

### Error Handling

**`int PyInitConfig_GetError(PyInitConfig* config, const char **err_msg)`**

   Get the *config* error message.

   * Set *\*err_msg* and return `1` if an error is set.
   * Set *\*err_msg* to `NULL` and return `0` otherwise.

   An error message is a UTF-8 encoded string.

   If *config* has an exit code, format the exit code as an error
   message.

   The error message remains valid until another `PyInitConfig`
   function is called with *config*. The caller doesn't have to free the
   error message.

**`int PyInitConfig_GetExitCode(PyInitConfig* config, int *exitcode)`**

   Get the *config* exit code.

   Return `0` and leave *\*exitcode* unchanged.

   In Python 3.15, `Py_InitializeFromInitConfig` sets an exit code if a
   command line option wants to exit Python. This is no longer the case in
   Python 3.16. Instead, the option is now processed in `Py_RunMain`.
   This function became useless.

   Deprecated since version 3.16

### Get Options

The configuration option *name* parameter must be a non-NULL null-terminated
UTF-8 encoded string. See `Configuration Options`.

**`int PyInitConfig_HasOption(PyInitConfig *config, const char *name)`**

   Test if the configuration has an option called *name*.

   Return `1` if the option exists, or return `0` otherwise.

**`int PyInitConfig_GetInt(PyInitConfig *config, const char *name, int64_t *value)`**

   Get an integer configuration option.

   * Set *\*value*, and return `0` on success.
   * Set an error in *config* and return `-1` on error.

**`int PyInitConfig_GetStr(PyInitConfig *config, const char *name, char **value)`**

   Get a string configuration option as a null-terminated UTF-8
   encoded string.

   * Set *\*value*, and return `0` on success.
   * Set an error in *config* and return `-1` on error.

   *\*value* can be set to `NULL` if the option is unset or if the option is
   an optional string.
   Optional strings are documented with the type `str | None` in the
   `Configuration Options` table.

   On success, the string must be released with `free(value)` if it's not
   `NULL`.

**`int PyInitConfig_GetStrList(PyInitConfig *config, const char *name, size_t *length, char ***items)`**

   Get a string list configuration option as an array of
   null-terminated UTF-8 encoded strings.

   * Set *\*length* and *\*items*, and return `0` on success.
   * Set an error in *config* and return `-1` on error.

   On success, the string list must be released with
   `PyInitConfig_FreeStrList(length, items)`.

**`void PyInitConfig_FreeStrList(size_t length, char **items)`**

   Free memory of a string list created by
   `PyInitConfig_GetStrList()`.

### Set Options

The configuration option *name* parameter must be a non-NULL null-terminated
UTF-8 encoded string. See `Configuration Options`.

Some configuration options have side effects on other options. This logic is
only implemented when `Py_InitializeFromInitConfig()` is called, not by the
"Set" functions below. For example, setting `dev_mode` to `1` does not set
`faulthandler` to `1`.

**`int PyInitConfig_SetInt(PyInitConfig *config, const char *name, int64_t value)`**

   Set an integer configuration option.

   * Return `0` on success.
   * Set an error in *config* and return `-1` on error.

**`int PyInitConfig_SetStr(PyInitConfig *config, const char *name, const char *value)`**

   Set a string configuration option from a null-terminated UTF-8
   encoded string. The string is copied.

   Options documented with the type `str | None` in the `Configuration
   Options` table can be set to `NULL`.

   * Return `0` on success.
   * Set an error in *config* and return `-1` on error.

**`int PyInitConfig_SetStrList(PyInitConfig *config, const char *name, size_t length, char * const *items)`**

   Set a string list configuration option from an array of
   null-terminated UTF-8 encoded strings. The string list is copied.

   * Return `0` on success.
   * Set an error in *config* and return `-1` on error.

### Module

**`int PyInitConfig_AddModule(PyInitConfig *config, const char *name, PyObject* (*initfunc)(void))`**

   Add a built-in extension module to the table of built-in modules.

   The new module can be imported by the name *name*, and uses the function
   *initfunc* as the initialization function called on the first attempted
   import.

   * Return `0` on success.
   * Set an error in *config* and return `-1` on error.

   If Python is initialized multiple times, `PyInitConfig_AddModule()` must
   be called at each Python initialization.

   Similar to the `PyImport_AppendInittab` function.

### Initialize Python

**`int Py_InitializeFromInitConfig(PyInitConfig *config)`**

   Initialize Python from the initialization configuration.

   * Return `0` on success.
   * Set an error in *config* and return `-1` on error.

   Changed in version 3.16
      The function no longer sets an exit code if a command line option wants
      to exit Python. Instead, the option is now processed in
      `Py_RunMain`.

---
Source: Python documentation, https://docs.python.org/3/c-api/init_config.html. Licence: PSF License 2, examples 0BSD.
