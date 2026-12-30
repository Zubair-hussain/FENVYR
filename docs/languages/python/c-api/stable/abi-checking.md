# C API and ABI Stability: ABI Checking

New in version 3.15

Python includes a rudimentary check for ABI compatibility.

This check is not comprehensive.
It only guards against common cases of incompatible modules being
installed for the wrong interpreter.
It also does not take `platform incompatibilities`
into account.
It can only be done after an extension is successfully loaded.

Despite these limitations, it is recommended that extension modules use this
mechanism, so that detectable incompatibilities raise exceptions rather than
crash.

Most modules can use this check via the `Py_mod_abi`
slot and the `PyABIInfo_VAR` macro, for example like this:

```c
PyABIInfo_VAR(abi_info);

static PyModuleDef_Slot mymodule_slots[] = {
   {Py_mod_abi, &abi_info},
   ...
};
```

The full API is described below for advanced use cases.

**`int PyABIInfo_Check(PyABIInfo *info, const char *module_name)`**

   Verify that the given *info* is compatible with the currently running
   interpreter.

   Return 0 on success. On failure, raise an exception and return -1.

   If the ABI is incompatible, the raised exception will be `ImportError`.

   The *module_name* argument can be `NULL`, or point to a NUL-terminated
   UTF-8-encoded string used for error messages.

   Note that if *info* describes the ABI that the current code uses (as defined
   by `PyABIInfo_VAR`, for example), using any other Python C API
   may lead to crashes.
   In particular, it is not safe to examine the raised exception.

   New in version 3.15

**`PyABIInfo_VAR(NAME)`**

   Define a static `PyABIInfo` variable with the given *NAME* that
   describes the ABI that the current code will use.
   This macro expands to:

```c
static PyABIInfo NAME = {
    1, 0,
    PyABIInfo_DEFAULT_FLAGS,
    PY_VERSION_HEX,
    PyABIInfo_DEFAULT_ABI_VERSION
}
```

   New in version 3.15

**`PyABIInfo`**

   **`uint8_t abiinfo_major_version`**

      The major version of `PyABIInfo`. Can be set to:

      * `0` to skip all checking, or
      * `1` to specify this version of `PyABIInfo`.

   **`uint8_t abiinfo_minor_version`**

      The minor version of `PyABIInfo`.
      Must be set to `0`; larger values are reserved for backwards-compatible
      future versions of `PyABIInfo`.

   **`uint16_t flags`**

      This field is usually set to the following macro:

      **`PyABIInfo_DEFAULT_FLAGS`**

         Default flags, based on current values of macros such as
         `Py_LIMITED_API` and `Py_GIL_DISABLED`.

      Alternately, the field can be set to the following flags, combined
      by bitwise OR.
      Unused bits must be set to zero.

      ABI variant -- one of:

         **`PyABIInfo_STABLE`**

            Specifies that Stable ABI is used.

         **`PyABIInfo_INTERNAL`**

            Specifies ABI specific to a particular build of CPython.
            Internal use only.

      Free-threading compatibility -- one of:

         **`PyABIInfo_FREETHREADED`**

            Specifies ABI compatible with `free-threaded builds` of CPython.
            (That is, ones compiled with `--disable-gil`; with `t`
            in `sys.abiflags`)

         **`PyABIInfo_GIL`**

            Specifies ABI compatible with non-free-threaded builds of CPython
            (ones compiled *without* `--disable-gil`).

         **`PyABIInfo_FREETHREADING_AGNOSTIC`**

            Specifies ABI compatible with both free-threaded and
            non-free-threaded builds of CPython, that is, both
            `abi3` and `abi3t`.

   **`uint32_t build_version`**

      The version of the Python headers used to build the code, in the format
      used by `PY_VERSION_HEX`.

      This can be set to `0` to skip any checks related to this field.
      This option is meant mainly for projects that do not use the CPython
      headers directly, and do not emulate a specific version of them.

   **`uint32_t abi_version`**

      The ABI version.

      For Stable ABI, this field should be the value of
      `Py_LIMITED_API` or `Py_TARGET_ABI3T`.
      If both are defined, use the smaller value.
      (If `Py_LIMITED_API` is `3`; use
      `Py_PACK_VERSION(3, 2)` instead of `3`.)

      Otherwise, it should be set to `PY_VERSION_HEX`.

      It can also be set to `0` to skip any checks related to this field.

      **`PyABIInfo_DEFAULT_ABI_VERSION`**

         The value that should be used for this field, based on current
         values of macros such as `Py_LIMITED_API`,
         `PY_VERSION_HEX` and `Py_GIL_DISABLED`.

   New in version 3.15

---
Source: Python documentation, https://docs.python.org/3/c-api/stable.html. Licence: PSF License 2, examples 0BSD.
