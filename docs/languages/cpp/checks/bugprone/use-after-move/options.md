# bugprone-use-after-move: Options

**`InvalidationFunctions`**

A semicolon-separated list of regular expressions matching names of functions
that cause their first arguments to be invalidated (e.g., closing a handle).
For member functions, the first argument is considered to be the implicit
object argument (`this`). Default value is an empty string.

**`ReinitializationFunctions`**

A semicolon-separated list of regular expressions matching names of functions
that reinitialize the object. For member functions, the implicit object
argument (`*this`) is considered to be reinitialized. For non-member or
static member functions, the first argument is considered to be
reinitialized. Default value is an empty string.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/use-after-move.html. Licence: Apache-2.0 with LLVM exceptions.
