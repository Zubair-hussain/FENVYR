# Overview

Clang Tools are standalone command line (and potentially GUI) tools
designed for use by C++ developers who are already using and enjoying
Clang as their compiler. These tools provide developer-oriented
functionality such as fast syntax checking, automatic formatting,
refactoring, etc.

Only a couple of the most basic and fundamental tools are kept in the
primary Clang tree. The rest of the tools are kept in a separate
directory tree, [clang-tools-extra](https://github.com/llvm/llvm-project/tree/main/clang-tools-extra).

This document describes a high-level overview of the organization of
Clang Tools within the project as well as giving an introduction to some
of the more important tools. However, it should be noted that this
document is currently focused on Clang and Clang Tool developers, not on
end users of these tools.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangTools.html. Licence: Apache-2.0 with LLVM exceptions.
