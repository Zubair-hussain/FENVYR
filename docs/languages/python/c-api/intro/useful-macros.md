# Introduction: Useful macros

Several useful macros are defined in the Python header files.  Many are
defined closer to where they are useful (for example, `Py_RETURN_NONE`,
`PyMODINIT_FUNC`).
Others of a more general utility are defined here.  This is not necessarily a
complete listing.

**`Py_CAN_START_THREADS`**

   If this macro is defined, then the current system is able to start threads.

   Currently, all systems supported by CPython (per `11`), with the
   exception of some WebAssembly platforms, support starting threads.

   New in version 3.13

**`Py_GETENV(s)`**

   Like `getenv({s})`, but returns `NULL` if `-E` was passed
   on the command line (see `PyConfig.use_environment`).

### Docstring macros

**`PyDoc_STRVAR(name, str)`**

   Creates a variable with name *name* that can be used in docstrings.
   If Python is built without docstrings (`--without-doc-strings`),
   the value will be an empty string.

   Example:

```python
PyDoc_STRVAR(pop_doc, "Remove and return the rightmost element.");

static PyMethodDef deque_methods[] = {
    // ...
    {"pop", (PyCFunction)deque_pop, METH_NOARGS, pop_doc},
    // ...
}
```

   Expands to `PyDoc_VAR({name}) = PyDoc_STR({str})`.

**`PyDoc_STR(str)`**

   Expands to the given input string, or an empty string
   if docstrings are disabled (`--without-doc-strings`).

   Example:

```python
static PyMethodDef pysqlite_row_methods[] = {
    {"keys", (PyCFunction)pysqlite_row_keys, METH_NOARGS,
        PyDoc_STR("Returns the keys of the row.")},
    {NULL, NULL}
};
```

**`PyDoc_VAR(name)`**

   Declares a static character array variable with the given *name*.
   Expands to `static const char {name}[]`

   For example:

```python
PyDoc_VAR(python_doc) = PyDoc_STR(
   "A genus of constricting snakes in the Pythonidae family native "
   "to the tropics and subtropics of the Eastern Hemisphere.");
```

### General utility macros

The following macros are for common tasks not specific to Python.

**`Py_UNUSED(arg)`**

   Use this for unused arguments in a function definition to silence compiler
   warnings. Example: `int func(int a, int Py_UNUSED(b)) { return a; }`.

   New in version 3.4

**`Py_GCC_ATTRIBUTE(name)`**

   Use a GCC attribute *name*, hiding it from compilers that don't support GCC
   attributes (such as MSVC).

   This expands to `__attribute__(({name)})` on a GCC compiler,
   and expands to nothing on compilers that don't support GCC attributes.

#### Numeric utilities

**`Py_ABS(x)`**

   Return the absolute value of `x`.

   The argument may be evaluated more than once.
   Consequently, do not pass an expression with side-effects directly
   to this macro.

   If the result cannot be represented (for example, if `x` has
   `INT_MIN` value for `int` type), the behavior is
   undefined.

   Corresponds roughly to `(({x}) < 0 ? -({x}) : ({x}))`

   New in version 3.3

**`Py_MAX(x, y)`**

             Py_MIN(x, y)

   Return the larger or smaller of the arguments, respectively.

   Any arguments may be evaluated more than once.
   Consequently, do not pass an expression with side-effects directly
   to this macro.

   `Py_MAX` corresponds roughly to
   `((({x}) > ({y})) ? ({x}) : ({y}))`.

   New in version 3.3

**`Py_ARITHMETIC_RIGHT_SHIFT(type, integer, positions)`**

   Similar to `{integer} >> {positions}`, but forces sign extension,
   as the C standard does not define whether a right-shift of a signed
   integer will perform sign extension or a zero-fill.

   *integer* should be any signed integer type.
   *positions* is the number of positions to shift to the right.

   Both *integer* and *positions* can be evaluated more than once;
   consequently, avoid directly passing a function call or some other
   operation with side-effects to this macro. Instead, store the result as a
   variable and then pass it.

   *type* is unused and only kept for backwards compatibility. Historically,
   *type* was used to cast *integer*.

   Changed in version 3.1

      This macro is now valid for all signed integer types, not just those for
      which `unsigned type` is legal. As a result, *type* is no longer
      used.

**`Py_CHARMASK(c)`**

   Argument must be a character or an integer in the range [-128, 127] or [0,
   255].  This macro returns `c` cast to an `unsigned char`.

**`PY_BIG_ENDIAN`**

             PY_LITTLE_ENDIAN

   Constants describing the byte order of the platform that Python was built
   for. Exactly one of them is `1` and the other is `0`.

#### Assertion utilities

**`Py_UNREACHABLE()`**

   Use this when you have a code path that cannot be reached by design.
   For example, in the `default:` clause in a `switch` statement for which
   all possible values are covered in `case` statements.  Use this in places
   where you might be tempted to put an `assert(0)` or `abort()` call.

   In release mode, the macro helps the compiler to optimize the code, and
   avoids a warning about unreachable code.  For example, the macro is
   implemented with `__builtin_unreachable()` on GCC in release mode.

   In debug mode, and on unsupported compilers, the macro expands to a call to
   `Py_FatalError`.

   A use for `Py_UNREACHABLE()` is following a call to a function that
   never returns but that is not declared `_Noreturn`.

   If a code path is very unlikely code but can be reached under exceptional
   case, this macro must not be used.  For example, under low memory condition
   or if a system call returns a value out of the expected range.  In this
   case, it's better to report the error to the caller.  If the error cannot
   be reported to caller, `Py_FatalError` can be used.

   New in version 3.7

**`Py_SAFE_DOWNCAST(value, larger, smaller)`**

   Cast *value* to type *smaller* from type *larger*, validating that no
   information was lost.

   On release builds of Python, this is roughly equivalent to
   `(({smaller}) {value})`
   (in C++, `static_cast<{smaller}>({value})` will be used instead).

   On debug builds (implying that `Py_DEBUG` is defined), this asserts
   that no information was lost with the cast from *larger* to *smaller*.

   *value*, *larger*, and *smaller* may all be evaluated more than once in the
   expression; consequently, do not pass an expression with side-effects
   directly to this macro.

**`Py_BUILD_ASSERT(cond)`**

   Asserts a compile-time condition *cond*, as a statement.
   The build will fail if the condition is false or cannot be evaluated at compile time.

   Corresponds roughly to `static_assert({cond})` on C23 and above.

   For example:

```python
Py_BUILD_ASSERT(sizeof(PyTime_t) == sizeof(int64_t));
```

   New in version 3.3

**`Py_BUILD_ASSERT_EXPR(cond)`**

   Asserts a compile-time condition *cond*, as an expression that evaluates to `0`.
   The build will fail if the condition is false or cannot be evaluated at compile time.

   For example:

```python
#define foo_to_char(foo) \
    ((char *)(foo) + Py_BUILD_ASSERT_EXPR(offsetof(struct foo, string) == 0))
```

   New in version 3.3

#### Type size utilities

**`Py_ARRAY_LENGTH(array)`**

   Compute the length of a statically allocated C array at compile time.

   The *array* argument must be a C array with a size known at compile time.
   Passing an array with an unknown size, such as a heap-allocated array,
   will result in a compilation error on some compilers, or otherwise produce
   incorrect results.

   This is roughly equivalent to:

```python
sizeof(array) / sizeof((array)[0])
```

**`Py_MEMBER_SIZE(type, member)`**

   Return the size of a structure (*type*) *member* in bytes.

   Corresponds roughly to `sizeof((({type} *)NULL)->{member})`.

   New in version 3.6

#### Macro definition utilities

**`Py_FORCE_EXPANSION(X)`**

   This is equivalent to `{X}`, which is useful for token-pasting in
   macros, as macro expansions in *X* are forcefully evaluated by the
   preprocessor.

**`Py_STRINGIFY(x)`**

   Convert `x` to a C string.  For example, `Py_STRINGIFY(123)` returns
   `"123"`.

   New in version 3.4

### Declaration utilities

The following macros can be used in declarations.
They are most useful for defining the C API itself, and have limited use
for extension authors.
Most of them expand to compiler-specific spellings of common extensions
to the C language.

**`Py_ALWAYS_INLINE`**

   Ask the compiler to always inline a static inline function. The compiler can
   ignore it and decide to not inline the function.

   Corresponds to `always_inline` attribute in GCC and `__forceinline`
   in MSVC.

   It can be used to inline performance critical static inline functions when
   building Python in debug mode with function inlining disabled. For example,
   MSC disables function inlining when building in debug mode.

   Marking blindly a static inline function with Py_ALWAYS_INLINE can result in
   worse performances (due to increased code size for example). The compiler is
   usually smarter than the developer for the cost/benefit analysis.

   If Python is `built in debug mode` (if the `Py_DEBUG`
   macro is defined), the `Py_ALWAYS_INLINE` macro does nothing.

   It must be specified before the function return type. Usage:

```python
static inline Py_ALWAYS_INLINE int random(void) { return 4; }
```

   New in version 3.11

**`Py_NO_INLINE`**

   Disable inlining on a function. For example, it reduces the C stack
   consumption: useful on LTO+PGO builds which heavily inline code (see
   `33720`).

   Corresponds to the `noinline` attribute/specification on GCC and MSVC.

   Usage:

```python
Py_NO_INLINE static int random(void) { return 4; }
```

   New in version 3.11

**`Py_DEPRECATED(version)`**

   Use this to declare APIs that were deprecated in a specific CPython version.
   The macro must be placed before the symbol name.

   Example:

```python
Py_DEPRECATED(3.8) PyAPI_FUNC(int) Py_OldFunction(void);
```

   Changed in version 3.8
      MSVC support was added.

**`Py_LOCAL(type)`**

   Declare a function returning the specified *type* using a fast-calling
   qualifier for functions that are local to the current file.
   Semantically, this is equivalent to `static {type}`.

**`Py_LOCAL_INLINE(type)`**

   Equivalent to `Py_LOCAL` but additionally requests the function
   be inlined.

**`Py_LOCAL_SYMBOL`**

   Macro used to declare a symbol as local to the shared library (hidden).
   On supported platforms, it ensures the symbol is not exported.

   On compatible versions of GCC/Clang, it
   expands to `__attribute__((visibility("hidden")))`.

**`Py_EXPORTED_SYMBOL`**

   Macro used to declare a symbol (function or data) as exported.
   On Windows, this expands to `__declspec(dllexport)`.
   On compatible versions of GCC/Clang, it
   expands to `__attribute__((visibility("default")))`.
   This macro is for defining the C API itself; extension modules should not use it.

**`Py_IMPORTED_SYMBOL`**

   Macro used to declare a symbol as imported.
   On Windows, this expands to `__declspec(dllimport)`.
   This macro is for defining the C API itself; extension modules should not use it.

**`PyAPI_FUNC(type)`**

   Macro used by CPython to declare a function as part of the C API.
   Its expansion depends on the platform and build configuration.
   This macro is intended for defining CPython's C API itself;
   extension modules should not use it for their own symbols.

**`PyAPI_DATA(type)`**

   Macro used by CPython to declare a public global variable as part of the C API.
   Its expansion depends on the platform and build configuration.
   This macro is intended for defining CPython's C API itself;
   extension modules should not use it for their own symbols.

### Outdated macros

The following `soft deprecated` macros have been used to features that
have been standardized in C11 (or previous standards).

**`Py_ALIGNED(num)`**

   On some GCC-like compilers, specify alignment to *num* bytes.
   This does nothing on other compilers.

   Use the standard `alignas` specifier rather than this macro.

**`PY_FORMAT_SIZE_T`**

   The `printf` formatting modifier for `size_t`.
   Use `"z"` directly instead.

**`Py_LL(number)`**

             Py_ULL(number)

   Use *number* as a `long long` or `unsigned long long` integer literal,
   respectively.

   Expands to *number* followed by `LL` or `LLU`, respectively, but will
   expand to some compiler-specific suffixes on some older compilers.

   Consider using the C99 standard suffixes `LL` and `LLU` directly.

**`PY_LONG_LONG`**

             PY_INT32_T
             PY_UINT32_T
             PY_INT64_T
             PY_UINT64_T

   Aliases for the types `long long`, `int32_t`,
   `uint32_t`. `int64_t` and `uint64_t`,
   respectively.
   Historically, these types needed compiler-specific extensions.

**`PY_LLONG_MIN`**

             PY_LLONG_MAX
             PY_ULLONG_MAX
             PY_SIZE_MAX

   Aliases for the values `LLONG_MIN`, `LLONG_MAX`,
   `ULLONG_MAX`, and `SIZE_MAX`, respectively.
   Use these standard names instead.

   The required header, `<limits.h>`,
   `is included` in `Python.h`.

**`Py_MEMCPY(dest, src, n)`**

   This is an alias to `memcpy`.

      Use `memcpy` directly instead.

**`Py_UNICODE_SIZE`**

   Size of the `wchar_t` type.
   Use `sizeof(wchar_t)` or `WCHAR_WIDTH/8` instead.

   The required header for the latter, `<limits.h>`,
   `is included` in `Python.h`.

**`Py_UNICODE_WIDE`**

   Defined if `wchar_t` can hold a Unicode character (UCS-4).
   Use `sizeof(wchar_t) >= 4` instead

**`Py_VA_COPY`**

   This is an alias to the C99-standard `va_copy` function.

   Historically, this would use a compiler-specific method to copy a `va_list`.

   Changed in version 3.6
      This is now an alias to `va_copy`.

---
Source: Python documentation, https://docs.python.org/3/c-api/intro.html. Licence: PSF License 2, examples 0BSD.
