# ClangFormat: CLion Integration

`clang-format` is integrated into
[CLion](https://www.jetbrains.com/clion/) as an alternative code formatter.
CLion turns it on automatically when there is a `.clang-format` file under the
project root. Code style rules are applied as you type, including indentation,
auto-completion, code generation, and refactorings.

`clang-format` can also be enabled without a `.clang-format` file.
In this case, CLion prompts you to create one based on the current IDE settings
or the default LLVM style.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangFormat.html. Licence: Apache-2.0 with LLVM exceptions.
