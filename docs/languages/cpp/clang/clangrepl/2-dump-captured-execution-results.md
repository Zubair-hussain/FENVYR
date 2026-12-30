# Clang-Repl: 2. Dump Captured Execution Results

This feature helps create a temporary dump to display the value and type
(pretty print) of the desired data. This is a good way to interact with the
interpreter during interactive programming.

### How value printing is simplified (Automatic Printf)

The `Automatic Printf` feature makes it easy to display variable values during
program execution. Using the `printf` function repeatedly is not required.
This is achieved using an extension in the `libclangInterpreter` library.

To automatically print the value of an expression, simply write the expression
in the global scope **without a semicolon**.

### Significance of this feature

Inspired by a similar implementation in [Cling](https://github.com/root-project/cling),
this feature added to upstream Clang repo has essentially extended the syntax of
C++, so that it can be more helpful for people that are writing code for data
science applications.

This is useful, for example, when you want to experiment with a set of values
against a set of functions, and you'd like to know the results right away.
This is similar to how Python works (hence its popularity in data science
research), but the superior performance of C++, along with this flexibility
makes it a more attractive option.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangRepl.html. Licence: Apache-2.0 with LLVM exceptions.
