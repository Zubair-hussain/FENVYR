# Interpreter initialization and finalization: Initializing and finalizing the interpreter

**`void Py_Initialize()`**

   Initialize the Python interpreter.  In an application embedding Python,
   this should be called before using any other Python/C API functions; see
   `Before Python Initialization` for the few exceptions.

   This initializes the table of loaded modules (`sys.modules`), and creates
   the fundamental modules `builtins`, `__main__` and `sys`.
   It also initializes the module search path (`sys.path`). It does not set
   `sys.argv`; use the `Python Initialization Configuration`
   API for that. This is a no-op when called for a second time (without calling
   `Py_FinalizeEx` first).  There is no return value; it is a fatal
   error if the initialization fails.

   Use `Py_InitializeFromConfig` to customize the
   `Python Initialization Configuration`.

   **Note:**
      On Windows, changes the console mode from `O_TEXT` to `O_BINARY`,
      which will also affect non-Python uses of the console using the C Runtime.

**`void Py_InitializeEx(int initsigs)`**

   This function works like `Py_Initialize` if *initsigs* is `1`. If
   *initsigs* is `0`, it skips initialization registration of signal handlers,
   which may be useful when CPython is embedded as part of a larger application.

   Use `Py_InitializeFromConfig` to customize the
   `Python Initialization Configuration`.

**`PyStatus Py_InitializeFromConfig(const PyConfig *config)`**

   Initialize Python from *config* configuration, as described in
   `init-from-config`.

   See the `init-config` section for details on pre-initializing the
   interpreter, populating the runtime configuration structure, and querying
   the returned status structure.

   Changed in version 3.16
      The function no longer returns an exit code if a command line option
      wants to exit Python. Instead, the option is processed in
      `Py_RunMain`.

**`int Py_IsInitialized()`**

   Return true (nonzero) when the Python interpreter has been initialized, false
   (zero) if not.  After `Py_FinalizeEx` is called, this returns false until
   `Py_Initialize` is called again.

   Changed in version 3.15
      This function no longer returns true until initialization has fully
      completed, including import of the `site` module.  Previously it
      could return true while `Py_Initialize` was still running.

**`int Py_IsFinalizing()`**

   Return true (non-zero) if the main Python interpreter is
   `shutting down`. Return false (zero) otherwise.

   New in version 3.13

**`int Py_FinalizeEx()`**

   Undo all initializations made by `Py_Initialize` and subsequent use of
   Python/C API functions, and destroy all sub-interpreters (see
   `Py_NewInterpreter` below) that were created and not yet destroyed since
   the last call to `Py_Initialize`.  This is a no-op when called for a second
   time (without calling `Py_Initialize` again first).

   Since this is the reverse of `Py_Initialize`, it should be called
   in the same thread with the same interpreter active.  That means
   the main thread and the main interpreter.
   This should never be called while `Py_RunMain` is running.

   Normally the return value is `0`.
   If there were errors during finalization (flushing buffered data),
   `-1` is returned.

   Note that Python will do a best effort at freeing all memory allocated by the Python
   interpreter.  Therefore, any C-Extension should make sure to correctly clean up all
   of the previously allocated PyObjects before using them in subsequent calls to
   `Py_Initialize`.  Otherwise it could introduce vulnerabilities and incorrect
   behavior.

   This function is provided for a number of reasons.  An embedding application
   might want to restart Python without having to restart the application itself.
   An application that has loaded the Python interpreter from a dynamically
   loadable library (or DLL) might want to free all memory allocated by Python
   before unloading the DLL. During a hunt for memory leaks in an application a
   developer might want to free all memory allocated by Python before exiting from
   the application.

   **Bugs and caveats:** The destruction of modules and objects in modules is done
   in random order; this may cause destructors (`object.__del__` methods) to fail
   when they depend on other objects (even functions) or modules.  Dynamically
   loaded extension modules loaded by Python are not unloaded.  Small amounts of
   memory allocated by the Python interpreter may not be freed (if you find a leak,
   please report it).  Memory tied up in circular references between objects is not
   freed.  Interned strings will all be deallocated regardless of their reference count.
   Some memory allocated by extension modules may not be freed.  Some extensions may not
   work properly if their initialization routine is called more than once; this can
   happen if an application calls `Py_Initialize` and `Py_FinalizeEx`
   more than once.  `Py_FinalizeEx` must not be called recursively from
   within itself.  Therefore, it must not be called by any code that may be run
   as part of the interpreter shutdown process, such as `atexit`
   handlers, object finalizers, or any code that may be run while flushing the
   stdout and stderr files.

   New in version 3.6

**`void Py_Finalize()`**

   This is a backwards-compatible version of `Py_FinalizeEx` that
   disregards the return value.

**`int Py_BytesMain(int argc, char **argv)`**

   Similar to `Py_Main` but *argv* is an array of bytes strings,
   allowing the calling application to delegate the text decoding step to
   the CPython runtime.

   New in version 3.8

**`int Py_Main(int argc, wchar_t **argv)`**

   The main program for the standard interpreter, encapsulating a full
   initialization/finalization cycle, as well as additional
   behaviour to implement reading configurations settings from the environment
   and command line, and then executing `__main__` in accordance with
   `using-on-cmdline`.

   This is made available for programs which wish to support the full CPython
   command line interface, rather than just embedding a Python runtime in a
   larger application.

   The *argc* and *argv* parameters are similar to those which are passed to a
   C program's `main` function, except that the *argv* entries are first
   converted to `wchar_t` using `Py_DecodeLocale`. It is also
   important to note that the argument list entries may be modified to point to
   strings other than those passed in (however, the contents of the strings
   pointed to by the argument list are not modified).

   The return value is `2` if the argument list does not represent a valid
   Python command line, and otherwise the same as `Py_RunMain`.

   In terms of the CPython runtime configuration APIs documented in the
   `runtime configuration` section (and without accounting
   for error handling), `Py_Main` is approximately equivalent to:

```python
PyConfig config;
PyConfig_InitPythonConfig(&config);
PyConfig_SetArgv(&config, argc, argv);
Py_InitializeFromConfig(&config);
PyConfig_Clear(&config);

Py_RunMain();
```

   In normal usage, an embedding application will call this function
   *instead* of calling `Py_Initialize`, `Py_InitializeEx` or
   `Py_InitializeFromConfig` directly, and all settings will be applied
   as described elsewhere in this documentation. If this function is instead
   called *after* a preceding runtime initialization API call, then exactly
   which environmental and command line configuration settings will be updated
   is version dependent (as it depends on which settings correctly support
   being modified after they have already been set once when the runtime was
   first initialized).

**`int Py_FrozenMain(int argc, char **argv)`**

   The main program for a "frozen" Python program (an executable that embeds
   the interpreter together with the bytecode of the program's modules, as
   produced by the `freeze` utility; see `Tools/freeze`).

   This function initializes the interpreter, imports the frozen module named
   `__main__`, and finalizes the interpreter.
   The frozen modules must have been registered in
   `PyImport_FrozenModules` before calling this function;
   it is a fatal error if `__main__` is not among them.

   *argc* and *argv* are byte strings like the arguments of a C program's
   `main` function, and are passed to the interpreter with
   `PyConfig_SetBytesArgv`.
   Unlike `Py_Main`, the arguments are not parsed as Python command
   line options (`PyConfig.parse_argv` is `0`), so all of them
   are made available to the program in `sys.argv`.
   Apart from that, the interpreter uses the
   `Python Configuration`, so environment variables
   such as `PYTHONPATH` are honored.
   Warnings about the path configuration
   (`PyConfig.pathconfig_warnings`) are suppressed.
   If `PYTHONINSPECT` is set and standard input is a terminal, an
   interactive prompt is run after `__main__` has finished, as with the

   Return `0` if `__main__` ran without an unhandled exception, `1`
   otherwise, and `120` if finalizing the interpreter failed (see
   `Py_FinalizeEx`).
   An unhandled `SystemExit` terminates the process.
   If the interpreter cannot be initialized, the process exits via
   `Py_ExitStatusException`.

   On Windows, this function is not exported by the Python DLL.
   The `freeze` utility compiles `Python/frozenmain.c` into the
   frozen program instead, together with the Windows-specific hooks that the
   function requires.

**`int Py_RunMain(void)`**

   Executes the main module in a fully configured CPython runtime.

   Executes the command (`PyConfig.run_command`), the script
   (`PyConfig.run_filename`) or the module
   (`PyConfig.run_module`) specified on the command line or in the
   configuration. If none of these values are set, runs the interactive Python
   prompt (REPL) using the `__main__` module's global namespace.

   If `PyConfig.inspect` is not set (the default), the return value
   will be `0` if the interpreter exits normally (that is, without raising
   an exception), the exit status of an unhandled `SystemExit`, or `1`
   for any other unhandled exception.

   If `PyConfig.inspect` is set (such as when the `-i` option
   is used), rather than returning when the interpreter exits, execution will
   instead resume in an interactive Python prompt (REPL) using the `__main__`
   module's global namespace. If the interpreter exited with an exception, it
   is immediately raised in the REPL session. The function return value is
   then determined by the way the *REPL session* terminates: `0`, `1`, or
   the status of a `SystemExit`, as specified above.

   This function always finalizes the Python interpreter before it returns.

   See `Python Configuration` for an example of a
   customized Python that always runs in isolated mode using
   `Py_RunMain`.

**`int PyUnstable_AtExit(PyInterpreterState *interp, void (*func)(void *), void *data)`**

   Register an `atexit` callback for the target interpreter *interp*.
   This is similar to `Py_AtExit`, but takes an explicit interpreter and
   data pointer for the callback.

   There must be an `attached thread state` for *interp*.

   New in version 3.13

---
Source: Python documentation, https://docs.python.org/3/c-api/interp-lifecycle.html. Licence: PSF License 2, examples 0BSD.
