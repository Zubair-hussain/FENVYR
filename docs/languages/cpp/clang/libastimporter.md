# ASTImporter: Merging Clang ASTs

The `ASTImporter` class is part of Clang's core library, the AST library.
It imports nodes of an `ASTContext` into another `ASTContext`.

In this document, we assume basic knowledge about the Clang AST. See the `Introduction
to the Clang AST` if you want to learn more
about how the AST is structured.
Knowledge about [matching the Clang AST](LibASTMatchers.md) and the [reference for the matchers](LibASTMatchersReference.html){.external} are also useful.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LibASTImporter.html. Licence: Apache-2.0 with LLVM exceptions.
