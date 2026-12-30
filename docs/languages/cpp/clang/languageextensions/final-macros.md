# Clang Language Extensions: Final Macros

Clang supports the pragma `#pragma clang final`, which can be used to
mark macros as final, meaning they cannot be undef'd or re-defined. For example:

```c
#define FINAL_MACRO 1
#pragma clang final(FINAL_MACRO)

#define FINAL_MACRO // warning: FINAL_MACRO is marked final and should not be redefined
#undef FINAL_MACRO  // warning: FINAL_MACRO is marked final and should not be undefined
```

This is useful for enforcing system-provided macros that should not be altered
in user headers or code. This is controlled by `-Wpedantic-macros`. Final
macros will always warn on redefinition, including situations with identical
bodies and in system headers.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.
