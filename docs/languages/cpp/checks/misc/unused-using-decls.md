# misc-unused-using-decls

Finds unused `using` declarations.

Unused `using` declarations in header files will not be diagnosed
since these using declarations are part of the header's public API.
Allowed header file extensions can be configured via the global
option `HeaderFileExtensions`.

Example:

```cpp
// main.cpp
namespace n { class C; }
using n::C;  // Never actually used.
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/misc/unused-using-decls.html. Licence: Apache-2.0 with LLVM exceptions.
