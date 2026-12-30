# Introduction: Embedding Python

The one important task that only embedders (as opposed to extension writers) of
the Python interpreter have to worry about is the initialization, and possibly
the finalization, of the Python interpreter.  Most functionality of the
interpreter can only be used after the interpreter has been initialized.

The basic initialization function is `Py_Initialize`. This initializes
the table of loaded modules, and creates the fundamental modules
`builtins`, `__main__`, and `sys`.  It also
initializes the module search path (`sys.path`).

`Py_Initialize` does not set the "script argument list"  (`sys.argv`).
If this variable is needed by Python code that will be executed later, setting
`PyConfig.argv` and `PyConfig.parse_argv` must be set: see
`Python Initialization Configuration`.

On most systems (in particular, on Unix and Windows, although the details are
slightly different), `Py_Initialize` calculates the module search path
based upon its best guess for the location of the standard Python interpreter
executable, assuming that the Python library is found in a fixed location
relative to the Python interpreter executable.  In particular, it looks for a
directory named `lib/python{X.Y}` relative to the parent directory
where the executable named `python` is found on the shell command search
path (the environment variable `PATH`).

For instance, if the Python executable is found in
`/usr/local/bin/python`, it will assume that the libraries are in
`/usr/local/lib/python{X.Y}`.  (In fact, this particular path is also
the "fallback" location, used when no executable file named `python` is
found along `PATH`.)  The user can override this behavior by setting the
environment variable `PYTHONHOME`, or insert additional directories in
front of the standard path by setting `PYTHONPATH`.

The embedding application can steer the search by setting
`PyConfig.program_name` *before* calling
`Py_InitializeFromConfig`. Note that
`PYTHONHOME` still overrides this and `PYTHONPATH` is still
inserted in front of the standard path.

Sometimes, it is desirable to "uninitialize" Python.  For instance,  the
application may want to start over (make another call to
`Py_Initialize`) or the application is simply done with its  use of
Python and wants to free memory allocated by Python.  This can be accomplished
by calling `Py_FinalizeEx`.  The function `Py_IsInitialized` returns
true if Python is currently in the initialized state.  More information about
these functions is given in a later chapter. Notice that `Py_FinalizeEx`
does *not* free all memory allocated by the Python interpreter, e.g. memory
allocated by extension modules currently cannot be released.

---
Source: Python documentation, https://docs.python.org/3/c-api/intro.html. Licence: PSF License 2, examples 0BSD.
