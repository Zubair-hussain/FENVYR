# concurrent.interpreters --- Multiple interpreters in the same process

**`concurrent.interpreters`**

New in version 3.14

**Source code:** `Lib/concurrent/interpreters`

--------------

The `concurrent.interpreters` module constructs higher-level
interfaces on top of the lower level `_interpreters` module.

The module is primarily meant to provide a basic API for managing
interpreters (AKA "subinterpreters") and running things in them.
Running mostly involves switching to an interpreter (in the current
thread) and calling a function in that execution context.

For concurrency, interpreters themselves (and this module) don't
provide much more than isolation, which on its own isn't useful.
Actual concurrency is available separately through
`threads` -- see below <interp-concurrency_>.

**See also:**

   `concurrent.futures.InterpreterPoolExecutor`
      Combines threads with interpreters in a familiar interface.

   `isolating-extensions-howto`
      How to update an extension module to support multiple interpreters.

   `554`

   `734`

   `684`

---
Source: Python documentation, https://docs.python.org/3/library/concurrent.interpreters.html. Licence: PSF License 2, examples 0BSD.
