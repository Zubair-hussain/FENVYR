# Clang Language Extensions: Specifying Linker Options on ELF Targets

The `#pragma comment(lib, ...)` directive is supported on all ELF targets.
The second parameter is the library name (without the traditional Unix prefix of
`lib`). This allows you to provide an implicit link of dependent libraries.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.
