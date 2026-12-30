# Assembling a Complete Toolchain: Introduction

Clang is only one component in a complete tool chain for C family
programming languages. In order to assemble a complete toolchain,
additional tools and runtime libraries are required. Clang is designed
to interoperate with existing tools and libraries for its target
platforms, and the LLVM project provides alternatives for a number
of these components.

This document describes the required and optional components in a
complete toolchain, where to find them, and the supported versions
and limitations of each option.

**Warning:** This document currently describes Clang configurations on POSIX-like
operating systems with the GCC-compatible `clang` driver. When
targeting Windows with the MSVC-compatible `clang-cl` driver, some
of the details are different.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/Toolchain.html. Licence: Apache-2.0 with LLVM exceptions.
