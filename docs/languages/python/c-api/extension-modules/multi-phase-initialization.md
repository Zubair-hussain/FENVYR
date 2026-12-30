# Defining extension modules: Multi-phase initialization

The process of creating an extension module follows several phases:

- Python finds and calls the export hook to get information on how to
  create the module.
- Before any substantial code is executed, Python can determine which
  capabilities the module supports, and it can adjust the environment or
  refuse loading an incompatible extension.
  Slots like `Py_mod_abi`, `Py_mod_gil` and
  `Py_mod_multiple_interpreters` influence this step.
- By default, Python itself then creates the module object -- that is, it does
  the equivalent of calling `object.__new__` when creating an object.
  This step can be overridden using the `Py_mod_create` slot.
- Python sets initial module attributes like `module.__package__` and
  `module.__loader__`, and inserts the module object into
  `sys.modules`.
- Afterwards, the module object is initialized in an extension-specific way
  -- the equivalent of `object.__init__` when creating an object,
  or of executing top-level code in a Python-language module.
  The behavior is specified using the `Py_mod_exec` slot.

This is called *multi-phase initialization* to distinguish it from the legacy
(but still supported) `single-phase initialization`,
where an initialization function returns a fully constructed module.

Changed in version 3.5

   Added support for multi-phase initialization (`489`).

---
Source: Python documentation, https://docs.python.org/3/c-api/extension-modules.html. Licence: PSF License 2, examples 0BSD.
