# ConcurrencySanitizer: Introduction

ConcurrencySanitizer (CSan) is a data race detector for CPU and GPU programs.
It consists of an LLVM instrumentation pass and run-time libraries in
compiler-rt.

Unlike ThreadSanitizer, CSan does not maintain a happens-before model or shadow
state for every memory location. Memory accesses are sampled at random and
stalled to detect unordered accesses. Importantly, this method has **no false
positives** and **fixed memory overhead.** However, the probabilistic nature
means that many runs are required to state confidently that the application is
not racy.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ConcurrencySanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
