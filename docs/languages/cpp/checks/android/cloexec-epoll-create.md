# android-cloexec-epoll-create

The usage of `epoll_create()` is not recommended, it's better to use
`epoll_create1()`, which allows close-on-exec.

Examples:

```cpp
epoll_create(size);

// becomes

epoll_create1(EPOLL_CLOEXEC);
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/android/cloexec-epoll-create.html. Licence: Apache-2.0 with LLVM exceptions.
