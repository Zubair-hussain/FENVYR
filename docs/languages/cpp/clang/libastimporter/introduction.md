# ASTImporter: Merging Clang ASTs: Introduction

`ASTContext` holds long-lived AST nodes (such as types and decls) that can be referred to throughout the semantic analysis of a file.
In some cases it is preferable to work with more than one `ASTContext`.
For example, we'd like to parse multiple different files inside the same Clang tool.
It may be convenient if we could view the set of the resulting ASTs as if they were one AST resulting from the parsing of each file together.
`ASTImporter` provides the way to copy types or declarations from one `ASTContext` to another.
We refer to the context from which we import as the **"from" context** or *source context*; and the context into which we import as the **"to" context** or *destination context*.

Existing clients of the `ASTImporter` library are Cross Translation Unit (CTU) static analysis and the LLDB expression parser.
CTU static analysis imports a definition of a function if its definition is found in another translation unit (TU).
This way the analysis can breach out from the single TU limitation.
LLDB's `expr` command parses a user-defined expression, creates an `ASTContext` for that and then imports the missing definitions from the AST what we got from the debug information (DWARF, etc).

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LibASTImporter.html. Licence: Apache-2.0 with LLVM exceptions.
