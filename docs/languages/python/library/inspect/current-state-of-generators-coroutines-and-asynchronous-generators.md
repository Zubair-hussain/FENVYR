# inspect --- Inspect live objects: Current State of Generators, Coroutines, and Asynchronous Generators

When implementing coroutine schedulers and for other advanced uses of
generators, it is useful to determine whether a generator is currently
executing, is waiting to start or resume or execution, or has already
terminated. `getgeneratorstate` allows the current state of a
generator to be determined easily.

**`getgeneratorstate(generator)`**

   Get current state of a generator-iterator.

   Possible states are:

   * GEN_CREATED: Waiting to start execution.
   * GEN_RUNNING: Currently being executed by the interpreter.
   * GEN_SUSPENDED: Currently suspended at a yield expression.
   * GEN_CLOSED: Execution has completed.

   New in version 3.2

**`getcoroutinestate(coroutine)`**

   Get current state of a coroutine object.  The function is intended to be
   used with coroutine objects created by `async def` functions, but
   will accept any coroutine-like object that has `cr_running` and
   `cr_frame` attributes.

   Possible states are:

   * CORO_CREATED: Waiting to start execution.
   * CORO_RUNNING: Currently being executed by the interpreter.
   * CORO_SUSPENDED: Currently suspended at an await expression.
   * CORO_CLOSED: Execution has completed.

   New in version 3.5

**`getasyncgenstate(agen)`**

   Get current state of an asynchronous generator object.  The function is
   intended to be used with asynchronous iterator objects created by
   `async def` functions which use the `yield` statement,
   but will accept any asynchronous generator-like object that has
   `ag_running` and `ag_frame` attributes.

   Possible states are:

   * AGEN_CREATED: Waiting to start execution.
   * AGEN_RUNNING: Currently being executed by the interpreter.
   * AGEN_SUSPENDED: Currently suspended at a yield expression.
   * AGEN_CLOSED: Execution has completed.

   New in version 3.12

**`AGA_CREATED`**

          AGA_RUNNING
          AGA_CLOSED

   The `aga_state` attribute of an asynchronous generator awaitable has
   three possible values.

   - `AGA_CREATED` means the awaitable has not started yet.
   - `AGA_RUNNING` means the awaitable is active, even while the generator
     is suspended at an `await` expression.
   - `AGA_CLOSED` means the awaitable has finished or been closed.

   New in version 3.16

The current internal state of the generator can also be queried. This is
mostly useful for testing purposes, to ensure that internal state is being
updated as expected:

**`getgeneratorlocals(generator)`**

   Get the mapping of live local variables in *generator* to their current
   values.  A dictionary is returned that maps from variable names to values.
   This is the equivalent of calling `locals` in the body of the
   generator, and all the same caveats apply.

   If *generator* is a `generator` with no currently associated frame,
   then an empty dictionary is returned.  `TypeError` is raised if
   *generator* is not a Python generator object.

   **CPython detail:**

      This function relies on the generator exposing a Python stack frame
      for introspection, which isn't guaranteed to be the case in all
      implementations of Python. In such cases, this function will always
      return an empty dictionary.

   New in version 3.3

**`getcoroutinelocals(coroutine)`**

   This function is analogous to `inspect.getgeneratorlocals`, but
   works for coroutine objects created by `async def` functions.

   New in version 3.5

**`getasyncgenlocals(agen)`**

   This function is analogous to `inspect.getgeneratorlocals`, but
   works for asynchronous generator objects created by `async def`
   functions which use the `yield` statement.

   New in version 3.12

---
Source: Python documentation, https://docs.python.org/3/library/inspect.html. Licence: PSF License 2, examples 0BSD.
