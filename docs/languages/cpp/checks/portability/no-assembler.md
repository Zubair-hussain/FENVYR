# portability-no-assembler

Checks for assembler statements. Use of inline assembly should be avoided
since it ties to a specific CPU architecture and syntax making code that
uses it non-portable across platforms.

```cpp
asm("mov al, 2");  // warning: do not use assembler statements
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/portability/no-assembler.html. Licence: Apache-2.0 with LLVM exceptions.
