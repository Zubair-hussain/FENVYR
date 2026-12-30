# android-cloexec-fopen

`fopen()` should include `e` in their mode string; so `re` would be
valid. This is equivalent to having set `FD_CLOEXEC` on that descriptor.

Examples:

```cpp
fopen("fn", "r");

// becomes

fopen("fn", "re");
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/android/cloexec-fopen.html. Licence: Apache-2.0 with LLVM exceptions.
