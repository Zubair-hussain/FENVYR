# bugprone-copy-constructor-mutates-argument

Finds assignments to the copied object and its direct or indirect members
in copy constructors and copy assignment operators.

This check corresponds to the CERT C Coding Standard rule
[OOP58-CPP. Copy operations must not mutate the source object](https://cmu-sei.github.io/secure-coding-standards/sei-cert-cpp-coding-standard/rules/object-oriented-programming-oop/oop58-cpp/).

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/copy-constructor-mutates-argument.html. Licence: Apache-2.0 with LLVM exceptions.
