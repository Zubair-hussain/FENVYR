# Overview: Extra Clang Tools

As various categories of Clang Tools are added to the extra repository,
they'll be tracked here. The focus of this documentation is on the scope
and features of the tools for other tool developers; each tool should
provide its own user-focused documentation.

### `Clang-Doc`

[Clang-Doc](https://clang.llvm.org/extra/clang-doc.html) is a tool for
generating C and C++ documentation from source code and comments.

### `Clang-Include-Fixer`

[Clang-Include-Fixer](https://clang.llvm.org/extra/clang-include-fixer.html)
is a tool to automate the addition of missing `#include` directives in a C++
file. It adds missing namespace qualifiers to unidentified symbols when
necessary and also removes unused headers.

### `Clang-Tidy`

[Clang-Tidy](https://clang.llvm.org/extra/clang-tidy/) is a Clang-based C++
linter tool. It provides an extensible framework for building compiler-based
static analyses detecting and fixing bug-prone patterns, performance,
portability and maintainability issues. It also has checks for modernizing code
to newer language standards.

### `Clangd`

[Clangd](https://clangd.llvm.org/) is a language server that can work with
many editors via a plugin. It understands your C++ code and adds smart
features to your editor: code completion, compile errors, go-to-definition and
more.

### `Modularize`

[Modularize](https://clang.llvm.org/extra/modularize.html) is a standalone
tool that checks whether a set of headers provides the consistent definitions
required to use modules.

### `pp-trace`

[pp-trace](https://clang.llvm.org/extra/pp-trace.html) is a standalone tool
that traces preprocessor activity. It’s also used as a test of Clang’s
`PPCallbacks` interface.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangTools.html. Licence: Apache-2.0 with LLVM exceptions.
