# FAQ and How to Deal with Common False Positives: Excluding Code from Analysis

Q: How can I selectively exclude code the analyzer examines?

When the static analyzer is using clang to parse source files, it implicitly defines the preprocessor macro `__clang_analyzer__`. One can use this macro to selectively exclude code the analyzer examines. Here is an example:

```c
#ifndef __clang_analyzer__
// Code not to be analyzed
#endif
```

This usage is discouraged because it makes the code dead to the analyzer from now on. Instead, we prefer that users file bugs against the analyzer when it flags false positives.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/analyzer/user-docs/FAQ.html. Licence: Apache-2.0 with LLVM exceptions.
