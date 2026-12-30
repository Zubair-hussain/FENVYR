# Multilib: Restrictions

Despite the name, multilib is used to locate both `include` and `lib`
directories. Therefore it is important that consistent options are passed to
the Clang driver when both compiling and linking. Otherwise inconsistent
`include` and `lib` directories may be used, and the results will be
undefined.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/Multilib.html. Licence: Apache-2.0 with LLVM exceptions.
