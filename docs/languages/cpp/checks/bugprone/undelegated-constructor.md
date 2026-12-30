# bugprone-undelegated-constructor

Finds creation of temporary objects in constructors that look like a
function call to another constructor of the same class.

The user most likely meant to use a delegating constructor or base class
initializer.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/undelegated-constructor.html. Licence: Apache-2.0 with LLVM exceptions.
