# Clang Compiler User's Manual: Introduction

The Clang Compiler is an open-source compiler for the C family of
programming languages, aiming to be the best-in-class implementation of
these languages. Clang builds on the LLVM optimizer and code generator,
allowing it to provide high-quality optimization and code generation
support for many targets. For more general information, please see the
[Clang Web Site](https://clang.llvm.org) or the [LLVM Web
Site](https://llvm.org).

This document describes important notes about using Clang as a compiler
for an end-user, documenting the supported features, command line
options, etc. If you are interested in using Clang to build a tool that
processes code, please see `InternalsManual`. If you are interested in the
[Clang Static Analyzer](https://clang-analyzer.llvm.org), please see its web
page.

Clang is one component in a complete toolchain for C family languages.
A separate document describes the other pieces necessary to
`assemble a complete toolchain`.

Clang is designed to support the C family of programming languages,
which includes `C`, `Objective-C`, `C++`, and
`Objective-C++` as well as many dialects of those. For
language-specific information, please see the corresponding language
specific section:

- `C Language`: K&R C, ANSI C89, ISO C90, C95 (C90+AMD1), C99 (+TC1,
  TC2, TC3), C11, C17, C23, and C2y.
- `Objective-C Language`: ObjC 1, ObjC 2, ObjC 2.1, plus
  variants depending on base language.
- `C++ Language`: C++98, C++03, C++11, C++14, C++17, C++20, C++23,
  C++26, and C++29.
- `Objective C++ Language`
- `OpenCL Kernel Language`: OpenCL C 1.0, 1.1, 1.2, 2.0, 3.0,
  and C++ for OpenCL 1.0 and 2021.

In addition to these base languages and their dialects, Clang supports a
broad variety of language extensions, which are documented in the
corresponding language section. These extensions are provided to be
compatible with the GCC, Microsoft, and other popular compilers as well
as to improve functionality through Clang-specific features. The Clang
driver and language features are intentionally designed to be as
compatible with the GNU GCC compiler as reasonably possible, easing
migration from GCC to Clang. In most cases, code "just works".
Clang also provides an alternative driver, `clang-cl`, that is designed
to be compatible with the Visual C++ compiler, cl.exe.

In addition to language-specific features, Clang has a variety of
features that depend on what CPU architecture or operating system is
being compiled for. Please see the `Target-Specific Features and
Limitations` section for more details.

### Terminology

- Lexer -- the part of the compiler responsible for converting source code into
  abstract representations called tokens.
- Preprocessor -- the part of the compiler responsible for in-place textual
  replacement of source constructs. When the lexer is required to produce a
  token, it will run the preprocessor while determining which token to produce.
  In other words, when the lexer encounters something like `#include` or a macro
  name, the preprocessor will be used to perform the inclusion or expand the
  macro name into its replacement list, and return the resulting non-preprocessor
  token.
- Parser -- the part of the compiler responsible for determining syntactic
  correctness of the source code. The parser will request tokens from the lexer
  and after performing semantic analysis of the production, generates an
  abstract representation of the source called an AST.
- Sema -- the part of the compiler responsible for determining semantic
  correctness of the source code. It is closely related to the parser and is
  where many diagnostics are produced.
- Diagnostic -- a message to the user about properties of the source code. For
  example, errors or warnings and their associated notes.
- Undefined behavior -- behavior for which the standard imposes no requirements
  on how the code behaves. Generally speaking, undefined behavior is a bug in
  the user's code. However, it can also be a place for the compiler to define
  the behavior, called an extension.
- Optimizer -- the part of the compiler responsible for transforming code to
  have better performance characteristics without changing the semantics of how
  the code behaves. Note, the optimizer assumes the code has no undefined
  behavior, so if the code does contain undefined behavior, it will often behave
  differently depending on which optimization level is enabled.
- Frontend -- the Lexer, Preprocessor, Parser, Sema, and LLVM IR code generation
  parts of the compiler.
- Middle-end -- a term used for the of the subset of the backend that does
  (typically not target specific) optimizations prior to assembly code
  generation.
- Backend -- the parts of the compiler which run after LLVM IR code generation,
  such as the optimizer and generation of assembly code.

See the `InternalsManual` for more details about the internal construction
of the compiler.

### Support

Clang releases happen roughly [every six months](https://llvm.org/docs/HowToReleaseLLVM.html#annual-release-schedule).
Only the current public release is officially supported. Bug-fix releases for
the current release will be produced on an as-needed basis, but bug fixes are
not backported to releases older than the current one.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/UsersManual.html. Licence: Apache-2.0 with LLVM exceptions.
