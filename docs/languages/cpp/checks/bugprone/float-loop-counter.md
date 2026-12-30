# bugprone-float-loop-counter

Flags `for` loops where the induction expression has a floating-point type.

## References

This check corresponds to the CERT C Coding Standard rule
[FLP30-C. Do not use floating-point variables as loop counters](https://cmu-sei.github.io/secure-coding-standards/sei-cert-c-coding-standard/rules/floating-point-flp/flp30-c/).

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/float-loop-counter.html. Licence: Apache-2.0 with LLVM exceptions.
