# android-cloexec-creat

The usage of `creat()` is not recommended, it's better to use `open()`.

Examples:

```cpp
int fd = creat(path, mode);

// becomes

int fd = open(path, O_WRONLY | O_CREAT | O_TRUNC | O_CLOEXEC, mode);
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/android/cloexec-creat.html. Licence: Apache-2.0 with LLVM exceptions.
