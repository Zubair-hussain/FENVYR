# Modules: Where To Learn More About Modules

The Clang source code provides additional information about modules:

`clang/lib/Headers/module.modulemap`

: Module map for Clang's compiler-specific header files.

`clang/test/Modules/`

: Tests specifically related to modules functionality.

`clang/include/clang/Basic/Module.h`

: The `Module` class in this header describes a module, and is used throughout the compiler to implement modules.

`clang/include/clang/Lex/ModuleMap.h`

: The `ModuleMap` class in this header describes the full module map, consisting of all of the module map files that have been parsed, and providing facilities for looking up module maps and mapping between modules and headers (in both directions).

`PCHInternals`

: Information about the serialized AST format used for precompiled headers and modules. The actual implementation is in the `clangSerialization` library.

[^footnote-1]: Automatic linking against the libraries of modules requires specific linker support, which is not widely available.

[^footnote-2]: There are certain anti-patterns that occur in headers, particularly system headers, that cause problems for modules. The section [Modularizing a Platform](#modularizing-a-platform) describes some of them.

[^footnote-3]: The second instance is actually a new thread within the current process, not a separate process. However, the original compiler instance is blocked on the execution of this thread.

[^footnote-4]: The preprocessing context in which the modules are parsed is actually dependent on the command-line options provided to the compiler, including the language dialect and any `-D` options. However, the compiled modules for different command-line options are kept distinct, and any preprocessor directives that occur within the translation unit are ignored. See the section on the [Configuration macros declaration](#configuration-macros-declaration) for more information.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/Modules.html. Licence: Apache-2.0 with LLVM exceptions.
