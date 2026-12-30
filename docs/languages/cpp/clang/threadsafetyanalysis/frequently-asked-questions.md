# Thread Safety Analysis: Frequently Asked Questions

(Q) Should I put attributes in the header file, or in the .cc/.cpp/.cxx file?

(A) Attributes are part of the formal interface of a function, and should
always go in the header, where they are visible to anything that includes
the header. Attributes in the `.cpp` file are not visible outside of the
immediate translation unit, which leads to false negatives and false positives.

(Q) "*Mutex is not locked on every path through here?*" What does that mean?

(A) See `conditional_locks`, below.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ThreadSafetyAnalysis.html. Licence: Apache-2.0 with LLVM exceptions.
