# ConcurrencySanitizer: Limitations

- CSan is probabilistic. It detects races that overlap a sampled observation
  window rather than proving that a program is race-free.
- CSan does not implement ThreadSanitizer's happens-before model, lock-order
  analysis, thread history, or synchronization diagnostics.
- CSan cannot be combined with several other full sanitizers, including
  ThreadSanitizer and AddressSanitizer.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ConcurrencySanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
