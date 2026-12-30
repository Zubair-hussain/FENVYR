# Tutorial for building tools using LibTooling and LibASTMatchers

This document is intended to show how to build a useful source-to-source
translation tool based on Clang's [LibTooling](LibTooling.md). It is
explicitly aimed at people who are new to Clang, so all you should need
is a working knowledge of C++ and the command line.

In order to work on the compiler, you need some basic knowledge of the
abstract syntax tree (AST). To this end, the reader is encouraged to
skim the `Introduction to the Clang
AST`

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LibASTMatchersTutorial.html. Licence: Apache-2.0 with LLVM exceptions.
