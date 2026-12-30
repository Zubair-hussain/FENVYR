# misc-static-assert

`cert-dcl03-c` redirects here as an alias for this check.

Replaces `assert()` with `static_assert()` if the condition is evaluable
at compile time.

The condition of `static_assert()` is evaluated at compile time which is
safer and more efficient.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/misc/static-assert.html. Licence: Apache-2.0 with LLVM exceptions.
