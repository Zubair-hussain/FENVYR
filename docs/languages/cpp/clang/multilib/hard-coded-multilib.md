# Multilib: Hard-coded Multilib

The available libraries can be hard-coded in Clang. Typically this is done
using the `MultilibBuilder` interface in
`clang/include/clang/Driver/MultilibBuilder.h`.
There are many examples of this in `lib/Driver/ToolChains/Gnu.cpp`.
The remainder of this document will not focus on this type of multilib.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/Multilib.html. Licence: Apache-2.0 with LLVM exceptions.
