# modernize-avoid-setjmp-longjmp

Flags all call expressions involving `setjmp()` and
`longjmp()` in C++ code.

Exception handling with `throw` and `catch` should be used instead.

## References

This check corresponds to the CERT C++ Coding Standard rule
[ERR52-CPP. Do not use setjmp() or longjmp()](https://cmu-sei.github.io/secure-coding-standards/sei-cert-cpp-coding-standard/rules/exceptions-and-error-handling-err/err52-cpp/).

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/modernize/avoid-setjmp-longjmp.html. Licence: Apache-2.0 with LLVM exceptions.
