# "Clang" CFE Internals Manual: The Parser Library

This library contains a recursive-descent parser that polls tokens from the
preprocessor and notifies a client of the parsing progress.

Historically, the parser used to talk to an abstract `Action` interface that
had virtual methods for parse events, for example `ActOnBinOp()`. When Clang
grew C++ support, the parser stopped supporting general `Action` clients --
it now always talks to the `Sema library`. However, the Parser
still accesses AST objects only through opaque types like `ExprResult` and
`StmtResult`. Only `Sema` looks at the AST node contents of these
wrappers.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/InternalsManual.html. Licence: Apache-2.0 with LLVM exceptions.
