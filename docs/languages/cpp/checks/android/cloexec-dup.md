# android-cloexec-dup

The usage of `dup()` is not recommended, it's better to use `fcntl()`,
which can set the close-on-exec flag. Otherwise, an opened sensitive file would
remain open across a fork+exec to a lower-privileged SELinux domain.

Examples:

```cpp
int fd = dup(oldfd);

// becomes

int fd = fcntl(oldfd, F_DUPFD_CLOEXEC);
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/android/cloexec-dup.html. Licence: Apache-2.0 with LLVM exceptions.
