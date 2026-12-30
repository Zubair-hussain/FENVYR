# bugprone-command-processor

Flags calls to `system()`, `popen()`, and `_popen()`, which
execute a command processor. It does not flag calls to `system()` with a null
pointer argument, as such a call checks for the presence of a command processor
but does not actually attempt to execute a command.

## References

This check corresponds to the CERT C Coding Standard rule
[ENV33-C. Do not call system()](https://cmu-sei.github.io/secure-coding-standards/sei-cert-c-coding-standard/rules/environment-env/env33-c/).

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/command-processor.html. Licence: Apache-2.0 with LLVM exceptions.
