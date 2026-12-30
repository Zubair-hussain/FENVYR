# Constant Interpreter: Introduction

The bytecode interpreter aims to replace the existing AST traversal-based
evaluator in Clang, improving performance on constructs which are executed
inefficiently by the evaluator. The interpreter is activated by passing
`-fexperimental-new-constant-interpreter` to clang.

Since Clang 23, the bytecode interpreter can also be enabled by default
by passing `-DCLANG_USE_EXPERIMENTAL_CONST_INTERP=ON` to cmake. In
that case, it can be deactivated again via
`-fno-experimental-new-constant-interpreter`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ConstantInterpreter.html. Licence: Apache-2.0 with LLVM exceptions.
