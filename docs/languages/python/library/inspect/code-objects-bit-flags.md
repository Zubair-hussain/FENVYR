# inspect --- Inspect live objects: Code Objects Bit Flags

Python code objects have a `codeobject.co_flags` attribute,
which is a bitmap of the following flags:

**`CO_OPTIMIZED`**

   The code object is optimized, using fast locals.

**`CO_NEWLOCALS`**

   If set, a new dict will be created for the frame's `frame.f_locals`
   when the code object is executed.

**`CO_VARARGS`**

   The code object has a variable positional parameter (`*args`-like).

**`CO_VARKEYWORDS`**

   The code object has a variable keyword parameter (`**kwargs`-like).

**`CO_NESTED`**

   The flag is set when the code object is a nested function.

**`CO_GENERATOR`**

   The flag is set when the code object is a generator function, i.e.
   a generator object is returned when the code object is executed.

**`CO_COROUTINE`**

   The flag is set when the code object is a coroutine function.
   When the code object is executed it returns a coroutine object.
   See `492` for more details.

   New in version 3.5

**`CO_ITERABLE_COROUTINE`**

   The flag is used to transform generators into generator-based
   coroutines.  Generator objects with this flag can be used in
   `await` expression, and can `yield from` coroutine objects.
   See `492` for more details.

   New in version 3.5

**`CO_ASYNC_GENERATOR`**

   The flag is set when the code object is an asynchronous generator
   function.  When the code object is executed it returns an
   asynchronous generator object.  See `525` for more details.

   New in version 3.6

**`CO_HAS_DOCSTRING`**

   The flag is set when there is a docstring for the code object in
   the source code. If set, it will be the first item in
   `codeobject.co_consts`.

   New in version 3.14

**`CO_METHOD`**

   The flag is set when the code object is a function defined in class
   scope.

   New in version 3.14

**Note:**
   The flags are specific to CPython, and may not be defined in other
   Python implementations.  Furthermore, the flags are an implementation
   detail, and can be removed or deprecated in future Python releases.
   It's recommended to use public APIs from the `inspect` module
   for any introspection needs.

---
Source: Python documentation, https://docs.python.org/3/library/inspect.html. Licence: PSF License 2, examples 0BSD.
