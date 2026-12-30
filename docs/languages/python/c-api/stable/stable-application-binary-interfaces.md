# C API and ABI Stability: Stable Application Binary Interfaces

Python's `Stable ABI` allows extensions to be compatible with multiple
versions of Python, without recompilation.

**Note:**

   For simplicity, this document talks about *extensions*, but Stable ABI
   works the same way for all uses of the API – for example, embedding Python.
   When embedding Python on Linux, see `embedding-python-versions`
   for how to link the application and for limitations.

There are two Stable ABIs:

- `abi3`, introduced in Python 3.2, is compatible with
  **non**-`free-threaded` builds of CPython.

- `abi3t`, introduced in Python 3.15, is compatible with
  `free-threaded` builds of CPython.
  It has stricter API limitations than `abi3`.

   New in version 3.15

      `abi3t` was added in `803`

It is possible for an extension to be compiled for *both* `abi3` and
`abi3t` at the same time; the result will be compatible with
both free-threaded and non-free-threaded builds of Python.
Currently, this has no downsides compared to compiling for `abi3t` only.

Each Stable ABI is versioned using the first two numbers of the Python version.
For example, Stable ABI 3.14 corresponds to Python 3.14.
An extension compiled for Stable ABI 3.x is ABI-compatible with Python 3.x
and above.

Extensions that target a stable ABI must only use a limited subset of
the C API. This subset is known as the `Limited API`; its contents
are `listed below`.

On Windows, extensions that use a Stable ABI should be linked against
`python3.dll` rather than a version-specific library such as
`python39.dll`.
This library only exposes the relevant symbols.

On some platforms, Python will look for and load shared library files named
with the `abi3` or `abi3t` tag (for example, `mymodule.abi3.so`).
`Free-threaded` interpreters only recognize the
`abi3t` tag, while non-free-threaded ones will prefer `abi3` but fall back
to `abi3t`.
Thus, extensions compatible with both ABIs should use the `abi3t` tag.

Python does not necessarily check that extensions it loads
have compatible ABI.
Extension authors are encouraged to add a check using the `Py_mod_abi`
slot or the `PyABIInfo_Check` function, but the user
(or their packaging tool) is ultimately responsible for ensuring that,
for example, extensions built for Stable ABI 3.10 are not installed for lower
versions of Python.

All functions in Stable ABI are present as functions in Python's shared
library, not solely as macros.
This makes them usable in languages that don't use the C
preprocessor, including Python's `ctypes`.

### Compiling for Stable ABI

**Note:**

   Build tools (such as, for example, meson-python, scikit-build-core,
   or Setuptools) often have a mechanism for setting macros and synchronizing
   them with extension filenames and other metadata.
   Prefer using such a mechanism, if it exists, over defining the
   macros manually.

   The rest of this section is mainly relevant for tool authors, and for
   people who compile extensions manually.

   **See also:** list of recommended tools in the Python Packaging User Guide

To compile for a Stable ABI, define one or both of the following macros
to the lowest Python version your extension should support, in
`Py_PACK_VERSION` format.
Typically, you should choose a specific value rather than the version of
the Python headers you are compiling against.

The macros must be defined before including `Python.h`.
Since `Py_PACK_VERSION` is not available at this point, you
will need to use the numeric value directly.
For reference, the values for a few recent Python versions are:

When one of the macros is defined, `Python.h` will only expose API that is
compatible with the given Stable ABI -- that is, the
`Limited API` plus some definitions that need to be
visible to the compiler but should not be used directly.
When both are defined, `Python.h` will only expose API compatible with
both Stable ABIs.

**`Py_LIMITED_API`**

   Target `abi3`, that is,
   non-`free-threaded builds` of CPython.
   See `above` for common information.

**`Py_TARGET_ABI3T`**

   Target `abi3t`, that is,
   `free-threaded builds` of CPython.
   See `above` for common information.

   New in version 3.15

Both macros specify a target ABI; the different naming style is due to
backwards compatibility.

**Admonition:** Historical note

   You can also define `Py_LIMITED_API` as `3`. This works the same as
   `0x03020000` (Python 3.2, the version that introduced Stable ABI).

When both are defined, `Python.h` may, or may not, redefine
`Py_LIMITED_API` to match `Py_TARGET_ABI3T`.

On a `free-threaded build` -- that is, when
`Py_GIL_DISABLED` is defined -- `Py_TARGET_ABI3T`
defaults to the value of `Py_LIMITED_API`.
This means that there are two ways to build for both `abi3` and `abi3t`:

- define both `Py_LIMITED_API` and `Py_TARGET_ABI3T`, or
- define only `Py_LIMITED_API` and:

  - on Windows, define `Py_GIL_DISABLED`;
  - on other systems, use the headers of free-threaded build of Python.

### Stable ABI Scope and Performance

The goal for Stable ABI is to allow everything that is possible with the
full C API, but possibly with a performance penalty.
Generally, compatibility with Stable ABI will require some changes to an
extension's source code.

For example, while `PyList_GetItem` is available, its "unsafe" macro
variant `PyList_GET_ITEM` is not.
The macro can be faster because it can rely on version-specific implementation
details of the list object.

For another example, when *not* compiling for Stable ABI, some C API
functions are inlined or replaced by macros.
Compiling for Stable ABI disables this inlining, allowing stability as
Python's data structures are improved, but possibly reducing performance.

By leaving out the `Py_LIMITED_API` or `Py_TARGET_ABI3T`
definition, it is possible to compile Stable-ABI-compatible source
for a version-specific ABI.
A potentially faster version-specific extension can then be distributed
alongside a version compiled for Stable ABI -- a slower but more compatible
fallback.

### Stable ABI Caveats

Note that compiling for Stable ABI is *not* a complete guarantee that code will
be compatible with the expected Python versions.
Stable ABI prevents *ABI* issues, like linker errors due to missing
symbols or data corruption due to changes in structure layouts or function
signatures.
However, other changes in Python can change the *behavior* of extensions.

One issue that the `Py_TARGET_ABI3T` and `Py_LIMITED_API`
macros do not guard against is calling a function with arguments that are
invalid in a lower Python version.
For example, consider a function that starts accepting `NULL` for an
argument. In Python 3.9, `NULL` now selects a default behavior, but in
Python 3.8, the argument will be used directly, causing a `NULL` dereference
and crash. A similar argument works for fields of structs.

For these reasons, we recommend testing an extension with *all* minor Python
versions it supports.

We also recommend reviewing documentation of all used API to check
if it is explicitly part of the Limited API. Even with `Py_LIMITED_API`
defined, a few private declarations are exposed for technical reasons (or
even unintentionally, as bugs).

Also note that while compiling with `Py_LIMITED_API` 3.8 means that the
extension should *load* on Python 3.12, and *compile* with Python 3.12,
the same source will not necessarily compile with `Py_LIMITED_API`
set to 3.12.
In general, parts of the Limited API may be deprecated and removed,
provided that Stable ABI stays stable.

---
Source: Python documentation, https://docs.python.org/3/c-api/stable.html. Licence: PSF License 2, examples 0BSD.
