# Isolating extension modules: Making Modules Safe with Multiple Interpreters

### Managing Global State

Sometimes, the state associated with a Python module is not specific to that module, but
to the entire process (or something else "more global" than a module).
For example:

-  The `readline` module manages *the* terminal.
-  A module running on a circuit board wants to control *the* on-board
   LED.

In these cases, the Python module should provide *access* to the global
state, rather than *own* it. If possible, write the module so that
multiple copies of it can access the state independently (along with
other libraries, whether for Python or other languages). If that is not
possible, consider explicit locking.

If it is necessary to use process-global state, the simplest way to
avoid issues with multiple interpreters is to explicitly prevent a
module from being loaded more than once per process—see
`isolating-extensions-optout`.

### Managing Per-Module State

To use per-module state, use
`multi-phase extension module initialization`.
This signals that your module supports multiple interpreters correctly.

Set `PyModuleDef.m_size` to a positive number to request that many
bytes of storage local to the module. Usually, this will be set to the
size of some module-specific `struct`, which can store all of the
module's C-level state. In particular, it is where you should put
pointers to classes (including exceptions, but excluding static types)
and settings (e.g. `csv`'s `csv.field_size_limit`)
which the C code needs to function.

**Note:**
   Another option is to store state in the module's `__dict__`,
   but you must avoid crashing when users modify `__dict__` from
   Python code. This usually means error- and type-checking at the C level,
   which is easy to get wrong and hard to test sufficiently.

   However, if module state is not needed in C code, storing it in
   `__dict__` only is a good idea.

If the module state includes `PyObject` pointers, the module object
must hold references to those objects and implement the module-level hooks
`m_traverse`, `m_clear` and `m_free`. These work like
`tp_traverse`, `tp_clear` and `tp_free` of a class. Adding them will
require some work and make the code longer; this is the price for
modules which can be unloaded cleanly.

An example of a module with per-module state is currently available as
[xxlimited](https://github.com/python/cpython/blob/master/Modules/xxlimited.c);
example module initialization shown at the bottom of the file.

### Opt-Out: Limiting to One Module Object per Process

A non-negative `PyModuleDef.m_size` signals that a module supports
multiple interpreters correctly. If this is not yet the case for your
module, you can explicitly make your module loadable only once per
process. For example:

```python
// A process-wide flag
static int loaded = 0;

// Mutex to provide thread safety (only needed for free-threaded Python)
static PyMutex modinit_mutex = {0};

static int
exec_module(PyObject* module)
{
    PyMutex_Lock(&modinit_mutex);
    if (loaded) {
        PyMutex_Unlock(&modinit_mutex);
        PyErr_SetString(PyExc_ImportError,
                        "cannot load module more than once per process");
        return -1;
    }
    loaded = 1;
    PyMutex_Unlock(&modinit_mutex);
    // ... rest of initialization
}
```

If your module's `PyModuleDef.m_clear` function is able to prepare
for future re-initialization, it should clear the `loaded` flag.
In this case, your module won't support multiple instances existing
*concurrently*, but it will, for example, support being loaded after
Python runtime shutdown (`Py_FinalizeEx`) and re-initialization
(`Py_Initialize`).

### Module State Access from Functions

Accessing the state from module-level functions is straightforward.
Functions get the module object as their first argument; for extracting
the state, you can use `PyModule_GetState`:

```python
static PyObject *
func(PyObject *module, PyObject *args)
{
    my_struct *state = (my_struct*)PyModule_GetState(module);
    if (state == NULL) {
        return NULL;
    }
    // ... rest of logic
}
```

**Note:**
   `PyModule_GetState` may return `NULL` without setting an
   exception if there is no module state, i.e. `PyModuleDef.m_size` was
   zero. In your own module, you're in control of `m_size`, so this is
   easy to prevent.

---
Source: Python documentation, https://docs.python.org/3/howto/isolating-extensions.html. Licence: PSF License 2, examples 0BSD.
