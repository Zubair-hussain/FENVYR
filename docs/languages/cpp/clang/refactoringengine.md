# Clang's refactoring engine

This document describes the design of Clang's refactoring engine and provides
a couple of examples that show how various primitives in the refactoring API
can be used to implement different refactoring actions. The `LibTooling`
library provides several other APIs that are used when developing a
refactoring action.

Refactoring engine can be used to implement local refactorings that are
initiated using a selection in an editor or an IDE. You can combine
`AST matchers` and the refactoring engine to implement
refactorings that don't lend themselves well to source selection and/or have to
query ASTs for some particular nodes.

We assume basic knowledge about the Clang AST. See the `Introduction
to the Clang AST` if you want to learn more
about how the AST is structured.

% FIXME: create new refactoring action tutorial and link to the tutorial

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/RefactoringEngine.html. Licence: Apache-2.0 with LLVM exceptions.
