# bugprone-posix-return

Checks if any calls to `pthread_*` or `posix_*` functions
(except `posix_openpt`) expect negative return values. These functions return
either `0` on success or an `errno` on failure, which is positive only.

Example buggy usage looks like:

```c
if (posix_fadvise(...) < 0) {
```

This will never happen as the return value is always non-negative.
A simple fix could be:

```c
if (posix_fadvise(...) > 0) {
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/posix-return.html. Licence: Apache-2.0 with LLVM exceptions.
