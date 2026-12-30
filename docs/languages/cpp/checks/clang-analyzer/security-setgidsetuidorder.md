# clang-analyzer-security.SetgidSetuidOrder

Warn on possible reversed order of 'setgid(getgid()))' and 'setuid(getuid())'
(CERT: POS36-C).

The clang-analyzer-security.SetgidSetuidOrder check is an alias of
Clang Static Analyzer security.SetgidSetuidOrder.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/clang-analyzer/security.SetgidSetuidOrder.html. Licence: Apache-2.0 with LLVM exceptions.
