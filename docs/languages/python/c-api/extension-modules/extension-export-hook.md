# Defining extension modules: Extension export hook

New in version 3.15

   Support for the `PyModExport_{<name>}` export hook was added in Python
   3.15. The older way of defining modules is still available: consult either
   the `extension-pyinit` section or earlier versions of this
   documentation if you plan to support earlier Python versions.

The export hook must be an exported function with the following signature:

**`PySlot *PyModExport_modulename(void)`**

For modules with ASCII-only names, the `export hook`
must be named `PyModExport_{<name>}`,
with `<name>` replaced by the module's name.

For non-ASCII module names, the export hook must instead be named
`PyModExportU_{<name>}` (note the `U`), with `<name>` encoded using
Python's *punycode* encoding with hyphens replaced by underscores. In Python:

```python
def hook_name(name):
    try:
        suffix = b'_' + name.encode('ascii')
    except UnicodeEncodeError:
        suffix = b'U_' + name.encode('punycode').replace(b'-', b'_')
    return b'PyModExport' + suffix
```

The export hook returns an array of `PySlot` entries,
terminated by an entry with a slot ID of `0`.
These slots describe how the module should be created and initialized.

This array must remain valid and constant until interpreter shutdown.
Typically, it should use `static` storage.
Prefer using the `Py_mod_create` and `Py_mod_exec` slots
for any dynamic behavior.

The export hook may return `NULL` with an exception set to signal failure.

It is recommended to define the export hook function using a helper macro:

**`PyMODEXPORT_FUNC`**

   Declare an extension module export hook.
   This macro:

   * specifies the `PySlot*` return type,
   * adds any special linkage declarations required by the platform, and
   * for C++, declares the function as `extern "C"`.

For example, a module called `spam` would be defined like this:

```python
PyABIInfo_VAR(abi_info);

static PySlot spam_slots[] = {
    PySlot_STATIC_DATA(Py_mod_abi, &abi_info),
    PySlot_STATIC_DATA(Py_mod_name, "spam"),
    PySlot_FUNC(Py_mod_exec, spam_init_function),
    ...
    PySlot_END
};

PyMODEXPORT_FUNC
PyModExport_spam(void)
{
    return spam_slots;
}
```

The export hook is typically the only non-\ `static`
item defined in the module's C source.

The hook should be kept short.
If it does more than `return` a static array, several caveats apply:

- If you need to use any Python C API, it is recommended to call
  `PyABIInfo_Check` first to raise an exception,
  rather than crash, in common cases of ABI mismatch.
- Code in the export hook must never rely on the `GIL`:
  `free-threaded builds` of Python can only check
  the `Py_mod_gil` slot (or the lack of it) after the hook returns,
- Similarly, the hook may be called in any subinterpreter, since the
  `Py_mod_multiple_interpreters` slot (or lack of it)
  is only checked after the hook returns.

For example:

```python
PyMODEXPORT_FUNC
PyModExport_modulename(void)
{
   if (PyABIInfo_Check(&abi_info, "modulename") < 0) {
      /* ABI mismatch. It's not safe to examine the raised exception. */
      return NULL;
   }

   /* use Python API (as little as possible); don't rely on GIL */

   return modulename_slots;
}
```

**Note:**

   It is possible to export multiple modules from a single shared library by
   defining multiple export hooks.
   However, importing  them requires a custom importer or suitably named
   copies/links of the extension file, because Python's import machinery only
   finds the function corresponding to the filename.
   See the [Multiple modules in one library](https://peps.python.org/pep-0489/#multiple-modules-in-one-library)
   section in `489` for details.

---
Source: Python documentation, https://docs.python.org/3/c-api/extension-modules.html. Licence: PSF License 2, examples 0BSD.
