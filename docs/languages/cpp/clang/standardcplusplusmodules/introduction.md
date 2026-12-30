# Standard C++ Modules: Introduction

The term `module` is ambiguous, as it is used to mean multiple things in
Clang. For Clang users, a module may refer to an `Objective-C Module`,
`Clang Module` (also called a `Clang Header Module`) or a
`C++20 Module` (or a `Standard C++ Module`). The implementation of all
these kinds of modules in Clang shares a lot of code, but from the perspective
of users their semantics and command line interfaces are very different. This
document is an introduction to the use of C++20 modules in Clang. In the
remainder of this document, the term `module` will refer to Standard C++20
modules and the term `Clang module` will refer to the Clang Modules
extension.

In terms of the C++ Standard, modules consist of two components: "Named
Modules" or "Header Units". This document covers both.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/StandardCPlusPlusModules.html. Licence: Apache-2.0 with LLVM exceptions.
