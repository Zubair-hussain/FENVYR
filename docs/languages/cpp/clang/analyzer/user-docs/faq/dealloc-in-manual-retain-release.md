# FAQ and How to Deal with Common False Positives: Dealloc in Manual Retain/Release

Q: How do I tell the analyzer that my instance variable does not need to be released in -dealloc under Manual Retain/Release?

If your class only uses an instance variable for part of its lifetime, it may maintain an invariant guaranteeing that the instance variable is always released before -dealloc. In this case, you can silence a warning about a missing release by either adding `assert(_ivar == nil)` or an explicit release `[_ivar release]` (which will be a no-op when the variable is nil) in -dealloc.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/analyzer/user-docs/FAQ.html. Licence: Apache-2.0 with LLVM exceptions.
