# android-cloexec-inotify-init1

`inotify_init1()` should include `IN_CLOEXEC` in its type argument
to avoid the file descriptor leakage. Without this flag, an opened
sensitive file would remain open across a fork+exec to a
lower-privileged SELinux domain.

Examples:

```cpp
inotify_init1(IN_NONBLOCK);

// becomes

inotify_init1(IN_NONBLOCK | IN_CLOEXEC);
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/android/cloexec-inotify-init1.html. Licence: Apache-2.0 with LLVM exceptions.
