# Clang Transformer Tutorial: What is Clang Transformer?

Clang Transformer is a framework for writing C++ diagnostics and program
transformations. It is built on the clang toolchain and the LibTooling library,
but aims to hide much of the complexity of clang's native, low-level libraries.

The core abstraction of Transformer is the *rewrite rule*, which specifies how
to change a given program pattern into a new form. Here are some examples of
tasks you can achieve with Transformer:

- warn against using the name `MkX` for a declared function,
- change `MkX` to `MakeX`, where `MkX` is the name of a declared function,
- change `s.size()` to `Size(s)`, where `s` is a `string`,
- collapse `e.child().m()` to `e.m()`, for any expression `e` and method named
  `m`.

All of the examples have a common form: they identify a pattern that is the
target of the transformation, they specify an *edit* to the code identified by
the pattern, and their pattern and edit refer to common variables, like `s`,
`e`, and `m`, that range over code fragments. Our first and second examples also
specify constraints on the pattern that aren't apparent from the syntax alone,
like "`s` is a `string`." Even the first example ("warn ...") shares this form,
even though it doesn't change any of the code -- it's "edit" is simply a no-op.

Transformer helps users succinctly specify rules of this sort and easily execute
them locally over a collection of files, apply them to selected portions of
a codebase, or even bundle them as a clang-tidy check for ongoing application.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangTransformerTutorial.html. Licence: Apache-2.0 with LLVM exceptions.
