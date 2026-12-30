# Code Objects: Code Object Flags

Code objects contain a bit-field of flags, which can be retrieved as the
`codeobject.co_flags` Python attribute (for example using
`PyObject_GetAttrString`), and set using a *flags* argument to
`PyUnstable_Code_New` and similar functions.

Flags whose names start with `CO_FUTURE_` correspond to features normally
selectable by `future statements`. These flags can be used in
`PyCompilerFlags.cf_flags`.
Note that many `CO_FUTURE_` flags are mandatory in current versions of
Python, and setting them has no effect.

The following flags are available.
For their meaning, see the linked documentation of their Python equivalents.

   * * Flag
     * Meaning
   * * .. c:macro:: CO_OPTIMIZED
     * `inspect.CO_OPTIMIZED`
   * * .. c:macro:: CO_NEWLOCALS
     * `inspect.CO_NEWLOCALS`
   * * .. c:macro:: CO_VARARGS
     * `inspect.CO_VARARGS`
   * * .. c:macro:: CO_VARKEYWORDS
     * `inspect.CO_VARKEYWORDS`
   * * .. c:macro:: CO_NESTED
     * `inspect.CO_NESTED`
   * * .. c:macro:: CO_GENERATOR
     * `inspect.CO_GENERATOR`
   * * .. c:macro:: CO_COROUTINE
     * `inspect.CO_COROUTINE`
   * * .. c:macro:: CO_ITERABLE_COROUTINE
     * `inspect.CO_ITERABLE_COROUTINE`
   * * .. c:macro:: CO_ASYNC_GENERATOR
     * `inspect.CO_ASYNC_GENERATOR`
   * * .. c:macro:: CO_HAS_DOCSTRING
     * `inspect.CO_HAS_DOCSTRING`
   * * .. c:macro:: CO_METHOD
     * `inspect.CO_METHOD`

   * * .. c:macro:: CO_FUTURE_DIVISION
     * no effect (`__future__.division`)
   * * .. c:macro:: CO_FUTURE_ABSOLUTE_IMPORT
     * no effect (`__future__.absolute_import`)
   * * .. c:macro:: CO_FUTURE_WITH_STATEMENT
     * no effect (`__future__.with_statement`)
   * * .. c:macro:: CO_FUTURE_PRINT_FUNCTION
     * no effect (`__future__.print_function`)
   * * .. c:macro:: CO_FUTURE_UNICODE_LITERALS
     * no effect (`__future__.unicode_literals`)
   * * .. c:macro:: CO_FUTURE_GENERATOR_STOP
     * no effect (`__future__.generator_stop`)
   * * .. c:macro:: CO_FUTURE_ANNOTATIONS
     * `__future__.annotations`

---
Source: Python documentation, https://docs.python.org/3/c-api/code.html. Licence: PSF License 2, examples 0BSD.
