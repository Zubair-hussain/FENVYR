# sys.monitoring --- Execution event monitoring

**`sys.monitoring`**

New in version 3.12

-----------------

**Note:**

    `sys.monitoring` is a namespace within the `sys` module,
    not an independent module, and `import sys.monitoring` would fail
    with a `ModuleNotFoundError`. Instead, simply `import sys`
    and then use `sys.monitoring`.

This namespace provides access to the functions and constants necessary to
activate and control event monitoring.

As programs execute, events occur that might be of interest to tools that
monitor execution. The `sys.monitoring` namespace provides means to
receive callbacks when events of interest occur.

The monitoring API consists of three components:

* Tool identifiers
* Events
* `Callbacks`

---
Source: Python documentation, https://docs.python.org/3/library/sys.monitoring.html. Licence: PSF License 2, examples 0BSD.
