# LeakSanitizer: Introduction

LeakSanitizer is a run-time memory leak detector. It can be combined with
`AddressSanitizer` to get both memory error and leak detection, or
used in a stand-alone mode. LSan adds almost no performance overhead
until the very end of the process, at which point there is an extra leak
detection phase.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LeakSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
