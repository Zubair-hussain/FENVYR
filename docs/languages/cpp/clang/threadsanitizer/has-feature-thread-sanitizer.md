# ThreadSanitizer: __has_feature(thread_sanitizer)

In some cases one may need to execute different code depending on whether
ThreadSanitizer is enabled.
`__has_feature` can be used for
this purpose.

```c
#if defined(__has_feature)
#  if __has_feature(thread_sanitizer)
// code that builds only under ThreadSanitizer
#  endif
#endif
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ThreadSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
