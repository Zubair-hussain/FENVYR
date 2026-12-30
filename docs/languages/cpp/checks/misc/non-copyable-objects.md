# misc-non-copyable-objects

`cert-fio38-c` redirects here as an alias for this check.

Flags dereferences and non-pointer declarations of objects that are
not meant to be passed by value, such as C FILE objects or POSIX
`pthread_mutex_t` objects.

## References

This check corresponds to CERT C++ Coding Standard rule [FIO38-C. Do not copy a FILE object](https://cmu-sei.github.io/secure-coding-standards/sei-cert-c-coding-standard/rules/input-output-fio/fio38-c/).

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/misc/non-copyable-objects.html. Licence: Apache-2.0 with LLVM exceptions.
