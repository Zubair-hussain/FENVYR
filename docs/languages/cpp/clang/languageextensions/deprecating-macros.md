# Clang Language Extensions: Deprecating Macros

Clang supports the pragma `#pragma clang deprecated`, which can be used to
provide deprecation warnings for macro uses. For example:

```c
#define MIN(x, y) x < y ? x : y
#pragma clang deprecated(MIN, "use std::min instead")

int min(int a, int b) {
  return MIN(a, b); // warning: MIN is deprecated: use std::min instead
}
```

`#pragma clang deprecated` should be preferred for this purpose over
`#pragma GCC warning` because the warning can be controlled with
`-Wdeprecated`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.
