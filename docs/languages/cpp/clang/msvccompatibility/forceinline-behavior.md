# MSVC compatibility: \_\_forceinline behavior

`__forceinline` behaves like `[[clang::always_inline]]`.
Inlining is always attempted regardless of optimization level.

This differs from MSVC where `__forceinline` is only respected once inline expansion is enabled
which allows any function marked implicitly or explicitly `inline` or `__forceinline` to be expanded.
Therefore functions marked `__forceinline` will be expanded when the optimization level is `/Od` unlike
MSVC where `__forceinline` will not be expanded under `/Od`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/MSVCCompatibility.html. Licence: Apache-2.0 with LLVM exceptions.
