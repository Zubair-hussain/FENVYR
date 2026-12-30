# Linker-plugin-based LTO

The `-C linker-plugin-lto` flag allows for deferring the LTO optimization
to the actual linking step, which in turn allows for performing
interprocedural optimizations across programming language boundaries if
all the object files being linked were created by LLVM-based toolchains
using the **same** LTO mode: either thin LTO or fat LTO.
The examples would be linking Rust code together with
Clang-compiled C/C++ code and LLVM Flang-compiled Fortran code.

---
Source: The rustc book, https://doc.rust-lang.org/rustc/linker-plugin-lto.html. Licence: MIT or Apache-2.0.
